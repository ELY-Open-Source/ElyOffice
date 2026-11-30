use ely_gpui_component::secondary;
use ely_platform::{
    AppId,
    settings::{Appearance, ThemePreset},
};
use std::rc::Rc;

use gpui::{
    Action, App, Global, KeyBinding, Menu, MenuItem, OwnedMenu, OwnedMenuItem, SharedString, Window, actions,
};

use crate::i18n;

actions!(
    office,
    [
        New,
        NewWindow,
        Open,
        Save,
        SaveAs,
        Rename,
        Export,
        Print,
        CloseTab,
        ToggleCommandPalette,
        OpenSettings,
        CheckForUpdates,
        ToggleLeftPanel,
        ToggleRightPanel,
        Quit
    ]
);

actions!(
    apps,
    [OpenElyDoc, OpenElyTable, OpenElyShow, OpenElyPdf, OpenElyMail, OpenElyTree, OpenElyMark, OpenElyAgent]
);

actions!(
    theme,
    [
        ThemeDefault,
        ThemePaper,
        ThemeNordic,
        ThemeSage,
        ThemeGraphite,
        ThemeIndigo,
        AppearanceSystem,
        AppearanceLight,
        AppearanceDark
    ]
);

/// The main window's own quit, run from any window.
struct QuitRoute(Rc<dyn Fn(&mut App)>);

impl Global for QuitRoute {}

/// Quit from every window, settings too, runs `quit`.
pub fn route_quit(cx: &mut App, quit: impl Fn(&mut App) + 'static) {
    cx.set_global(QuitRoute(Rc::new(quit)));
}

/// Quit, from any window, goes through `quit`.
pub fn bind_quit(cx: &mut App) {
    cx.on_action(|_: &Quit, cx| quit(cx));
}

/// Quits through the main window's route, if one is set.
pub fn quit(cx: &mut App) {
    match cx.try_global::<QuitRoute>().map(|route| Rc::clone(&route.0)) {
        Some(route) => route(cx),
        None => crate::draining::quit(cx),
    }
}

/// The action that starts `app` (§16 app switching).
pub fn switch_to(app: AppId) -> Box<dyn Action> {
    match app {
        AppId::Doc => Box::new(OpenElyDoc),
        AppId::Table => Box::new(OpenElyTable),
        AppId::Show => Box::new(OpenElyShow),
        AppId::Pdf => Box::new(OpenElyPdf),
        AppId::Mail => Box::new(OpenElyMail),
        AppId::Tree => Box::new(OpenElyTree),
        AppId::Mark => Box::new(OpenElyMark),
        AppId::Agent => Box::new(OpenElyAgent),
    }
}

/// One command: an id and a chord.
pub struct Command {
    pub id: &'static str,
    pub keys: &'static str,
    pub blocked: Option<&'static str>,
    pub action: fn() -> Box<dyn Action>,
}

const BLOCKED: &str = "command.blocked.no_document";
const NEW: Command = Command {
    id: "file.new",
    keys: secondary!("n"),
    blocked: None,
    action: || Box::new(New),
};
/// Shown only in apps that open more windows.
const NEW_WINDOW: Command = Command {
    id: "file.new_window",
    keys: secondary!("shift-n"),
    blocked: None,
    action: || Box::new(NewWindow),
};
const OPEN: Command = Command {
    id: "file.open",
    keys: secondary!("o"),
    blocked: None,
    action: || Box::new(Open),
};
const SAVE: Command = Command {
    id: "file.save",
    keys: secondary!("s"),
    blocked: Some(BLOCKED),
    action: || Box::new(Save),
};
const SAVE_AS: Command = Command {
    id: "file.save_as",
    keys: secondary!("shift-s"),
    blocked: Some(BLOCKED),
    action: || Box::new(SaveAs),
};
const RENAME: Command = Command {
    id: "file.rename",
    keys: "f2",
    blocked: Some(BLOCKED),
    action: || Box::new(Rename),
};
const EXPORT: Command = Command {
    id: "file.export",
    keys: secondary!("e"),
    blocked: Some(BLOCKED),
    action: || Box::new(Export),
};
const PRINT: Command = Command {
    id: "file.print",
    keys: secondary!("p"),
    blocked: Some(BLOCKED),
    action: || Box::new(Print),
};

pub const FILE: [&Command; 6] = [&NEW, &OPEN, &SAVE, &SAVE_AS, &EXPORT, &PRINT];
/// A document app that also renames its files.
pub const RENAMING: [&Command; 7] = [&NEW, &OPEN, &SAVE, &SAVE_AS, &RENAME, &EXPORT, &PRINT];
/// A tool that starts and opens, but saves nothing itself.
pub const OPENING: [&Command; 2] = [&NEW, &OPEN];
pub const TOGGLE_PALETTE: &str = secondary!("shift-p");
pub const CONTEXT: &str = "office";

fn label(command: &Command, cx: &App) -> SharedString {
    i18n::text(cx, &format!("command.{}", command.id), &[])
}

/// Why `id` cannot run; a document lifts the no-document block.
pub fn blocked(id: &str, document: bool, cx: &App) -> Option<SharedString> {
    let command = RENAMING.iter().find(|command| command.id == id)?;
    let key = command.blocked.filter(|_| !document)?;
    Some(i18n::text(cx, key, &[]))
}

/// The app menu, File with `file`'s commands, then `extra`.
pub fn menus(
    app: AppId,
    file: &[&Command],
    document: bool,
    extra: Vec<Menu>,
    cx: &App,
) -> Vec<Menu> {
    let windows = crate::windows::allowed(cx).then_some(&NEW_WINDOW);
    let file = file.iter().flat_map(|command| std::iter::once(*command).chain(windows.filter(|_| command.id == NEW.id)));
    let items = file.map(|command| {
        let off = blocked(command.id, document, cx).is_some();
        MenuItem::Action {
            name: label(command, cx),
            action: (command.action)(),
            os_action: None,
            checked: false,
            disabled: off,
        }
    });
    // The other installed Ely apps, to switch to.
    let others: Vec<MenuItem> = AppId::ALL
        .into_iter()
        .filter(|other| *other != app && ely_platform::apps::installed(*other))
        .map(|other| MenuItem::Action {
            name: other.name().into(),
            action: switch_to(other),
            os_action: None,
            checked: false,
            disabled: false,
        })
        .collect();
    let mut first = Vec::new();
    if !others.is_empty() {
        first.push(MenuItem::submenu(Menu::new(i18n::text(cx, "menu.app.switch", &[])).items(others)));
        first.push(MenuItem::separator());
    }
    first.push(theme_menu(cx));
    first.push(MenuItem::action(i18n::text(cx, "menu.app.settings", &[]), OpenSettings));
    // Only an installed app can update itself.
    if crate::updates::updater(cx).is_some() {
        first.push(MenuItem::action(i18n::text(cx, "menu.app.updates", &[]), CheckForUpdates));
    }
    first.push(MenuItem::separator());
    first.push(MenuItem::action(i18n::text(cx, "menu.app.quit", &[("app", app.name())]), Quit));
    let mut menus = vec![
        Menu::new(app.name()).items(first),
        Menu::new(i18n::text(cx, "menu.file", &[])).items(items.collect::<Vec<_>>()),
    ];
    menus.extend(extra);
    menus
}

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new(PRINT.keys, Print, Some(CONTEXT)),
        KeyBinding::new(NEW.keys, New, Some(CONTEXT)),
        KeyBinding::new(NEW_WINDOW.keys, NewWindow, None),
        KeyBinding::new(OPEN.keys, Open, Some(CONTEXT)),
        KeyBinding::new(SAVE.keys, Save, Some(CONTEXT)),
        KeyBinding::new(SAVE_AS.keys, SaveAs, Some(CONTEXT)),
        KeyBinding::new(RENAME.keys, Rename, Some(CONTEXT)),
        KeyBinding::new(EXPORT.keys, Export, Some(CONTEXT)),
        KeyBinding::new(secondary!("w"), CloseTab, Some(CONTEXT)),
        KeyBinding::new(TOGGLE_PALETTE, ToggleCommandPalette, Some(CONTEXT)),
        // Shift+L is Calc's AutoFilter; B as in ElyDoc.
        KeyBinding::new(secondary!("alt-s"), ToggleLeftPanel, Some(CONTEXT)),
        KeyBinding::new(secondary!("alt-b"), ToggleRightPanel, Some(CONTEXT)),
        KeyBinding::new(secondary!("q"), Quit, None),
        KeyBinding::new(secondary!(","), OpenSettings, None),
    ]);
}

/// The View menu's item for the left panel.
pub fn left_panel_item(cx: &App) -> MenuItem {
    MenuItem::action(i18n::text(cx, "menu.view.left", &[]), ToggleLeftPanel)
}

/// The View menu's item for the right panel.
pub fn right_panel_item(cx: &App) -> MenuItem {
    MenuItem::action(i18n::text(cx, "menu.view.right", &[]), ToggleRightPanel)
}

/// Wires the Theme submenu's preset and appearance actions.
pub fn bind_theme(cx: &mut App) {
    use crate::settings::theme_ui::{pick_appearance, pick_preset};
    cx.on_action(|_: &ThemeDefault, cx| pick_preset(ThemePreset::Default, cx));
    cx.on_action(|_: &ThemePaper, cx| pick_preset(ThemePreset::Paper, cx));
    cx.on_action(|_: &ThemeNordic, cx| pick_preset(ThemePreset::Nordic, cx));
    cx.on_action(|_: &ThemeSage, cx| pick_preset(ThemePreset::Sage, cx));
    cx.on_action(|_: &ThemeGraphite, cx| pick_preset(ThemePreset::Graphite, cx));
    cx.on_action(|_: &ThemeIndigo, cx| pick_preset(ThemePreset::Indigo, cx));
    cx.on_action(|_: &AppearanceSystem, cx| pick_appearance(Appearance::System, cx));
    cx.on_action(|_: &AppearanceLight, cx| pick_appearance(Appearance::Light, cx));
    cx.on_action(|_: &AppearanceDark, cx| pick_appearance(Appearance::Dark, cx));
}

fn preset_action(preset: ThemePreset) -> Box<dyn Action> {
    match preset {
        ThemePreset::Default => Box::new(ThemeDefault),
        ThemePreset::Paper => Box::new(ThemePaper),
        ThemePreset::Nordic => Box::new(ThemeNordic),
        ThemePreset::Sage => Box::new(ThemeSage),
        ThemePreset::Graphite => Box::new(ThemeGraphite),
        ThemePreset::Indigo => Box::new(ThemeIndigo),
    }
}

fn appearance_action(appearance: Appearance) -> Box<dyn Action> {
    match appearance {
        Appearance::System => Box::new(AppearanceSystem),
        Appearance::Light => Box::new(AppearanceLight),
        Appearance::Dark => Box::new(AppearanceDark),
    }
}

/// The Theme submenu for presets and appearance.
fn theme_menu(cx: &App) -> MenuItem {
    let (preset, appearance) = match crate::settings::try_current(cx) {
        Some(_) => crate::settings::app_theme::shown(cx),
        None => (ThemePreset::Default, Appearance::System),
    };
    let mut items: Vec<MenuItem> = ThemePreset::ALL
        .into_iter()
        .map(|(item, key)| MenuItem::Action {
            name: i18n::text(cx, &format!("settings.theme.{key}"), &[]),
            action: preset_action(item),
            os_action: None,
            checked: item == preset,
            disabled: false,
        })
        .collect();
    items.push(MenuItem::separator());
    items.extend(Appearance::ALL.into_iter().map(|(mode, key)| MenuItem::Action {
        name: i18n::text(cx, &format!("settings.appearance.{key}"), &[]),
        action: appearance_action(mode),
        os_action: None,
        checked: mode == appearance,
        disabled: false,
    }));
    MenuItem::submenu(Menu::new(i18n::text(cx, "settings.theme", &[])).items(items))
}

/// Refreshes the Theme submenu's checkmarks in place.
pub(crate) fn sync_theme_menu(cx: &mut App) {
    let Some(menus) = cx.get_menus() else { return };
    if menus.is_empty() {
        return;
    }
    let mut updated = Vec::with_capacity(menus.len());
    let mut changed = false;
    for (index, menu) in menus.into_iter().enumerate() {
        if index == 0 {
            let mut items = Vec::with_capacity(menu.items.len());
            for item in menu.items {
                if is_theme_submenu(&item) {
                    items.push(theme_menu(cx));
                    changed = true;
                } else {
                    items.push(owned_item_to_menu(item));
                }
            }
            updated.push(Menu::new(menu.name).items(items));
        } else {
            updated.push(owned_menu_to_menu(menu));
        }
    }
    if changed {
        cx.set_menus(updated);
    }
}

fn is_theme_submenu(item: &OwnedMenuItem) -> bool {
    let OwnedMenuItem::Submenu(submenu) = item else { return false };
    submenu.items.iter().any(|entry| {
        matches!(entry, OwnedMenuItem::Action { action, .. } if action.name() == ThemeDefault.name())
    })
}

fn owned_menu_to_menu(menu: OwnedMenu) -> Menu {
    Menu::new(menu.name).items(menu.items.into_iter().map(owned_item_to_menu))
}

fn owned_item_to_menu(item: OwnedMenuItem) -> MenuItem {
    match item {
        OwnedMenuItem::Separator => MenuItem::separator(),
        OwnedMenuItem::Submenu(submenu) => MenuItem::submenu(owned_menu_to_menu(submenu)),
        OwnedMenuItem::SystemMenu(system) => MenuItem::os_submenu(system.name, system.menu_type),
        OwnedMenuItem::Action { name, action, os_action, checked, disabled } => {
            MenuItem::Action { name: name.into(), action, os_action, checked, disabled }
        }
    }
}

pub fn run(id: &str, window: &mut Window, cx: &mut App) {
    match RENAMING.iter().find(|command| command.id == id) {
        Some(command) => window.dispatch_action((command.action)(), cx),
        None => log::warn!("commands: {id} is not a command"),
    }
}

#[cfg(test)]
mod tests {
    use ely_platform::{
        AppId,
        settings::{AppTheme, Appearance, ThemePreset},
    };
    use gpui::{OwnedMenuItem, TestAppContext};

    use super::*;

    fn theme_checked(cx: &gpui::App) -> Vec<(String, bool)> {
        let menus = cx.get_menus().expect("menus are set");
        let submenu = menus[0]
            .items
            .iter()
            .find_map(|item| match item {
                OwnedMenuItem::Submenu(sub) if is_theme_submenu(item) => Some(sub),
                _ => None,
            })
            .expect("theme submenu");
        submenu
            .items
            .iter()
            .filter_map(|item| match item {
                OwnedMenuItem::Action { name, checked, .. } => Some((name.clone(), *checked)),
                _ => None,
            })
            .collect()
    }

    #[gpui::test]
    fn theme_menu_lists_presets_and_updates_checkmarks(cx: &mut TestAppContext) {
        let _root = ely_platform::test_root();
        let _turn = crate::settings::SHARED_FILE.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        cx.update(|cx| {
            ely_gpui_component::init_for_tests(cx);
            crate::settings::install_defaults(cx);
            crate::theme::install(cx);
            crate::i18n::install_as("en-US", cx);
            bind_theme(cx);
            let built = menus(AppId::Doc, &FILE, true, Vec::new(), cx);
            cx.set_menus(built);
            let checked = theme_checked(cx);
            assert_eq!(checked.len(), 9);
            assert!(checked.contains(&("Ely".into(), true)));
            assert!(checked.contains(&("System".into(), true)));
        });

        cx.update(|cx| {
            cx.dispatch_action(&ThemeNordic);
            cx.dispatch_action(&AppearanceDark);
        });
        cx.run_until_parked();
        cx.update(|cx| {
            assert_eq!(crate::settings::current(cx).theme, ThemePreset::Nordic);
            assert_eq!(crate::settings::current(cx).appearance, Appearance::Dark);
            let checked = theme_checked(cx);
            assert!(checked.contains(&("Nordic".into(), true)));
            assert!(checked.contains(&("Ely".into(), false)));
            assert!(checked.contains(&("Dark".into(), true)));
            assert!(checked.contains(&("System".into(), false)));
        });

        // Per-app override: menu updates only this app's theme.
        cx.update(|cx| {
            crate::settings::app_theme::set(
                Some(AppTheme { preset: ThemePreset::Nordic, appearance: Appearance::Dark }),
                cx,
            );
            cx.dispatch_action(&ThemePaper);
        });
        cx.run_until_parked();
        cx.update(|cx| {
            assert_eq!(crate::settings::current(cx).theme, ThemePreset::Nordic);
            assert_eq!(
                crate::settings::app_theme::current(cx),
                Some(AppTheme { preset: ThemePreset::Paper, appearance: Appearance::Dark })
            );
            let checked = theme_checked(cx);
            assert!(checked.contains(&("Paper".into(), true)));
            assert!(checked.contains(&("Nordic".into(), false)));
        });
    }
}
