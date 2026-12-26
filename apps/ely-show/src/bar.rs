//! The formatting and quick-insert toolbar above the slide.

use ely_gpui_component::{
    buttons::{IconButton, ToggleButton, ToggleItem},
    primitives::IconName,
    shell::{Toolbar, ToolbarGroup, ToolbarScroll, ToolbarSeparator},
    theme::{ActiveTheme as _, ControlSize},
};
use ely_office::{
    panel::{Panel as _, color_state, font_box, palette_with, size_box, toggle},
    prelude::*,
};
use gpui::{
    Action, AnyElement, App, Context, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, SharedString, Styled as _, Subscription, WeakEntity, Window, div,
    rems,
};

use crate::deck::Deck;
use crate::design::{Panel, on_deck};
use crate::insert::{
    InsertChart, InsertPicture, InsertRectangle, InsertTable, InsertTextBox, ShowRemarks,
};
use crate::slides::NewSlide;

/// A group of controls, each keyed for its focus.
type Group = Vec<(&'static str, AnyElement)>;

/// PowerPoint's Home row: slides, insert, text, and tools.
pub struct Bar {
    deck: WeakEntity<Deck>,
    panel: Entity<Panel>,
    follow: ToolbarScroll,
    _panel: Subscription,
}

impl Bar {
    pub fn new(deck: WeakEntity<Deck>, panel: Entity<Panel>, cx: &mut Context<Self>) -> Self {
        let observed = cx.observe(&panel, |_, _, cx| cx.notify());
        Bar {
            deck,
            panel,
            follow: ToolbarScroll::new(),
            _panel: observed,
        }
    }
}

impl Render for Bar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(deck) = self.deck.upgrade() else {
            return div().into_any_element();
        };
        let (undo, redo, masters, remarks) = {
            let read = deck.read(cx);
            let Some(tab) = read.active_tab() else {
                return div().into_any_element();
            };
            let (undo, redo) = ely_office::undo_able(tab.view.read(cx));
            (undo, redo, tab.extra.masters, read.remarks_open)
        };
        let groups = self.panel.update(cx, |panel, cx| {
            panel.toolbar((undo, redo), masters, remarks, window, cx)
        });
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
            .strip("show-bar", bar)
            .debug_selector(|| "show-bar".into())
            .border_b_1()
            .border_color(cx.theme().colors.border)
            .into_any_element()
    }
}

/// An icon button that dispatches `action`, with optional disable reason.
fn action_button<A: Action + Clone>(
    (id, icon, tip, why): (&'static str, IconName, &str, &str),
    disabled: bool,
    action: A,
    cx: &App,
) -> AnyElement {
    let said = Deck::text(cx, if disabled { why } else { tip }, &[]);
    let selector = format!("{id} {said}");
    let button = IconButton::new(id, icon)
        .size(ControlSize::Sm)
        .tooltip(said)
        .disabled(disabled)
        .on_click(move |_, window, cx| window.dispatch_action(Box::new(action.clone()), cx));
    div()
        .debug_selector(move || selector)
        .child(button)
        .into_any_element()
}

impl Panel {
    /// One-click toolbar groups for the active deck.
    fn toolbar(
        &self,
        (undo, redo): (bool, bool),
        masters: bool,
        remarks: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<Group> {
        let why_text = "show.object.why_text";
        let why_master = "show.masters.busy";
        let history: Group = vec![
            (
                "undo",
                ely_office::history_button(
                    (
                        "show-bar-undo",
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
                        "show-bar-redo",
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
        let slides: Group = vec![(
            "slide-new",
            action_button(
                (
                    "show-bar-slide-new",
                    IconName::Plus,
                    "show.slide.new",
                    why_master,
                ),
                masters,
                NewSlide,
                cx,
            ),
        )];
        let insert: Group = vec![
            (
                "insert-text",
                action_button(
                    (
                        "show-bar-insert-text",
                        IconName::Type,
                        "show.insert.text",
                        "",
                    ),
                    false,
                    InsertTextBox,
                    cx,
                ),
            ),
            (
                "insert-rect",
                action_button(
                    (
                        "show-bar-insert-rect",
                        IconName::Square,
                        "show.insert.rectangle",
                        "",
                    ),
                    false,
                    InsertRectangle,
                    cx,
                ),
            ),
            (
                "insert-picture",
                action_button(
                    (
                        "show-bar-insert-picture",
                        IconName::Image,
                        "show.insert.picture",
                        "",
                    ),
                    false,
                    InsertPicture,
                    cx,
                ),
            ),
            (
                "insert-table",
                action_button(
                    (
                        "show-bar-insert-table",
                        IconName::Table,
                        "show.insert.table",
                        why_master,
                    ),
                    masters,
                    InsertTable,
                    cx,
                ),
            ),
            (
                "insert-chart",
                action_button(
                    (
                        "show-bar-insert-chart",
                        IconName::ChartColumn,
                        "show.insert.chart",
                        why_master,
                    ),
                    masters,
                    InsertChart,
                    cx,
                ),
            ),
        ];
        let fonts = self.fonts(cx);
        let font = font_box(
            self,
            ("show-bar-font", Deck::text(cx, "show.object.font", &[])),
            &fonts,
            window,
            cx,
        );
        let size = size_box(
            self,
            (
                "show-bar-size",
                Deck::text(cx, "show.object.font_size", &[]),
            ),
            window,
            cx,
        );
        let typeface: Group = vec![
            ("font", div().w(rems(8.5)).child(font).into_any_element()),
            ("size", div().w(rems(3.75)).child(size).into_any_element()),
            (
                "grow",
                self.bar_cmd(
                    "format.grow",
                    ".uno:Grow",
                    IconName::AArrowUp,
                    ("show.format.grow", why_text),
                    cx,
                ),
            ),
            (
                "shrink",
                self.bar_cmd(
                    "format.shrink",
                    ".uno:Shrink",
                    IconName::AArrowDown,
                    ("show.format.shrink", why_text),
                    cx,
                ),
            ),
        ];
        let this = cx.entity();
        let ink = color_state(self, ".uno:FontColor", cx);
        let color = palette_with(
            &this,
            "show-bar-",
            "format.color",
            (ink, "office.props.automatic"),
            None,
            cx,
        );
        let marks: Group = vec![
            (
                "bold",
                self.bar_toggle("format.bold", IconName::Bold, "doc.props.bold", cx),
            ),
            (
                "italic",
                self.bar_toggle("format.italic", IconName::Italic, "doc.props.italic", cx),
            ),
            (
                "underline",
                self.bar_toggle(
                    "format.underline",
                    IconName::Underline,
                    "doc.props.underline",
                    cx,
                ),
            ),
            ("color", color),
            (
                "clear",
                self.bar_cmd(
                    "show.clear_format",
                    ".uno:SetDefault",
                    IconName::Eraser,
                    ("show.format.clear", why_text),
                    cx,
                ),
            ),
        ];
        let paragraph: Group = vec![
            (
                "left",
                self.bar_toggle("paragraph.left", IconName::AlignLeft, "doc.props.left", cx),
            ),
            (
                "center",
                self.bar_toggle(
                    "paragraph.center",
                    IconName::AlignCenter,
                    "doc.props.center",
                    cx,
                ),
            ),
            (
                "right",
                self.bar_toggle(
                    "paragraph.right",
                    IconName::AlignRight,
                    "doc.props.right",
                    cx,
                ),
            ),
            (
                "bullets",
                self.bar_toggle("list.bullets", IconName::List, "doc.props.bullets", cx),
            ),
            (
                "numbering",
                self.bar_toggle(
                    "list.numbering",
                    IconName::ListOrdered,
                    "doc.props.numbering",
                    cx,
                ),
            ),
        ];
        let remarks_label = Deck::text(cx, "show.view.remarks", &[]);
        let remarks_item = ToggleItem::new("show-bar-remarks")
            .icon(IconName::MessageSquare)
            .tooltip(remarks_label.clone())
            .name(remarks_label);
        let remarks_toggle = ToggleButton::new("show-bar-remarks", remarks_item, remarks)
            .size(ControlSize::Sm)
            .on_toggle(|_, window, cx| window.dispatch_action(Box::new(ShowRemarks), cx));
        let tools: Group = vec![
            (
                "find",
                action_button(
                    ("show-bar-find", IconName::Search, "office.find.open", ""),
                    false,
                    ely_office::FindReplace,
                    cx,
                ),
            ),
            (
                "remarks",
                div()
                    .debug_selector(|| "show-bar remarks".into())
                    .child(remarks_toggle)
                    .into_any_element(),
            ),
        ];
        vec![history, slides, insert, typeface, marks, paragraph, tools]
    }

    fn bar_toggle(
        &self,
        command: &'static str,
        icon: IconName,
        tip: &str,
        cx: &Context<Self>,
    ) -> AnyElement {
        let button = toggle(
            self,
            command,
            (Some(icon), ""),
            (tip, "show.object.why_text"),
            cx,
        );
        div()
            .debug_selector(move || format!("show-bar {command}"))
            .child(button)
            .into_any_element()
    }

    fn bar_cmd(
        &self,
        command: &'static str,
        uno: &'static str,
        icon: IconName,
        (tip, why): (&str, &str),
        cx: &Context<Self>,
    ) -> AnyElement {
        let deck = self.deck.clone();
        let disabled = self.state(uno, cx).as_deref() == Some("disabled");
        let said = Deck::text(cx, if disabled { why } else { tip }, &[]);
        let id = SharedString::from(format!("show-bar-{command}"));
        let button = IconButton::new(id, icon)
            .size(ControlSize::Sm)
            .tooltip(said)
            .disabled(disabled)
            .on_click(move |_, _, cx| {
                on_deck(&deck, cx, |deck, cx| deck.object_command(command, &[], cx))
            });
        div()
            .debug_selector(move || format!("show-bar {command}"))
            .child(button)
            .into_any_element()
    }
}
