//! The right panel's hide button, and the hidden panel's peek.

use ely_gpui_component::{
    buttons::{ButtonVariant, IconButton},
    layout::{Edge, EdgePanel},
    primitives::IconName,
    theme::{ActiveTheme as _, ControlSize},
};
use gpui::{
    AnyElement, AnyView, App, InteractiveElement as _, IntoElement, ParentElement as _, Pixels,
    Styled as _, Window, div, rems,
};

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
    let height = cx.theme().control_height(ControlSize::Md);
    div()
        .h(height)
        .px_2()
        .flex_none()
        .flex()
        .items_center()
        .border_b_1()
        .border_color(colors.border)
        .child(
            div()
                .debug_selector(|| "right-panel-hide".into())
                .child(hide),
        )
        .into_any_element()
}

/// The hidden panel, shown on hover; its pin keeps it.
pub(super) fn peek(view: AnyView, width: Pixels, window: &Window, cx: &App) -> AnyElement {
    let colors = &cx.theme().colors;
    let pin = IconButton::new("right-panel-pin", IconName::Pin)
        .size(ControlSize::Sm)
        .variant(ButtonVariant::Ghost)
        .tooltip(crate::i18n::text(cx, "panel.right.pin", &[]))
        .on_click(|_, window, cx| {
            crate::settings::panels::show(false, true, cx);
            window.refresh();
        });
    let header = div()
        .h(cx.theme().control_height(ControlSize::Md))
        .px_2()
        .flex_none()
        .flex()
        .items_center()
        .border_b_1()
        .border_color(colors.border)
        .child(div().debug_selector(|| "right-panel-pin".into()).child(pin));
    let panel = EdgePanel::new(
        "right-panel-peek",
        Edge::Right,
        crate::i18n::text(cx, "panel.right.peek", &[]),
    )
    .width(rems(f32::from(width) / f32::from(window.rem_size())))
    .child(header)
    .child(div().flex_1().min_h_0().child(view));
    div()
        .debug_selector(|| "right-panel-show".into())
        .h_full()
        .child(panel)
        .into_any_element()
}
