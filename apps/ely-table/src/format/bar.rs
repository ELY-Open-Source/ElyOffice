//! The formatting toolbar above the formula bar.

use ely_gpui_component::{
    buttons::IconButton,
    primitives::IconName,
    shell::{Toolbar, ToolbarGroup, ToolbarScroll, ToolbarSeparator},
    theme::{ActiveTheme as _, ControlSize},
};
use ely_office::panel::{font_box, size_box};
use gpui::{
    AnyElement, App, Context, Entity, InteractiveElement as _, IntoElement, ParentElement as _,
    Render, SharedString, Styled as _, Subscription, Window, div, rems,
};

use super::{
    Panel,
    colors::{FILL, TEXT},
    row, run,
    symbol::symbol,
};
use crate::book::Book;

/// A group of controls, each keyed for its focus.
type Group = Vec<(&'static str, AnyElement)>;

/// Excel's Home row: the panel's commands, one click away.
pub struct Bar {
    panel: Entity<Panel>,
    pub(super) follow: ToolbarScroll,
    _panel: Subscription,
}

impl Bar {
    pub fn new(panel: Entity<Panel>, cx: &mut Context<Self>) -> Self {
        let observed = cx.observe(&panel, |_, _, cx| cx.notify());
        Bar {
            panel,
            follow: ToolbarScroll::new(),
            _panel: observed,
        }
    }
}

impl Render for Bar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(groups) = self.panel.update(cx, |panel, cx| panel.toolbar(window, cx)) else {
            return div().into_any_element();
        };
        let mut bar = Toolbar::new();
        for (at, group) in groups.into_iter().enumerate() {
            if at > 0 {
                bar = bar.child(ToolbarSeparator);
            }
            let mut kept = ToolbarGroup::new();
            for (key, item) in group {
                kept = kept.child(self.follow.keep(key, item, window, cx));
            }
            bar = bar.child(kept);
        }
        self.follow
            .strip("table-bar", bar)
            .debug_selector(|| "table-bar".into())
            .border_b_1()
            .border_color(cx.theme().colors.border)
            .into_any_element()
    }
}

impl Panel {
    /// Text style toggles and format tools for `prefix`.
    pub(super) fn style_row(&self, prefix: &'static str, cx: &Context<Self>) -> AnyElement {
        row([
            self.toggle(
                prefix,
                "format.bold",
                Some(IconName::Bold),
                "table.format.bold",
                cx,
            ),
            self.toggle(
                prefix,
                "format.italic",
                Some(IconName::Italic),
                "table.format.italic",
                cx,
            ),
            self.toggle(
                prefix,
                "format.underline",
                Some(IconName::Underline),
                "table.format.underline",
                cx,
            ),
            self.toggle(
                prefix,
                "format.strikeout",
                Some(IconName::Strikethrough),
                "table.format.strikeout",
                cx,
            ),
            self.toggle(
                prefix,
                "format.paint",
                Some(IconName::Brush),
                "table.format.paint",
                cx,
            ),
            self.icon_cmd(
                prefix,
                "format.clear",
                IconName::Eraser,
                "table.format.clear",
                cx,
            ),
        ])
    }

    /// Increase and decrease decimal buttons for `prefix`.
    pub(super) fn decimals_row(&self, prefix: &'static str, cx: &Context<Self>) -> AnyElement {
        row([
            self.decimal_cmd(prefix, true, cx),
            self.decimal_cmd(prefix, false, cx),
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
        let press = move |_: &mut Window, cx: &mut App| run(&book, command, &[], cx);
        let id = SharedString::from(format!("{prefix}-{command}"));
        let button = symbol(id, (label, Book::text(cx, tip, &[])), false, press, cx);
        div()
            .debug_selector(move || format!("{prefix} {command}"))
            .child(button)
            .into_any_element()
    }

    fn toolbar(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<Vec<Group>> {
        let shown = self.shown.as_ref()?;
        let prefix = "table-bar";
        let (undo, redo) = ely_office::undo_able(shown.view.read(cx));
        let history: Group = vec![
            (
                "undo",
                ely_office::history_button(
                    (
                        "table-bar-undo",
                        IconName::Undo2,
                        "office.undo",
                        "office.why.undo",
                    ),
                    undo,
                    ely_office::Undo,
                    cx,
                )
                .into_any_element(),
            ),
            (
                "redo",
                ely_office::history_button(
                    (
                        "table-bar-redo",
                        IconName::Redo2,
                        "office.redo",
                        "office.why.redo",
                    ),
                    redo,
                    ely_office::Redo,
                    cx,
                )
                .into_any_element(),
            ),
        ];
        let font = font_box(
            self,
            ("table-bar-font", Book::text(cx, "table.format.font", &[])),
            &self.fonts,
            window,
            cx,
        );
        let size = size_box(
            self,
            ("table-bar-size", Book::text(cx, "table.format.size", &[])),
            window,
            cx,
        );
        let typeface: Group = vec![
            ("font", div().w(rems(10.)).child(font).into_any_element()),
            ("size", div().w(rems(4.5)).child(size).into_any_element()),
        ];
        let marks: Group = vec![
            (
                "bold",
                self.toggle(
                    prefix,
                    "format.bold",
                    Some(IconName::Bold),
                    "table.format.bold",
                    cx,
                ),
            ),
            (
                "italic",
                self.toggle(
                    prefix,
                    "format.italic",
                    Some(IconName::Italic),
                    "table.format.italic",
                    cx,
                ),
            ),
            (
                "underline",
                self.toggle(
                    prefix,
                    "format.underline",
                    Some(IconName::Underline),
                    "table.format.underline",
                    cx,
                ),
            ),
            (
                "strikeout",
                self.toggle(
                    prefix,
                    "format.strikeout",
                    Some(IconName::Strikethrough),
                    "table.format.strikeout",
                    cx,
                ),
            ),
            ("text", self.colors(prefix, &TEXT, cx).into_any_element()),
            ("fill", self.colors(prefix, &FILL, cx).into_any_element()),
        ];
        let align: Group = vec![
            (
                "left",
                self.toggle(
                    prefix,
                    "align.left",
                    Some(IconName::AlignLeft),
                    "table.format.left",
                    cx,
                ),
            ),
            (
                "center",
                self.toggle(
                    prefix,
                    "align.center",
                    Some(IconName::AlignCenter),
                    "table.format.center",
                    cx,
                ),
            ),
            (
                "right",
                self.toggle(
                    prefix,
                    "align.right",
                    Some(IconName::AlignRight),
                    "table.format.right",
                    cx,
                ),
            ),
            (
                "top",
                self.toggle(
                    prefix,
                    "align.top",
                    Some(IconName::AlignStartHorizontal),
                    "table.format.top",
                    cx,
                ),
            ),
            (
                "middle",
                self.toggle(
                    prefix,
                    "align.middle",
                    Some(IconName::AlignCenterHorizontal),
                    "table.format.middle",
                    cx,
                ),
            ),
            (
                "bottom",
                self.toggle(
                    prefix,
                    "align.bottom",
                    Some(IconName::AlignEndHorizontal),
                    "table.format.bottom",
                    cx,
                ),
            ),
            (
                "wrap",
                self.toggle(prefix, "cells.wrap", None, "table.format.wrap", cx),
            ),
            ("merge", merge_button(cx).into_any_element()),
        ];
        let numbers: Group = vec![
            (
                "currency",
                self.icon_cmd(
                    prefix,
                    "number.currency",
                    IconName::DollarSign,
                    "table.format.currency",
                    cx,
                ),
            ),
            (
                "percent",
                self.text_cmd(prefix, "number.percent", "%", "table.format.percent", cx),
            ),
            (
                "decimal",
                self.text_cmd(prefix, "number.decimal", "0.00", "table.format.decimal", cx),
            ),
            ("more", self.decimal_cmd(prefix, true, cx)),
            ("fewer", self.decimal_cmd(prefix, false, cx)),
        ];
        let tools: Group = vec![
            (
                "paint",
                self.toggle(
                    prefix,
                    "format.paint",
                    Some(IconName::Brush),
                    "table.format.paint",
                    cx,
                ),
            ),
            (
                "clear",
                self.icon_cmd(
                    prefix,
                    "format.clear",
                    IconName::Eraser,
                    "table.format.clear",
                    cx,
                ),
            ),
        ];
        Some(vec![history, typeface, marks, align, numbers, tools])
    }
}

/// Dispatches the merge action with its data check.
fn merge_button(cx: &Context<Panel>) -> impl IntoElement {
    let button = IconButton::new("table-bar-merge", IconName::Merge)
        .size(ControlSize::Sm)
        .tooltip(Book::text(cx, "table.cells.merge", &[]))
        .on_click(|_, window, cx| window.dispatch_action(Box::new(crate::cells::Merge), cx));
    div()
        .debug_selector(|| "table-bar cells.merge".into())
        .child(button)
}
