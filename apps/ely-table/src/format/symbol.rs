//! A button drawing a symbol, spoken by its action (UX-12).

use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    primitives::Tooltip,
    theme::{ActiveTheme as _, ControlSize, TextSize},
};
use gpui::{
    AnyElement, App, FontWeight, Hsla, InteractiveElement as _, IntoElement, ParentElement as _,
    SharedString, StatefulInteractiveElement as _, Styled as _, Window, div,
};

/// Library buttons speak labels; the symbol draws over one.
pub(super) fn symbol(
    id: SharedString,
    (symbol, name): (&'static str, SharedString),
    off: bool,
    press: impl Fn(&mut Window, &mut App) + 'static,
    cx: &App,
) -> AnyElement {
    let theme = cx.theme();
    let size = ControlSize::Sm;
    let glyph = |color: Hsla| {
        div()
            .text_size(theme.text_size(TextSize::Sm))
            .font_weight(FontWeight::MEDIUM)
            .text_color(color)
            .child(symbol)
    };
    let shown = match off {
        true => theme.colors.fg.opacity(0.45),
        false => theme.colors.fg,
    };
    let button = Button::new(id.clone(), "")
        .name(name.clone())
        .variant(ButtonVariant::Ghost)
        .size(size)
        .full_width()
        .disabled(off)
        .on_click(move |_, window, cx| press(window, cx));
    div()
        .id(SharedString::from(format!("{id}-tip")))
        .relative()
        .flex()
        .items_center()
        .h(theme.control_height(size))
        .px(theme.control_padding(size))
        // An unseen copy sizes the box.
        .child(glyph(gpui::transparent_black()))
        .child(div().absolute().inset_0().child(button))
        .child(
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .child(glyph(shown)),
        )
        .tooltip(Tooltip::text(name))
        .into_any_element()
}
