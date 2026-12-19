//! Theme scope, appearance mode and minimalist preset picker.

use ely_gpui_component::{
    buttons::SegmentedControl,
    primitives::{FocusRing as _, Icon, IconName},
    settings::{self as kit, SettingsRow, SettingsSection, ThemeSelector},
    theme::{ActiveTheme as _, IconSize, Mode, TextSize},
};
use ely_platform::{
    AppId,
    settings::{APPEARANCE, AppTheme, Appearance, THEME, ThemePreset, word},
};
use gpui::{
    AnyElement, App, InteractiveElement as _, IntoElement, ParentElement as _, Role,
    StatefulInteractiveElement as _, Styled as _, div, rems,
};

use super::app_theme;
use crate::{i18n::text, theme::presets};

/// Applies `preset` to this app or every app.
pub(crate) fn pick_preset(preset: ThemePreset, cx: &mut App) {
    if let Some(own) = app_theme::current(cx) {
        app_theme::set(Some(AppTheme { preset, ..own }), cx);
    } else {
        super::picks::pick(THEME, preset.word().into(), cx);
    }
}

/// Applies `appearance` to this app or every app.
pub(crate) fn pick_appearance(appearance: Appearance, cx: &mut App) {
    if let Some(own) = app_theme::current(cx) {
        app_theme::set(Some(AppTheme { appearance, ..own }), cx);
    } else {
        super::picks::pick(APPEARANCE, word(&Appearance::ALL, &appearance).into(), cx);
    }
}

/// Adds scope, appearance and theme swatch rows to `section`.
pub(super) fn rows(section: SettingsSection, app: AppId, cx: &App) -> SettingsSection {
    let own = app_theme::current(cx);
    // Picks still being written show, and are what gets copied.
    let (preset, appearance) = app_theme::shown(cx);
    let individual = own.is_some();

    let scope = SegmentedControl::new(
        "settings-theme-scope",
        if individual { "app" } else { "all" },
    )
    .segment("all", text(cx, "settings.theme.scope.all", &[]), None)
    .segment(
        "app",
        text(cx, "settings.theme.scope.app", &[("app", app.name())]),
        None,
    )
    .on_change(move |chosen, _, cx| {
        if chosen.as_ref() == "app" {
            let (preset, appearance) = app_theme::shown(cx);
            app_theme::set(Some(AppTheme { preset, appearance }), cx);
        } else {
            app_theme::set(None, cx);
        }
    });

    let kit_mode = match appearance {
        Appearance::System => kit::Appearance::System,
        Appearance::Light => kit::Appearance::Light,
        Appearance::Dark => kit::Appearance::Dark,
    };
    let mode_picker = ThemeSelector::new("settings-appearance", kit_mode, |chosen, _, cx| {
        let appearance = match chosen {
            kit::Appearance::System => Appearance::System,
            kit::Appearance::Light => Appearance::Light,
            kit::Appearance::Dark => Appearance::Dark,
        };
        pick_appearance(appearance, cx);
    });

    let preview_mode = match appearance {
        Appearance::Light => Mode::Light,
        Appearance::Dark => Mode::Dark,
        Appearance::System => cx.theme().mode(),
    };
    let cards: Vec<AnyElement> = ThemePreset::ALL
        .into_iter()
        .map(|(item, key)| swatch_card(item, key, item == preset, preview_mode, cx))
        .collect();
    let grid = div()
        .debug_selector(|| "settings-theme-grid".into())
        .w_full()
        .grid()
        .grid_cols(3)
        .gap_2()
        .children(cards);

    section
        .row(
            SettingsRow::new(text(cx, "settings.theme.scope", &[])).control(
                div()
                    .debug_selector(|| "settings-theme-scope".into())
                    .child(scope),
            ),
        )
        .row(SettingsRow::new(text(cx, "settings.appearance", &[])).control(mode_picker))
        .row(SettingsRow::new(text(cx, "settings.theme", &[])).control(grid))
}

fn swatch_card(
    preset: ThemePreset,
    key: &'static str,
    selected: bool,
    mode: Mode,
    cx: &App,
) -> AnyElement {
    let theme = cx.theme();
    let colors = &theme.colors;
    let (bg, surface, accent) = presets::swatch(preset, mode);
    let label = text(cx, &format!("settings.theme.{key}"), &[]);
    let id = format!("settings-theme-{key}");
    let selector = id.clone();
    let preview = div()
        .w_full()
        .h(rems(20.0 / 16.0))
        .rounded_sm()
        .overflow_hidden()
        .border_1()
        .border_color(colors.border)
        .bg(bg)
        .flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .w(rems(26.0 / 16.0))
                .h_full()
                .bg(surface)
                .border_r_1()
                .border_color(colors.border),
        )
        .child(
            div()
                .mr_1p5()
                .size(rems(10.0 / 16.0))
                .rounded_full()
                .bg(accent),
        );
    let mut foot = div().flex().items_center().justify_between().gap_1().child(
        div()
            .text_size(theme.text_size(TextSize::Xs))
            .font_weight(gpui::FontWeight::MEDIUM)
            .text_color(colors.fg)
            .child(label.clone()),
    );
    if selected {
        foot = foot.child(
            Icon::new(IconName::Check)
                .size(IconSize::Xs)
                .color(colors.accent),
        );
    }
    div()
        .id(id)
        .debug_selector(move || selector.clone())
        .role(Role::Button)
        .aria_selected(selected)
        .aria_label(label)
        .tab_index(0)
        .focus_ring(cx)
        .w_full()
        .min_w(rems(108.0 / 16.0))
        .p_2()
        .rounded_md()
        .border_1()
        .border_color(if selected {
            colors.accent
        } else {
            colors.border
        })
        .bg(colors.surface)
        .hover(|style| style.bg(colors.hover))
        .cursor_pointer()
        .flex()
        .flex_col()
        .gap_1p5()
        .child(preview)
        .child(foot)
        .on_click(move |_, _, cx| pick_preset(preset, cx))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use ely_platform::{
        AppId,
        settings::{AppTheme, Appearance, ThemePreset},
    };
    use gpui::{Modifiers, TestAppContext, VisualTestContext};

    use super::super::{app_theme, window::SettingsView};

    #[gpui::test]
    fn theme_picker_applies_to_all_apps_or_individually(cx: &mut TestAppContext) {
        let _root = ely_platform::test_root();
        let _turn = crate::settings::SHARED_FILE
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        cx.update(|cx| {
            ely_gpui_component::init_for_tests(cx);
            super::super::install_defaults(cx);
            crate::theme::install(cx);
            crate::i18n::install_as("en-US", cx);
        });
        let window = cx.add_window(|window, cx| SettingsView::new(AppId::Doc, window, cx));
        let mut shown = VisualTestContext::from_window(window.into(), cx);
        shown.simulate_resize(gpui::size(gpui::px(760.0), gpui::px(560.0)));
        shown.run_until_parked();

        // Shared scope: picking Nordic sets shared theme for every app.
        let nordic = shown
            .debug_bounds("settings-theme-nordic")
            .expect("nordic card");
        shown.simulate_click(nordic.center(), Modifiers::none());
        shown.run_until_parked();
        shown.update(|_, cx| {
            assert_eq!(super::super::current(cx).theme, ThemePreset::Nordic);
            assert_eq!(app_theme::current(cx), None);
            assert_eq!(
                cx.global::<crate::theme::ThemeSettings>().preset,
                ThemePreset::Nordic
            );
        });

        // Switch to individual scope and pick Paper: shared stays Nordic.
        shown.update(|_, cx| {
            app_theme::set(
                Some(AppTheme {
                    preset: ThemePreset::Nordic,
                    appearance: Appearance::System,
                }),
                cx,
            );
        });
        shown.run_until_parked();
        let paper = shown
            .debug_bounds("settings-theme-paper")
            .expect("paper card");
        shown.simulate_click(paper.center(), Modifiers::none());
        shown.run_until_parked();
        shown.update(|_, cx| {
            assert_eq!(super::super::current(cx).theme, ThemePreset::Nordic);
            assert_eq!(
                app_theme::current(cx).map(|own| own.preset),
                Some(ThemePreset::Paper)
            );
            assert_eq!(
                cx.global::<crate::theme::ThemeSettings>().preset,
                ThemePreset::Paper
            );
        });

        // Returning to all-apps scope clears override and restores Nordic.
        shown.update(|_, cx| app_theme::set(None, cx));
        shown.run_until_parked();
        shown.update(|_, cx| {
            assert_eq!(app_theme::current(cx), None);
            assert_eq!(
                cx.global::<crate::theme::ThemeSettings>().preset,
                ThemePreset::Nordic
            );
        });
    }

    #[gpui::test]
    fn the_scope_control_copies_picks_still_being_written(cx: &mut TestAppContext) {
        let _root = ely_platform::test_root();
        let _turn = crate::settings::SHARED_FILE
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        cx.update(|cx| {
            ely_gpui_component::init_for_tests(cx);
            super::super::install_defaults(cx);
            crate::theme::install(cx);
            crate::i18n::install_as("en-US", cx);
        });
        let window = cx.add_window(|window, cx| SettingsView::new(AppId::Doc, window, cx));
        let mut shown = VisualTestContext::from_window(window.into(), cx);
        shown.simulate_resize(gpui::size(gpui::px(760.0), gpui::px(560.0)));
        shown.run_until_parked();
        let go = super::super::writes::gate(&mut shown);
        let sage = shown
            .debug_bounds("settings-theme-sage")
            .expect("sage card");
        shown.simulate_click(sage.center(), Modifiers::none());
        shown.update(|_, cx| {
            super::super::picks::pick(ely_platform::settings::APPEARANCE, "dark".into(), cx)
        });
        shown.update(|window, cx| window.draw(cx).clear(cx));
        // The scope control's second half: only this app.
        let scope = shown
            .debug_bounds("settings-theme-scope")
            .expect("scope control");
        let only = gpui::point(scope.left() + scope.size.width * 0.75, scope.center().y);
        shown.simulate_click(only, Modifiers::none());
        shown.update(|_, cx| {
            let own = app_theme::current(cx).expect("its own theme");
            assert_eq!(
                (own.preset, own.appearance),
                (ThemePreset::Sage, Appearance::Dark),
                "what was picked, not the file"
            );
        });
        go.send(()).expect("the gate waits");
        shown.run_until_parked();
    }
}
