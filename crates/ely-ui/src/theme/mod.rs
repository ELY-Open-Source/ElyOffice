use ely_gpui_component::theme::{ActiveTheme as _, Mode, Theme};
use ely_platform::settings::{Appearance, Shared, ThemePreset, UI_TEXT_SIZES};
use ely_platform::{accessibility, env, omarchy_current_dir};
use gpui::{App, Global, Pixels, SharedString, Window, WindowAppearance, px};

pub mod omarchy;
pub mod presets;
mod watch;

use omarchy::OmarchyTheme;

/// Effective theme settings for this app.
#[derive(Clone, Debug, PartialEq)]
pub struct ThemeSettings {
    pub preset: ThemePreset,
    pub appearance: Appearance,
    pub omarchy_sync: bool,
}

impl ThemeSettings {
    /// App override or shared settings, then env overrides.
    fn of(shared: &Shared, effective: (ThemePreset, Appearance)) -> Self {
        let preset = match env::value("ELY_THEME").as_deref() {
            Some(word) => match ThemePreset::of(word) {
                Some(chosen) => chosen,
                None => {
                    log::warn!("theme: ELY_THEME={word} is unknown, ignored");
                    effective.0
                }
            },
            None => effective.0,
        };
        let appearance = match env::value("ELY_APPEARANCE").as_deref() {
            Some("light") => Appearance::Light,
            Some("dark") => Appearance::Dark,
            Some("system") => Appearance::System,
            None => effective.1,
            Some(other) => {
                log::warn!("theme: ELY_APPEARANCE={other} is not system, light or dark, ignored");
                effective.1
            }
        };
        Self {
            preset,
            appearance,
            omarchy_sync: env::flag("ELY_OMARCHY_SYNC").unwrap_or(shared.omarchy_sync),
        }
    }
}

impl Global for ThemeSettings {}

/// Sets the applied theme from settings and env.
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn applied(cx: &mut App) {
    cx.set_global(ThemeSettings::of(
        crate::settings::current(cx),
        crate::settings::app_theme::effective(cx),
    ));
}

/// Whether `ELY_THEME` and `ELY_APPEARANCE` fix the theme.
pub(crate) fn forced() -> (bool, bool) {
    let preset = env::value("ELY_THEME").is_some_and(|word| ThemePreset::of(&word).is_some());
    let mode = env::value("ELY_APPEARANCE")
        .is_some_and(|word| matches!(word.as_str(), "light" | "dark" | "system"));
    (preset, mode)
}

/// The theme Omarchy last gave us.
#[derive(Default)]
struct OmarchyState(Option<OmarchyTheme>);

impl Global for OmarchyState {}

/// The theme's own font family, before any setting.
struct OwnFont(SharedString);

impl Global for OwnFont {}

/// The interface family when none is chosen, found once.
struct DefaultFont(SharedString);

impl Global for DefaultFont {}

/// Applies motion and appearance settings, and starts following Omarchy.
pub fn install(cx: &mut App) {
    cx.set_global(OwnFont(cx.theme().font_family.clone()));
    text(cx);
    motion(cx);
    scrollbars(cx);
    cx.set_global(ThemeSettings::of(
        crate::settings::current(cx),
        crate::settings::app_theme::effective(cx),
    ));
    cx.set_global(OmarchyState::default());
    match omarchy_current_dir() {
        Some(dir) => watch::start(dir, cx),
        None => log::info!("theme: no Omarchy on this machine"),
    }
    apply(cx, true);
    cx.on_text_scale_factor_change(scale_windows).detach();
    let scale = text_scale(cx);
    if scale != 1.0 {
        log::info!("theme: text scale {scale}");
    }
}

/// Follows changed settings: text, motion, appearance and Omarchy sync.
pub(crate) fn settings_changed(cx: &mut App) {
    text(cx);
    motion(cx);
    scrollbars(cx);
    cx.set_global(ThemeSettings::of(
        crate::settings::current(cx),
        crate::settings::app_theme::effective(cx),
    ));
    apply(cx, false);
    crate::commands::sync_theme_menu(cx);
}

/// The system's interface family, else the theme's own (#228).
fn default_font(cx: &mut App) -> SharedString {
    if let Some(found) = cx.try_global::<DefaultFont>() {
        return found.0.clone();
    }
    let started = std::time::Instant::now();
    // gpui falls back silently, so only its list tells presence.
    let names = std::cell::OnceCell::new();
    let installed = |family: &str| {
        family == ely_platform::interface_font::SYSTEM_UI
            || names
                .get_or_init(|| cx.text_system().all_font_names())
                .iter()
                .any(|name| name == family)
    };
    let found = system_font(ely_platform::interface_font::families(), installed);
    let family = found.unwrap_or_else(|| {
        let own = cx.global::<OwnFont>().0.clone();
        log::warn!("theme: no system interface font is installed; {own} instead");
        own
    });
    log::info!(
        "theme: default interface font {family}, found in {:?}",
        started.elapsed()
    );
    cx.set_global(DefaultFont(family.clone()));
    family
}

/// The first family this system has; later ones go unasked.
fn system_font(
    families: impl IntoIterator<Item = String>,
    installed: impl Fn(&str) -> bool,
) -> Option<SharedString> {
    families
        .into_iter()
        .find(|family| installed(family))
        .map(SharedString::from)
}

/// The interface font and its size.
fn text(cx: &mut App) {
    let shared = crate::settings::current(cx).clone();
    let family: SharedString = match shared.ui_font.as_str() {
        "" => default_font(cx),
        chosen => chosen.to_string().into(),
    };
    let size = shared.ui_text_size;
    // Listing fonts is slow; only a chosen family needs it.
    if !shared.ui_font.is_empty()
        && !cx
            .text_system()
            .all_font_names()
            .iter()
            .any(|name| *name == *family)
    {
        log::warn!("theme: no font family {family} on this system; text falls back");
    }
    Theme::update(cx, |theme| {
        theme.font_family = family.clone();
        theme.font_scale = size as f32 / UI_TEXT_SIZES.2 as f32;
    });
    log::info!("theme: interface text {family} at {size} px");
}

fn motion(cx: &mut App) {
    let software = cx
        .try_global::<Software>()
        .is_some_and(|software| software.0);
    let (reduce, said) =
        accessibility::reduce_motion(crate::settings::current(cx).motion, software);
    cx.set_reduce_motion(reduce);
    Theme::update(cx, |theme| theme.reduced_motion = reduce);
    // The decision's only log line.
    log::info!("theme: reduced motion {said}");
}

/// The first window's renderer draws on the CPU (R20.63).
struct Software(bool);

impl Global for Software {}

/// Reads the first window's renderer; a software one stills motion.
pub fn follow_renderer(window: &Window, cx: &mut App) {
    if cx.has_global::<Software>() {
        return;
    }
    let specs = window.gpu_specs();
    let software = specs
        .as_ref()
        .is_some_and(|specs| specs.is_software_emulated);
    let name = specs
        .as_ref()
        .map_or("unknown", |specs| specs.device_name.as_str());
    log::info!("theme: renderer {name}, software {software}");
    cx.set_global(Software(software));
    motion(cx);
}

fn scrollbars(cx: &mut App) {
    let shown = crate::settings::current(cx).always_scrollbars;
    Theme::update(cx, |theme| theme.scrollbars_shown = shown);
    log::info!(
        "theme: scrollbars {}",
        if shown { "always shown" } else { "fade" }
    );
}

/// The system's text scale, defaulting to 1.0 if unusable.
pub(crate) fn text_scale(cx: &App) -> f32 {
    sanitize_scale(cx.text_scale_factor())
}

fn sanitize_scale(scale: f32) -> f32 {
    if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        1.0
    }
}

/// One rem at the system's text scale.
pub(crate) fn rem_size(cx: &App) -> Pixels {
    let base = cx
        .try_global::<Theme>()
        .map_or(px(16.0), |theme| theme.base_rem());
    base * text_scale(cx)
}

/// Applies the system's text scale to `window`.
pub(crate) fn scale_window(window: &mut Window, cx: &App) {
    let target = rem_size(cx);
    if window.rem_size() != target {
        window.set_rem_size(target);
        window.refresh();
    }
}

fn scale_windows(cx: &mut App) {
    let factor = text_scale(cx);
    let target = rem_size(cx);
    log::info!("theme: text scale {factor}, rem {target:?}");
    apply_rem_size(target, cx);
}

fn apply_rem_size(target: Pixels, cx: &mut App) {
    for handle in cx.windows() {
        let _ = handle.update(cx, |_, window, _| {
            if window.rem_size() != target {
                window.set_rem_size(target);
                window.refresh();
            }
        });
    }
}

/// Follows system appearance and applies system text scale.
pub fn follow_system(window: &mut Window, cx: &App) {
    scale_window(window, cx);
    window
        .observe_window_appearance(|_, cx| apply(cx, false))
        .detach();
}

fn apply(cx: &mut App, at_once: bool) {
    let settings = cx.global::<ThemeSettings>().clone();
    let omarchy = cx.global::<OmarchyState>().0.clone();
    let set_mode = |mode: Mode, cx: &mut App| {
        if at_once {
            Theme::set_mode_now(mode, cx);
        } else {
            Theme::set_mode(mode, cx);
        }
    };

    if let Some(theme) = omarchy.filter(|_| {
        settings.preset == ThemePreset::Default
            && settings.appearance == Appearance::System
            && settings.omarchy_sync
    }) {
        let other = if theme.mode == Mode::Dark {
            Mode::Light
        } else {
            Mode::Dark
        };
        Theme::set_palette(theme.mode, Some(theme.palette.clone()), cx);
        Theme::set_palette(other, None, cx);
        cx.set_window_appearance(Some(window_appearance(theme.mode)));
        set_mode(theme.mode, cx);
        log::info!(
            "theme: omarchy {} applied, {:?}",
            theme.name.as_deref().unwrap_or("unnamed"),
            theme.mode
        );
        return;
    }

    Theme::set_palette(
        Mode::Light,
        presets::palette(settings.preset, Mode::Light),
        cx,
    );
    Theme::set_palette(
        Mode::Dark,
        presets::palette(settings.preset, Mode::Dark),
        cx,
    );
    let mode = match settings.appearance {
        Appearance::System => {
            cx.set_window_appearance(None);
            Mode::from(cx.window_appearance())
        }
        Appearance::Light => {
            cx.set_window_appearance(Some(WindowAppearance::Light));
            Mode::Light
        }
        Appearance::Dark => {
            cx.set_window_appearance(Some(WindowAppearance::Dark));
            Mode::Dark
        }
    };
    set_mode(mode, cx);
    log::info!(
        "theme: preset {} applied, {:?}",
        settings.preset.word(),
        mode
    );
}

fn window_appearance(mode: Mode) -> WindowAppearance {
    match mode {
        Mode::Light => WindowAppearance::Light,
        Mode::Dark => WindowAppearance::Dark,
    }
}

#[cfg(test)]
mod tests {
    use gpui::{EmptyView, TestAppContext, px};

    use super::{apply_rem_size, sanitize_scale, system_font};

    #[test]
    fn the_default_is_the_first_installed_family_and_stops_there() {
        let families = || {
            ["Segoe UI Variable Text", ".SystemUIFont"]
                .map(String::from)
                .into_iter()
                .chain(std::iter::once_with(|| {
                    panic!("asked past the first found")
                }))
        };
        let only_system = |family: &str| family == ".SystemUIFont";
        assert_eq!(
            system_font(families(), only_system).as_deref(),
            Some(".SystemUIFont")
        );
        assert_eq!(
            system_font(families(), |_| true).as_deref(),
            Some("Segoe UI Variable Text")
        );
        assert_eq!(system_font(Vec::new(), |_| true), None);
    }

    #[test]
    fn system_text_scale_rejects_unusable_factors() {
        assert_eq!(sanitize_scale(1.0), 1.0);
        assert_eq!(sanitize_scale(1.6364), 1.6364);
        assert_eq!(sanitize_scale(0.75), 0.75);
        assert_eq!(sanitize_scale(0.0), 1.0);
        assert_eq!(sanitize_scale(-1.5), 1.0);
        assert_eq!(sanitize_scale(f32::NAN), 1.0);
        assert_eq!(sanitize_scale(f32::INFINITY), 1.0);
    }

    #[gpui::test]
    fn text_scale_updates_every_open_window(cx: &mut TestAppContext) {
        let first = cx.add_window(|_, _| EmptyView);
        let second = cx.add_window(|_, _| EmptyView);
        let target = px(16.0 * 1.6364);
        cx.update(|cx| apply_rem_size(target, cx));
        assert_eq!(
            first.update(cx, |_, window, _| window.rem_size()).unwrap(),
            target
        );
        assert_eq!(
            second.update(cx, |_, window, _| window.rem_size()).unwrap(),
            target
        );
    }
}
