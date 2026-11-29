//! The right panel's hide button, and its way back.

use ely_gpui_component::{
    buttons::{ButtonVariant, IconButton},
    primitives::{FocusRing as _, IconName},
    theme::{ActiveTheme as _, ControlSize},
};
use gpui::{
    AnyElement, App, InteractiveElement as _, IntoElement, ParentElement as _, Role,
    StatefulInteractiveElement as _, Styled as _, div, px,
};

/// Width of the column that brings the panel back.
const STRIP: f32 = 12.0;

/// The right panel's header, with its hide button.
pub(super) fn bar(cx: &App) -> AnyElement {
    let colors = &cx.theme().colors;
    let hide = IconButton::new("right-panel-hide", IconName::PinOff)
        .size(ControlSize::Sm)
        .variant(ButtonVariant::Ghost)
        .tooltip(crate::i18n::text(cx, "panel.right.hide", &[]))
        .on_click(|_, window, cx| {
            crate::settings::panels::show(false, false, cx);
            window.refresh();
        });
    div()
        .h(px(28.0))
        .px_2()
        .flex_none()
        .flex()
        .items_center()
        .border_b_1()
        .border_color(colors.border)
        .child(div().debug_selector(|| "right-panel-hide".into()).child(hide))
        .into_any_element()
}

/// A narrow column beside the content; pressed, the panel returns.
pub(super) fn strip(cx: &App) -> AnyElement {
    let colors = &cx.theme().colors;
    div()
        .id("right-panel-show")
        .debug_selector(|| "right-panel-show".into())
        .role(Role::Button)
        .aria_label(crate::i18n::text(cx, "panel.right.pin", &[]))
        .tab_index(0)
        .focus_ring(cx)
        .group("right-panel-show")
        .flex_none()
        .w(px(STRIP))
        .h_full()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .on_click(|_, window, cx| {
            crate::settings::panels::show(false, true, cx);
            window.refresh();
        })
        .child(
            div()
                .w(px(3.0))
                .h(px(48.0))
                .rounded_full()
                .bg(colors.border)
                .group_hover("right-panel-show", |style| style.bg(colors.accent)),
        )
        .into_any_element()
}
