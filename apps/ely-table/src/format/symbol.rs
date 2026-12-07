//! A button drawing a symbol, spoken by its action (UX-12).

use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    primitives::Tooltip,
    theme::ControlSize,
};
use gpui::{
    AnyElement, App, InteractiveElement as _, IntoElement, ParentElement as _, SharedString,
    StatefulInteractiveElement as _, Window, div,
};

/// The symbol draws; its name speaks.
pub(super) fn symbol(
    id: SharedString,
    (symbol, name): (&'static str, SharedString),
    off: bool,
    press: impl Fn(&mut Window, &mut App) + 'static,
    _: &App,
) -> AnyElement {
    let button = Button::new(id.clone(), symbol)
        .name(name.clone())
        .variant(ButtonVariant::Ghost)
        .size(ControlSize::Sm)
        .disabled(off)
        .on_click(move |_, window, cx| press(window, cx));
    div()
        .id(SharedString::from(format!("{id}-tip")))
        .child(button)
        .tooltip(Tooltip::text(name))
        .into_any_element()
}
