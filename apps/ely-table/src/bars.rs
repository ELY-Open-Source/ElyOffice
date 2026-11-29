//! The name box, defined-names picker and formula bar (TABLE-03).

use std::ops::Range;

use ely_gpui_component::{
    buttons::IconButton,
    forms::{Input, InputEvent, TextInput},
    overlays::Popover,
    primitives::{FocusRing as _, IconName},
    theme::{ActiveTheme as _, ControlSize},
};
use ely_lok::{LokView, sheet};
use ely_office::prelude::*;
use gpui::{
    AnyElement, AppContext as _, ClickEvent, Context, CursorStyle, Entity, InteractiveElement as _,
    IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, Window, actions, div,
};

mod pick;

use crate::book::Book;

actions!(table, [ToggleFormulaBar]);

pub struct Bars {
    pub name: Entity<TextInput>,
    pub formula: Entity<TextInput>,
    multi: Entity<TextInput>,
    expanded: bool,
    /// Tab, address and content the bars last took.
    shown: Option<(u64, String, String)>,
    /// A bar the user is typing in keeps its text.
    editing: Option<Bar>,
    /// Origin cell when formula editing started.
    origin: Option<(u64, String)>,
    /// Active grid reference picking while building a formula.
    picking: Option<Picking>,
    /// Workbook defined names shown in the name picker.
    defined: Vec<sheet::Name>,
}

struct Picking {
    tab: u64,
    origin: String,
    span: Range<usize>,
    last: String,
}

#[derive(Clone, Copy, PartialEq)]
enum Bar {
    Name,
    Formula,
}

impl Bars {
    pub fn new(window: &mut Window, cx: &mut Context<Book>) -> Bars {
        let (name_label, formula_label) = (
            Book::text(cx, "table.name_box", &[]),
            Book::text(cx, "table.formula", &[]),
        );
        let name = cx.new(|cx| TextInput::new(window, cx).label(name_label));
        let formula = cx.new(|cx| TextInput::new(window, cx).label(formula_label.clone()));
        let multi = cx.new(|cx| TextInput::new(window, cx).multi_line(3, 6).label(formula_label));
        for (input, bar) in [(&name, Bar::Name), (&formula, Bar::Formula), (&multi, Bar::Formula)] {
            cx.subscribe_in(
                input,
                window,
                move |book, input, event, window, cx| match event {
                    InputEvent::Focus => book.on_bar_focus(bar, cx),
                    InputEvent::Blur => book.on_bar_blur(bar, input, cx),
                    InputEvent::Submit => {
                        let text = input.read(cx).text().to_string();
                        book.submit(bar, text, window, cx);
                    }
                    InputEvent::Changed => {}
                },
            )
            .detach();
        }
        Bars {
            name,
            formula,
            multi,
            expanded: false,
            shown: None,
            editing: None,
            origin: None,
            picking: None,
            defined: Vec::new(),
        }
    }

    fn active_formula(&self) -> &Entity<TextInput> {
        if self.expanded { &self.multi } else { &self.formula }
    }

    fn is_formula_active(&self) -> bool {
        self.editing == Some(Bar::Formula) || self.picking.is_some()
    }

    pub fn render(&self, cx: &mut Context<Book>) -> AnyElement {
        let active = self.is_formula_active();
        let expand_icon = if self.expanded { IconName::ChevronUp } else { IconName::ChevronDown };
        let expand_tip = Book::text(cx, if self.expanded { "table.formula.collapse" } else { "table.formula.expand" }, &[]);
        let name_picker = self.name_picker(cx);
        let cancel = div()
            .debug_selector(|| "table-formula-cancel".into())
            .capture_any_mouse_down(cx.listener(|book, event: &MouseDownEvent, window, cx| {
                if event.button == MouseButton::Left && book.bars.is_formula_active() {
                    window.prevent_default();
                    cx.stop_propagation();
                    book.cancel_formula(window, cx);
                }
            }))
            .child(
                IconButton::new("table-formula-cancel", IconName::X)
                    .size(ControlSize::Sm)
                    .tooltip(Book::text(cx, "table.formula.cancel", &[]))
                    .disabled(!active)
                    .on_click(cx.listener(|book, event: &ClickEvent, window, cx| {
                        if event.is_keyboard() {
                            book.cancel_formula(window, cx);
                        }
                    })),
            );
        let confirm = div()
            .debug_selector(|| "table-formula-confirm".into())
            .capture_any_mouse_down(cx.listener(|book, event: &MouseDownEvent, window, cx| {
                if event.button == MouseButton::Left && book.bars.is_formula_active() {
                    window.prevent_default();
                    cx.stop_propagation();
                    book.confirm_formula(window, cx);
                }
            }))
            .child(
                IconButton::new("table-formula-confirm", IconName::Check)
                    .size(ControlSize::Sm)
                    .tooltip(Book::text(cx, "table.formula.confirm", &[]))
                    .disabled(!active)
                    .on_click(cx.listener(|book, event: &ClickEvent, window, cx| {
                        if event.is_keyboard() {
                            book.confirm_formula(window, cx);
                        }
                    })),
            );
        let expand = div()
            .debug_selector(|| "table-formula-expand".into())
            .capture_any_mouse_down(cx.listener(|book, event: &MouseDownEvent, window, cx| {
                if event.button == MouseButton::Left {
                    window.prevent_default();
                    cx.stop_propagation();
                    book.toggle_formula_bar(window, cx);
                }
            }))
            .child(
                IconButton::new("table-formula-expand", expand_icon)
                    .size(ControlSize::Sm)
                    .tooltip(expand_tip)
                    .on_click(cx.listener(|book, event: &ClickEvent, window, cx| {
                        if event.is_keyboard() {
                            book.toggle_formula_bar(window, cx);
                        }
                    })),
            );
        div()
            .flex()
            .items_start()
            .gap_1()
            .px_2()
            .py_1()
            .border_b_1()
            .border_color(cx.theme().colors.border)
            .on_key_down(cx.listener(|book, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" {
                    book.cancel_formula(window, cx);
                }
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_0p5()
                    .child(div().id("table-name-box").w_32().child(Input::new(&self.name).size(ControlSize::Sm)))
                    .child(name_picker),
            )
            .child(div().flex().items_center().gap_0p5().child(cancel).child(confirm))
            .child(
                div()
                    .id("table-formula")
                    .flex_1()
                    .child(Input::new(self.active_formula()).size(ControlSize::Sm)),
            )
            .child(expand)
            .into_any_element()
    }

    fn name_picker(&self, cx: &mut Context<Book>) -> AnyElement {
        let this = cx.entity();
        let opener = this.clone();
        let names: Vec<_> = self
            .defined
            .iter()
            .filter(|item| !item.broken && !item.range.is_empty())
            .cloned()
            .collect();
        let tip = Book::text(cx, "table.name_box.list", &[]);
        let empty = Book::text(cx, "table.names.none", &[]);
        let (fg, muted, hover) = (cx.theme().colors.fg, cx.theme().colors.fg_muted, cx.theme().colors.hover);
        Popover::with_opener(
            "table-name-popover",
            move |toggle| {
                let loading = opener.clone();
                div()
                    .debug_selector(|| "table-name-picker".into())
                    .child(
                        IconButton::new("table-name-picker", IconName::ChevronDown)
                            .size(ControlSize::Sm)
                            .tooltip(tip)
                            .on_click(move |_, window, cx| {
                                loading.update(cx, |book, cx| book.load_defined_names(cx));
                                toggle(window, cx);
                            }),
                    )
            },
            move |close, _, cx| {
                if names.is_empty() {
                    return div().p_2().text_xs().text_color(muted).child(empty.clone()).into_any_element();
                }
                let rows = names.iter().enumerate().map(|(at, item)| {
                    let close = close.clone();
                    let picking = this.clone();
                    let range = item.range.clone();
                    div()
                        .id(("table-name-item", at))
                        .debug_selector({
                            let name = item.name.clone();
                            move || format!("table-name-item {name}")
                        })
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_4()
                        .px_2()
                        .py_1()
                        .rounded_sm()
                        .text_xs()
                        .cursor(CursorStyle::PointingHand)
                        .focus_ring(cx)
                        .tab_index(0)
                        .hover(move |s| s.bg(hover))
                        .on_click(move |_, window, cx| {
                            close(window, cx);
                            picking.update(cx, |book, cx| {
                                book.run_active("cell.goto", &[&range], cx);
                                book.leave_bars(window, cx);
                            });
                        })
                        .child(div().text_color(fg).child(item.name.clone()))
                        .child(div().text_color(muted).child(item.range.clone()))
                });
                div().id("table-name-list").flex().flex_col().min_w_48().max_h_64().overflow_y_scroll().p_1().children(rows).into_any_element()
            },
        )
        .into_any_element()
    }
}

impl Book {
    fn on_bar_focus(&mut self, bar: Bar, cx: &mut Context<Self>) {
        self.bars.editing = Some(bar);
        if bar == Bar::Formula {
            if let Some(picking) = self.bars.picking.take() {
                self.bars.origin = Some((picking.tab, picking.origin));
            } else if self.bars.origin.is_none()
                && let Some(tab) = self.active_tab()
            {
                let addr = tab.view.read(cx).cell().address.clone();
                if !addr.is_empty() {
                    self.bars.origin = Some((tab.id, addr));
                }
            }
        }
        cx.notify();
    }

    fn on_bar_blur(&mut self, bar: Bar, input: &Entity<TextInput>, cx: &mut Context<Self>) {
        if bar == Bar::Formula && input.entity_id() != self.bars.active_formula().entity_id() {
            return;
        }
        if bar == Bar::Formula && self.bars.editing == Some(Bar::Formula) {
            let text = input.read(cx).text().to_string();
            let cursor = input.read(cx).cursor();
            if pick::can_pick(&text, cursor)
                && let Some((tab, origin)) = self.bars.origin.clone()
            {
                let last = self
                    .tab(tab)
                    .map(|t| t.view.read(cx).cell().address.clone())
                    .unwrap_or_else(|| origin.clone());
                self.bars.editing = None;
                self.bars.picking = Some(Picking { tab, origin, span: cursor..cursor, last });
                cx.notify();
                return;
            }
        }
        self.bars.editing = None;
        if self.bars.picking.is_none() {
            self.bars.origin = None;
            self.bars.shown = None;
            self.refill(cx);
        }
        cx.notify();
    }

    /// Reads defined names for the Name Box dropdown.
    pub(crate) fn load_defined_names(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.core.active() else {
            return;
        };
        self.read_in(
            id,
            |worker, doc| sheet::names(&worker.values(doc, sheet::NAMES)?),
            |book, read, _, cx| {
                if let Ok(names) = read {
                    book.bars.defined = names;
                    cx.notify();
                }
            },
            cx,
        );
    }

    /// Toggles the formula bar between one line and multiline.
    pub(crate) fn toggle_formula_bar(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.bars.active_formula().read(cx).text().to_string();
        let was_editing = self.bars.editing == Some(Bar::Formula);
        self.bars.expanded = !self.bars.expanded;
        let target = self.bars.active_formula().clone();
        target.update(cx, |input, cx| input.set_text(text, cx));
        if was_editing {
            let focus = target.read(cx).focus().clone();
            window.focus(&focus, cx);
        }
        cx.notify();
    }

    /// Commits the current formula draft to its origin cell.
    pub(crate) fn confirm_formula(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.bars.active_formula().read(cx).text().to_string();
        self.submit(Bar::Formula, text, window, cx);
    }

    /// Discards the formula draft and returns to its origin cell.
    pub(crate) fn cancel_formula(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(picking) = self.bars.picking.take()
            && self.core.active() == Some(picking.tab)
        {
            self.run_in(Some(picking.tab), "cell.goto", &[&picking.origin], cx);
        }
        self.bars.origin = None;
        self.leave_bars(window, cx);
    }

    /// Shows the active cell, except in a bar being typed.
    pub fn sync_bars(&mut self, view: &Entity<LokView>, cx: &mut Context<Self>) {
        let Some(id) = self.core.active() else {
            return;
        };
        let cell = view.read(cx).cell();
        let active = self.bars.active_formula().clone();
        if let Some(picking) = &mut self.bars.picking
            && picking.tab == id
        {
            if !cell.address.is_empty() && cell.address != picking.last {
                picking.last = cell.address.clone();
                let text = active.read(cx).text().to_string();
                let (next, span) = pick::apply_pick(&text, picking.span.clone(), &cell.address);
                picking.span = span;
                let formula = self.bars.formula.clone();
                let multi = self.bars.multi.clone();
                formula.update(cx, |input, cx| input.set_text(next.clone(), cx));
                multi.update(cx, |input, cx| input.set_text(next, cx));
                cx.notify();
            }
            return;
        }
        let key = (id, cell.address.clone(), cell.formula.clone());
        if self.bars.shown.as_ref() == Some(&key) {
            return;
        }
        let editing = self.bars.editing;
        if editing != Some(Bar::Name) {
            self.bars.name.update(cx, |input, cx| input.set_text(key.1.clone(), cx));
        }
        if editing != Some(Bar::Formula) {
            self.bars.formula.update(cx, |input, cx| input.set_text(key.2.clone(), cx));
            self.bars.multi.update(cx, |input, cx| input.set_text(key.2.clone(), cx));
        }
        self.bars.shown = Some(key);
    }

    /// Shows the active tab's cell again.
    pub(crate) fn refill(&mut self, cx: &mut Context<Self>) {
        if let Some(view) = self.active_tab().map(|tab| tab.view.clone()) {
            self.sync_bars(&view, cx);
        }
    }

    /// Enter goes to the address or enters the content.
    fn submit(&mut self, bar: Bar, text: String, window: &mut Window, cx: &mut Context<Self>) {
        match bar {
            Bar::Name => self.run_active("cell.goto", &[&text], cx),
            Bar::Formula => {
                let origin = self.bars.picking.take().map(|p| (p.tab, p.origin)).or_else(|| self.bars.origin.take());
                if let Some((tab, addr)) = origin {
                    let current = self.tab(tab).map(|t| t.view.read(cx).cell().address.clone());
                    if current.as_deref() != Some(addr.as_str()) {
                        self.run_in(Some(tab), "cell.goto", &[&addr], cx);
                    }
                    self.run_in(Some(tab), "cell.enter", &[&text], cx);
                } else {
                    self.run_active("cell.enter", &[&text], cx);
                }
            }
        }
        self.leave_bars(window, cx);
    }

    /// Escape or Enter hands the keys back to the grid.
    fn leave_bars(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.bars.editing = None;
        self.bars.origin = None;
        self.bars.picking = None;
        self.bars.shown = None;
        self.refill(cx);
        if let Some(tab) = self.active_tab() {
            let focus = tab.view.read(cx).focus_handle().clone();
            window.focus(&focus, cx);
        }
        cx.notify();
    }
}

#[cfg(test)]
#[path = "bars/tests.rs"]
mod bar_tests;
