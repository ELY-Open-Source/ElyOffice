//! The formatting toolbar above the formula bar.

use ely_gpui_component::{
    buttons::{Button, ButtonVariant, IconButton},
    primitives::{IconName, Tooltip},
    shell::{Toolbar, ToolbarGroup, ToolbarSeparator},
    theme::{ActiveTheme as _, ControlSize},
};
use ely_office::panel::{font_box, size_box};
use gpui::{
    AnyElement, Context, Entity, InteractiveElement as _, IntoElement, ParentElement as _, Render,
    SharedString, StatefulInteractiveElement as _, Styled as _, Subscription, Window, div, rems,
};

use super::{
    Panel,
    colors::{FILL, TEXT},
    row, run,
};
use crate::book::Book;

/// Excel's Home row: the panel's commands, one click away.
pub struct Bar {
    panel: Entity<Panel>,
    _panel: Subscription,
}

impl Bar {
    pub fn new(panel: Entity<Panel>, cx: &mut Context<Self>) -> Self {
        let observed = cx.observe(&panel, |_, _, cx| cx.notify());
        Bar { panel, _panel: observed }
    }
}

impl Render for Bar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.panel.update(cx, |panel, cx| panel.toolbar(window, cx))
    }
}

impl Panel {
    /// Text style toggles and format tools for `prefix`.
    pub(super) fn style_row(&self, prefix: &'static str, cx: &Context<Self>) -> AnyElement {
        row([
            self.toggle(prefix, "format.bold", Some(IconName::Bold), "table.format.bold", cx),
            self.toggle(prefix, "format.italic", Some(IconName::Italic), "table.format.italic", cx),
            self.toggle(prefix, "format.underline", Some(IconName::Underline), "table.format.underline", cx),
            self.toggle(prefix, "format.strikeout", Some(IconName::Strikethrough), "table.format.strikeout", cx),
            self.toggle(prefix, "format.paint", Some(IconName::Brush), "table.format.paint", cx),
            self.icon_cmd(prefix, "format.clear", IconName::Eraser, "table.format.clear", cx),
        ])
    }

    /// Increase and decrease decimal buttons for `prefix`.
    pub(super) fn decimals_row(&self, prefix: &'static str, cx: &Context<Self>) -> AnyElement {
        row([
            self.text_cmd(prefix, "number.inc_decimals", ".0→", "table.format.inc_decimals", cx),
            self.text_cmd(prefix, "number.dec_decimals", ".0←", "table.format.dec_decimals", cx),
        ])
    }

    fn icon_cmd(
        &self,
        prefix: &'static str,
        command: &'static str,
        icon: IconName,
        tip: &str,
        cx: &Context<Self>,
    ) -> AnyElement {
        let book = self.book.clone();
        let button = IconButton::new(SharedString::from(format!("{prefix}-{command}")), icon)
            .size(ControlSize::Sm)
            .tooltip(Book::text(cx, tip, &[]))
            .on_click(move |_, _, cx| run(&book, command, &[], cx));
        div()
            .debug_selector(move || format!("{prefix} {command}"))
            .child(button)
            .into_any_element()
    }

    fn text_cmd(
        &self,
        prefix: &'static str,
        command: &'static str,
        label: &'static str,
        tip: &str,
        cx: &Context<Self>,
    ) -> AnyElement {
        let book = self.book.clone();
        let tip = Book::text(cx, tip, &[]);
        let id = SharedString::from(format!("{prefix}-{command}"));
        let button = Button::new(id.clone(), label)
            .variant(ButtonVariant::Ghost)
            .size(ControlSize::Sm)
            .on_click(move |_, _, cx| run(&book, command, &[], cx));
        div()
            .id(SharedString::from(format!("{prefix}-{command}-tip")))
            .debug_selector(move || format!("{prefix} {command}"))
            .tooltip(Tooltip::text(tip))
            .child(button)
            .into_any_element()
    }

    fn toolbar(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(shown) = &self.shown else {
            return div().into_any_element();
        };
        let prefix = "table-bar";
        let (undo, redo) = ely_office::undo_able(shown.view.read(cx));
        let history = ToolbarGroup::new()
            .child(history(("table-bar-undo", IconName::Undo2, "office.undo", "office.why.undo"), undo, ely_office::Undo, cx))
            .child(history(("table-bar-redo", IconName::Redo2, "office.redo", "office.why.redo"), redo, ely_office::Redo, cx));
        let font = font_box(self, ("table-bar-font", Book::text(cx, "table.format.font", &[])), &self.fonts, window, cx);
        let size = size_box(self, ("table-bar-size", Book::text(cx, "table.format.size", &[])), window, cx);
        let typeface = ToolbarGroup::new()
            .child(div().w(rems(10.)).child(font))
            .child(div().w(rems(4.5)).child(size));
        let marks = ToolbarGroup::new()
            .child(self.toggle(prefix, "format.bold", Some(IconName::Bold), "table.format.bold", cx))
            .child(self.toggle(prefix, "format.italic", Some(IconName::Italic), "table.format.italic", cx))
            .child(self.toggle(prefix, "format.underline", Some(IconName::Underline), "table.format.underline", cx))
            .child(self.toggle(prefix, "format.strikeout", Some(IconName::Strikethrough), "table.format.strikeout", cx))
            .child(self.colors(prefix, &TEXT, cx))
            .child(self.colors(prefix, &FILL, cx));
        let align = ToolbarGroup::new()
            .child(self.toggle(prefix, "align.left", Some(IconName::AlignLeft), "table.format.left", cx))
            .child(self.toggle(prefix, "align.center", Some(IconName::AlignCenter), "table.format.center", cx))
            .child(self.toggle(prefix, "align.right", Some(IconName::AlignRight), "table.format.right", cx))
            .child(self.toggle(prefix, "align.top", Some(IconName::AlignStartHorizontal), "table.format.top", cx))
            .child(self.toggle(prefix, "align.middle", Some(IconName::AlignCenterHorizontal), "table.format.middle", cx))
            .child(self.toggle(prefix, "align.bottom", Some(IconName::AlignEndHorizontal), "table.format.bottom", cx))
            .child(self.toggle(prefix, "cells.wrap", None, "table.format.wrap", cx))
            .child(merge_button(cx));
        let numbers = ToolbarGroup::new()
            .child(self.icon_cmd(prefix, "number.currency", IconName::DollarSign, "table.format.currency", cx))
            .child(self.text_cmd(prefix, "number.percent", "%", "table.format.percent", cx))
            .child(self.text_cmd(prefix, "number.decimal", "0.00", "table.format.decimal", cx))
            .child(self.text_cmd(prefix, "number.inc_decimals", ".0→", "table.format.inc_decimals", cx))
            .child(self.text_cmd(prefix, "number.dec_decimals", ".0←", "table.format.dec_decimals", cx));
        let tools = ToolbarGroup::new()
            .child(self.toggle(prefix, "format.paint", Some(IconName::Brush), "table.format.paint", cx))
            .child(self.icon_cmd(prefix, "format.clear", IconName::Eraser, "table.format.clear", cx));
        let bar = Toolbar::new()
            .child(history)
            .child(ToolbarSeparator)
            .child(typeface)
            .child(ToolbarSeparator)
            .child(marks)
            .child(ToolbarSeparator)
            .child(align)
            .child(ToolbarSeparator)
            .child(numbers)
            .child(ToolbarSeparator)
            .child(tools);
        // Narrow windows scroll it sideways.
        div()
            .id("table-bar")
            .debug_selector(|| "table-bar".into())
            .overflow_x_scroll()
            .border_b_1()
            .border_color(cx.theme().colors.border)
            .child(bar)
            .into_any_element()
    }
}

/// Undo or Redo; greyed, it says why.
fn history<A: gpui::Action + Clone>(
    (id, icon, tip, why): (&'static str, IconName, &str, &str),
    able: bool,
    action: A,
    cx: &Context<Panel>,
) -> impl IntoElement {
    let said = Book::text(cx, if able { tip } else { why }, &[]);
    let selector = format!("{id} {said}");
    let button = IconButton::new(id, icon)
        .size(ControlSize::Sm)
        .tooltip(said)
        .disabled(!able)
        .on_click(move |_, window, cx| window.dispatch_action(Box::new(action.clone()), cx));
    div().debug_selector(move || selector).child(button)
}

/// Dispatches the merge action with its data check.
fn merge_button(cx: &Context<Panel>) -> impl IntoElement {
    let button = IconButton::new("table-bar-merge", IconName::Merge)
        .size(ControlSize::Sm)
        .tooltip(Book::text(cx, "table.cells.merge", &[]))
        .on_click(|_, window, cx| window.dispatch_action(Box::new(crate::cells::Merge), cx));
    div().debug_selector(|| "table-bar cells.merge".into()).child(button)
}
