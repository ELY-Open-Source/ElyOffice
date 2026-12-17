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
fn theme_menu_checks_the_applied_theme_over_the_setting(cx: &mut TestAppContext) {
    let _root = ely_platform::test_root();
    let _turn = crate::settings::SHARED_FILE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    cx.update(|cx| {
        ely_gpui_component::init_for_tests(cx);
        crate::settings::install_defaults(cx);
        crate::theme::install(cx);
        crate::i18n::install_as("en-US", cx);
        // As ELY_THEME and ELY_APPEARANCE apply them.
        cx.set_global(crate::theme::ThemeSettings {
            preset: ThemePreset::Paper,
            appearance: Appearance::Dark,
            omarchy_sync: false,
        });
        let built = menus(AppId::Doc, &FILE, true, Vec::new(), cx);
        cx.set_menus(built);
        let checked = theme_checked(cx);
        assert!(
            checked.contains(&("Paper".into(), true)) && checked.contains(&("Ely".into(), false)),
            "{checked:?}"
        );
        assert!(
            checked.contains(&("Dark".into(), true)) && checked.contains(&("System".into(), false)),
            "{checked:?}"
        );
    });
}

#[gpui::test]
fn theme_menu_lists_presets_and_updates_checkmarks(cx: &mut TestAppContext) {
    let _root = ely_platform::test_root();
    let _turn = crate::settings::SHARED_FILE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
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
            Some(AppTheme {
                preset: ThemePreset::Nordic,
                appearance: Appearance::Dark,
            }),
            cx,
        );
        cx.dispatch_action(&ThemePaper);
    });
    cx.run_until_parked();
    cx.update(|cx| {
        assert_eq!(crate::settings::current(cx).theme, ThemePreset::Nordic);
        assert_eq!(
            crate::settings::app_theme::current(cx),
            Some(AppTheme {
                preset: ThemePreset::Paper,
                appearance: Appearance::Dark
            })
        );
        let checked = theme_checked(cx);
        assert!(checked.contains(&("Paper".into(), true)));
        assert!(checked.contains(&("Nordic".into(), false)));
    });
}

#[gpui::test]
fn a_theme_group_the_env_fixes_has_no_action(cx: &mut TestAppContext) {
    let _root = ely_platform::test_root();
    let _turn = crate::settings::SHARED_FILE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    // Theme tests take SHARED_FILE, so none reads this.
    unsafe { std::env::set_var("ELY_THEME", "paper") };
    cx.update(|cx| {
        ely_gpui_component::init_for_tests(cx);
        crate::settings::install_defaults(cx);
        crate::i18n::install_as("en-US", cx);
        bind_theme(cx);
    });
    unsafe { std::env::remove_var("ELY_THEME") };
    // macOS enables a menu item whose action has a handler.
    cx.update(|cx| {
        assert!(
            !cx.is_action_available(&ThemeNordic),
            "the fixed preset has no handler"
        );
        assert!(
            cx.is_action_available(&AppearanceDark),
            "the free appearance keeps its handler"
        );
        cx.dispatch_action(&ThemeNordic);
    });
    cx.run_until_parked();
    cx.update(|cx| assert_eq!(crate::settings::current(cx).theme, ThemePreset::Default));
}

#[gpui::test]
fn the_app_menu_hides_the_app_only_on_macos(cx: &mut TestAppContext) {
    let _root = ely_platform::test_root();
    let _turn = crate::settings::SHARED_FILE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    cx.update(|cx| {
        ely_gpui_component::init_for_tests(cx);
        crate::settings::install_defaults(cx);
        crate::theme::install(cx);
        crate::i18n::install_as("en-US", cx);
        cx.set_menus(menus(AppId::Doc, &FILE, true, Vec::new(), cx));
        let menus = cx.get_menus().expect("menus are set");
        let names: Vec<String> = menus[0]
            .items
            .iter()
            .filter_map(|item| match item {
                OwnedMenuItem::Action { name, .. } => Some(name.to_string()),
                _ => None,
            })
            .collect();
        let tail = &names[names.len().saturating_sub(4)..];
        // Hide, Hide Others, Show All, then Quit (#241).
        if cfg!(target_os = "macos") {
            assert_eq!(
                tail,
                ["Hide ElyDoc", "Hide Others", "Show All", "Quit ElyDoc"]
            );
        } else {
            let mac_only = |name: &String| name.starts_with("Hide") || name == "Show All";
            assert!(!names.iter().any(mac_only), "{names:?}");
        }
    });
}
