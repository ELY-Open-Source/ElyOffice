//! The name box, defined-names picker and formula bar (TABLE-03).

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
    AnyElement, AppContext as _, Context, CursorStyle, Entity, FocusHandle,
    InteractiveElement as _, IntoElement, KeyDownEvent, MouseDownEvent, ParentElement as _, Role,
    StatefulInteractiveElement as _, Styled as _, Window, div,
};

use crate::book::Book;

mod draft;

gpui::actions!(
    table,
    [ToggleFormulaBar, NextOffer, PreviousOffer, TakeOffer]
);

/// The formula field's key context.
const FORMULA: &str = "TableFormula";

/// Enter confirms, Alt+Enter breaks; offers take walk keys.
pub fn bind_keys(cx: &mut gpui::App) {
    let field = format!("{FORMULA} > ElyInput");
    let offers = format!("{FORMULA} && offering > ElyInput");
    cx.bind_keys([
        gpui::KeyBinding::new("enter", ely_gpui_component::forms::Submit, Some(&field)),
        gpui::KeyBinding::new(
            "alt-enter",
            ely_gpui_component::forms::Newline,
            Some(&field),
        ),
        gpui::KeyBinding::new("down", NextOffer, Some(&offers)),
        gpui::KeyBinding::new("up", PreviousOffer, Some(&offers)),
        gpui::KeyBinding::new("enter", TakeOffer, Some(&offers)),
        gpui::KeyBinding::new("tab", TakeOffer, Some(&offers)),
    ]);
}

/// Rows of the collapsed and the expanded formula bar.
const ROWS: (usize, usize) = (1, 1);
const EXPANDED: (usize, usize) = (3, 6);

pub struct Bars {
    pub name: Entity<TextInput>,
    pub formula: Entity<TextInput>,
    /// Tab, address and content the bars last took.
    shown: Option<(u64, String, String)>,
    /// A bar the user is typing in keeps its text.
    editing: Option<Bar>,
    /// The workbook and sheet a formula draft is for.
    draft: Option<(u64, usize)>,
    /// A workbook's defined names for the name picker.
    defined: Option<(u64, Vec<sheet::Name>)>,
    /// Holds the formula bar, its buttons included.
    focus: FocusHandle,
    /// The formula bar shows several lines.
    expanded: bool,
    /// The tab, text and caret last drafted.
    drafted: Option<(u64, String, usize)>,
    /// The offered function chosen.
    picked: usize,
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
        // Multi-line always: a cell's line breaks survive one row.
        let formula = cx.new(|cx| {
            TextInput::new(window, cx)
                .multi_line(ROWS.0, ROWS.0)
                .label(formula_label)
        });
        for (input, bar) in [(&name, Bar::Name), (&formula, Bar::Formula)] {
            cx.subscribe_in(
                input,
                window,
                move |book, input, event, window, cx| match event {
                    InputEvent::Focus => book.on_bar_focus(bar, cx),
                    // The formula bar ends when focus leaves its row.
                    InputEvent::Blur if bar == Bar::Name => book.on_bar_out(Bar::Name, cx),
                    InputEvent::Blur => {}
                    InputEvent::Submit => {
                        let text = input.read(cx).text().to_string();
                        book.submit(bar, text, window, cx);
                    }
                    InputEvent::Changed => {}
                },
            )
            .detach();
        }
        // Typing and caret moves feed the kernel's hints.
        cx.observe(&formula, |book, _, cx| book.draft_formula(cx))
            .detach();
        let focus = cx.focus_handle();
        cx.on_focus_out(&focus, window, |book, _, _, cx| {
            book.on_bar_out(Bar::Formula, cx)
        })
        .detach();
        Bars {
            name,
            formula,
            shown: None,
            editing: None,
            draft: None,
            defined: None,
            focus,
            expanded: false,
            drafted: None,
            picked: 0,
        }
    }

    fn is_formula_active(&self) -> bool {
        self.editing == Some(Bar::Formula)
    }

    pub fn render(
        &self,
        tab: Option<u64>,
        hints: Option<(AnyElement, bool)>,
        cx: &mut Context<Book>,
    ) -> AnyElement {
        let (hints, offering) =
            hints.map_or((None, false), |(hints, offering)| (Some(hints), offering));
        let active = self.is_formula_active();
        let name_picker = self.name_picker(tab, cx);
        // Pressing keeps the input's focus; the click acts.
        let keep_focus =
            |_: &MouseDownEvent, window: &mut Window, _: &mut gpui::App| window.prevent_default();
        let cancel = div()
            .debug_selector(|| "table-formula-cancel".into())
            .capture_any_mouse_down(keep_focus)
            .child(
                IconButton::new("table-formula-cancel", IconName::X)
                    .size(ControlSize::Sm)
                    .tooltip(Book::text(cx, "table.formula.cancel", &[]))
                    .disabled(!active)
                    .on_click(cx.listener(|book, _, window, cx| book.cancel_formula(window, cx))),
            );
        let confirm = div()
            .debug_selector(|| "table-formula-confirm".into())
            .capture_any_mouse_down(keep_focus)
            .child(
                IconButton::new("table-formula-confirm", IconName::Check)
                    .size(ControlSize::Sm)
                    .tooltip(Book::text(cx, "table.formula.confirm", &[]))
                    .disabled(!active)
                    .on_click(cx.listener(|book, _, window, cx| book.confirm_formula(window, cx))),
            );
        let (icon, tip) = match self.expanded {
            true => (IconName::ChevronUp, "table.formula.collapse"),
            false => (IconName::ChevronDown, "table.formula.expand"),
        };
        let expand = div()
            .debug_selector(|| "table-formula-expand".into())
            .capture_any_mouse_down(keep_focus)
            .child(
                IconButton::new("table-formula-expand", icon)
                    .size(ControlSize::Sm)
                    .tooltip(Book::text(cx, tip, &[]))
                    .on_click(cx.listener(|book, _, window, cx| {
                        book.on_toggle_formula_bar(&ToggleFormulaBar, window, cx)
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
                    .child(
                        div()
                            .id("table-name-box")
                            .w_32()
                            .child(Input::new(&self.name).size(ControlSize::Sm)),
                    )
                    .child(name_picker),
            )
            .child(
                div()
                    .track_focus(&self.focus)
                    .flex_1()
                    .flex()
                    .items_start()
                    .gap_1()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_0p5()
                            .child(cancel)
                            .child(confirm),
                    )
                    .child(
                        div()
                            .id("table-formula")
                            .debug_selector(|| "table-formula".into())
                            .key_context(if offering {
                                "TableFormula offering"
                            } else {
                                FORMULA
                            })
                            .relative()
                            .flex_1()
                            .on_action(
                                cx.listener(|book, _: &NextOffer, _, cx| book.step_offer(true, cx)),
                            )
                            .on_action(cx.listener(|book, _: &PreviousOffer, _, cx| {
                                book.step_offer(false, cx)
                            }))
                            .on_action(cx.listener(|book, _: &TakeOffer, window, cx| {
                                book.take_offer(window, cx)
                            }))
                            .child(Input::new(&self.formula).size(ControlSize::Sm))
                            .children(hints),
                    )
                    .child(expand),
            )
            .into_any_element()
    }

    fn name_picker(&self, tab: Option<u64>, cx: &mut Context<Book>) -> AnyElement {
        let this = cx.entity();
        let opener = this.clone();
        // Another workbook's names wait for this one's read.
        let names: Vec<_> = match (&self.defined, tab) {
            (Some((read, names)), Some(tab)) if *read == tab => names
                .iter()
                .filter(|item| !item.broken && !item.range.is_empty())
                .cloned()
                .collect(),
            _ => Vec::new(),
        };
        let tip = Book::text(cx, "table.name_box.list", &[]);
        let empty = Book::text(cx, "table.names.none", &[]);
        let (fg, muted, hover) = (
            cx.theme().colors.fg,
            cx.theme().colors.fg_muted,
            cx.theme().colors.hover,
        );
        Popover::with_opener(
            "table-name-popover",
            move |toggle| {
                let loading = opener.clone();
                div().debug_selector(|| "table-name-picker".into()).child(
                    IconButton::new("table-name-picker", IconName::ChevronDown)
                        .size(ControlSize::Sm)
                        .tooltip(tip)
                        .on_click(move |_, window, cx| {
                            // A list shown before this read could be stale.
                            loading.update(cx, |book, cx| {
                                book.bars.defined = None;
                                book.load_defined_names(cx);
                            });
                            toggle(window, cx);
                        }),
                )
            },
            move |close, _, cx| {
                if names.is_empty() {
                    return div()
                        .p_2()
                        .text_xs()
                        .text_color(muted)
                        .child(empty.clone())
                        .into_any_element();
                }
                let rows = names.iter().enumerate().map(|(at, item)| {
                    let close = close.clone();
                    let jumping = this.clone();
                    let range = item.range.clone();
                    div()
                        .id(("table-name-item", at))
                        .role(Role::Button)
                        .aria_label(format!("{} {}", item.name, item.range))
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
                            jumping.update(cx, |book, cx| {
                                // The list is this workbook's; another took over.
                                match book.core.active() == tab {
                                    true => book.run_in(tab, "cell.goto", &[&range], cx),
                                    false => log::info!(
                                        "table: the names list belongs to another workbook"
                                    ),
                                }
                                book.leave_bars(window, cx);
                            });
                        })
                        .child(div().text_color(fg).child(item.name.clone()))
                        .child(div().text_color(muted).child(item.range.clone()))
                });
                div()
                    .id("table-name-list")
                    .flex()
                    .flex_col()
                    .min_w_48()
                    .max_h_64()
                    .overflow_y_scroll()
                    .p_1()
                    .children(rows)
                    .into_any_element()
            },
        )
        .into_any_element()
    }
}

impl Book {
    /// One line or several; the draft stays.
    pub fn on_toggle_formula_bar(
        &mut self,
        _: &ToggleFormulaBar,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.bars.expanded = !self.bars.expanded;
        let (min, max) = if self.bars.expanded { EXPANDED } else { ROWS };
        log::info!(
            "table: formula bar {}",
            if self.bars.expanded {
                "expanded"
            } else {
                "one line"
            }
        );
        self.bars
            .formula
            .update(cx, |formula, cx| formula.set_rows(min, max, cx));
        // A draft keeps its keys after the button.
        if self.bars.is_formula_active() {
            let focus = self.bars.formula.read(cx).focus().clone();
            window.focus(&focus, cx);
        }
        cx.notify();
    }

    fn on_bar_focus(&mut self, bar: Bar, cx: &mut Context<Self>) {
        self.bars.editing = Some(bar);
        if bar == Bar::Formula {
            self.bars.draft = self.shown_sheet();
            // Text set before focus came still drafts.
            self.draft_formula(cx);
        }
        cx.notify();
    }

    /// Focus left a bar: drop its draft.
    fn on_bar_out(&mut self, bar: Bar, cx: &mut Context<Self>) {
        if self.bars.editing != Some(bar) {
            return;
        }
        self.end_draft(cx);
        (self.bars.editing, self.bars.draft, self.bars.shown) = (None, None, None);
        self.refill(cx);
        cx.notify();
    }

    /// The active workbook and its shown sheet.
    fn shown_sheet(&self) -> Option<(u64, usize)> {
        let id = self.core.active()?;
        Some((id, self.sheet_in(id)?.0))
    }

    /// Reads defined names for the Name Box dropdown.
    pub(crate) fn load_defined_names(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.core.active() else {
            return;
        };
        self.read_in(
            id,
            |worker, doc| sheet::names(&worker.values(doc, sheet::NAMES)?),
            move |book, read, _, cx| {
                match read {
                    // Calc would jump to a shown sheet's same cells.
                    Ok(names) => {
                        let hidden: Vec<String> = book.tab(id).map_or_else(Vec::new, |tab| {
                            tab.extra
                                .sheets
                                .list
                                .iter()
                                .filter(|sheet| !sheet.visible)
                                .map(|sheet| sheet.name.clone())
                                .collect()
                        });
                        let shown = names
                            .into_iter()
                            .filter(|name| !hidden.iter().any(|sheet| on_sheet(&name.range, sheet)))
                            .collect();
                        book.bars.defined = Some((id, shown));
                    }
                    Err(error) => book.engine_failed(&error.to_string(), cx),
                }
                cx.notify();
            },
            cx,
        );
    }

    /// Enters the formula draft in the cell.
    pub(crate) fn confirm_formula(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.bars.formula.read(cx).text().to_string();
        self.submit(Bar::Formula, text, window, cx);
    }

    /// Ends a formula draft before the shown sheet changes.
    pub(crate) fn leave_formula(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.bars.editing == Some(Bar::Formula) {
            log::info!("table: a sheet change ends the formula draft");
            self.leave_bars(window, cx);
        }
    }

    /// Discards the formula draft.
    pub(crate) fn cancel_formula(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.leave_bars(window, cx);
    }

    /// Shows the active cell, except in a bar being typed.
    pub fn sync_bars(&mut self, view: &Entity<LokView>, cx: &mut Context<Self>) {
        let Some(id) = self.core.active() else {
            return;
        };
        // A sheet switch ends the old sheet's draft.
        if self.bars.draft.is_some() && self.bars.draft != self.shown_sheet() {
            log::info!("table: another sheet ends the formula draft");
            self.end_draft(cx);
            (self.bars.editing, self.bars.draft, self.bars.shown) = (None, None, None);
        }
        let cell = view.read(cx).cell();
        let key = (id, cell.address.clone(), cell.formula.clone());
        if self.bars.shown.as_ref() == Some(&key) {
            return;
        }
        let editing = self.bars.editing;
        if editing != Some(Bar::Name) {
            self.bars
                .name
                .update(cx, |input, cx| input.set_text(key.1.clone(), cx));
        }
        if editing != Some(Bar::Formula) {
            // A shown cell reads from its start.
            self.bars.formula.update(cx, |input, cx| {
                input.set_text(key.2.clone(), cx);
                input.select(0..0, cx);
            });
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
        // The kernel's draft edit ends before the entry.
        self.end_draft(cx);
        match bar {
            Bar::Name => self.run_active("cell.goto", &[&text], cx),
            // The shown sheet may have changed before its report.
            Bar::Formula if self.bars.draft.is_none() || self.bars.draft != self.shown_sheet() => {
                log::warn!("table: the formula draft's sheet is not shown; nothing entered")
            }
            Bar::Formula => self.run_active("cell.enter", &[&text], cx),
        }
        self.leave_bars(window, cx);
    }

    /// Escape or Enter hands the keys back to the grid.
    fn leave_bars(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.end_draft(cx);
        (self.bars.editing, self.bars.draft, self.bars.shown) = (None, None, None);
        self.refill(cx);
        if let Some(tab) = self.active_tab() {
            let focus = tab.view.read(cx).focus_handle().clone();
            window.focus(&focus, cx);
        }
        cx.notify();
    }
}

/// Whether absolute `range` is on sheet `name`.
fn on_sheet(range: &str, name: &str) -> bool {
    let Some((sheet, _)) = range.rsplit_once('!') else {
        return false;
    };
    let sheet = sheet.trim_start_matches('$');
    let sheet = sheet
        .strip_prefix('\'')
        .and_then(|quoted| quoted.strip_suffix('\''))
        .map_or_else(|| sheet.to_string(), |quoted| quoted.replace("''", "'"));
    sheet == name
}

#[cfg(test)]
#[path = "bars/tests.rs"]
mod bar_tests;
