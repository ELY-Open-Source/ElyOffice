//! The format panel: numbers, alignment, borders, fill (TABLE-07).

use std::sync::{Arc, Mutex};
use std::time::Instant;

use ely_gpui_component::{
    buttons::Button,
    data_display::{PropertyGrid, PropertyGroup},
    forms::{Choice, ColorPalette, ColorSwatch, Input, InputEvent, Select, TextInput},
    layout::ScrollArea,
    overlays::Popover,
    primitives::{IconName, Severity},
    theme::ControlSize,
};
use ely_lok::{Doc, LokView, Reported, Worker, sheet, show::Paint};
use ely_office::prelude::*;
use gpui::{
    AnyElement, App, AppContext as _, Context, Entity, Hsla, InteractiveElement as _, IntoElement,
    Menu, MenuItem, ParentElement as _, Render, SharedString, Styled as _, Subscription,
    WeakEntity, Window, div, rgb,
};

use crate::book::{Book, Spot};

mod bar;
mod borders;
mod chosen;
mod colors;
mod decimals;
mod fonts;
mod symbol;
pub use bar::Bar;
use borders::Line;
use chosen::Chosen;
pub(crate) use colors::paint;
use colors::{FILL, Pick, TEXT};

pub fn menu(cx: &App) -> Menu {
    let label = |key: &str| Book::text(cx, key, &[]);
    Menu::new(label("menu.format")).items([
        MenuItem::action(
            label("table.format.panel"),
            ely_ui::commands::ToggleRightPanel,
        ),
        MenuItem::action(
            label("table.style_preset.menu"),
            crate::table_style::FormatTable,
        ),
        MenuItem::separator(),
        MenuItem::action(label("table.rules.conditional"), crate::rules::Conditional),
        MenuItem::action(
            label("table.rules.conditionals"),
            crate::rules::Conditionals,
        ),
        MenuItem::separator(),
        MenuItem::action(label("table.protect.lock"), crate::protect::LockCells),
        MenuItem::action(label("table.protect.unlock"), crate::protect::UnlockCells),
    ])
}

/// Number kinds the panel sets, their commands and values.
const KINDS: [(&str, &str, &str, &[&str]); 6] = [
    ("general", "number.general", "table.format.general", &[]),
    ("number", "number.decimal", "table.format.decimal", &[]),
    ("currency", "number.currency", "table.format.currency", &[]),
    ("percent", "number.percent", "table.format.percent", &[]),
    ("date", "number.date", "table.format.date", &[]),
    // Digits stay as typed: IDs, codes, leading zeros (#15).
    ("text", "number.code", "table.format.text", &["@"]),
];

/// Currencies the symbol row sets; a token leads each code.
pub(crate) const CURRENCIES: [(&str, &str); 7] = [
    ("$ USD", "[$$-409]#,##0.00"),
    ("¥ CNY", "[$¥-804]#,##0.00"),
    ("€ EUR", "[$€-1809]#,##0.00"),
    ("£ GBP", "[$£-809]#,##0.00"),
    ("¥ JPY", "[$¥-411]#,##0"),
    ("₩ KRW", "[$₩-412]#,##0"),
    ("₫ VND", "[$₫-42A]#,##0"),
];

/// The listed currency a format code is in.
pub(crate) fn currency(code: &str) -> Option<&'static str> {
    CURRENCIES
        .iter()
        .find(|(_, own)| {
            own.split_inclusive(']')
                .next()
                .is_some_and(|token| code.starts_with(token))
        })
        .map(|(name, _)| *name)
}

/// The workbook the panel formats.
struct Shown {
    view: Entity<LokView>,
    doc: Doc,
    _observe: Subscription,
}

pub struct Panel {
    book: WeakEntity<Book>,
    worker: Arc<Mutex<Worker>>,
    shown: Option<Shown>,
    code: Entity<TextInput>,
    /// The code field has the user's typing.
    editing: bool,
    /// The cell and revision of the last read.
    read: Option<(Spot, u64)>,
    /// A read is on its way.
    reading: bool,
    /// The cell's format code and kind.
    pub(crate) number: Option<(String, String)>,
    /// A number kind chosen, until the first read after it.
    chosen: Option<Chosen>,
    choices: u64,
    /// The selection's formats and places.
    pub(crate) decimals: Option<sheet::Decimals>,
    /// What that read saw; a step refuses any other.
    pub(crate) seen: Option<decimals::Shown>,
    /// The kernel's font families.
    pub(crate) fonts: Vec<SharedString>,
    /// The line the border buttons draw.
    line: Line,
    /// The cell and edges last drawn, for restyling.
    drawn: Option<(Spot, &'static str)>,
    _code: Subscription,
}

impl Panel {
    pub fn new(
        book: WeakEntity<Book>,
        worker: Arc<Mutex<Worker>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let name = Book::text(cx, "table.format.code", &[]);
        let code = cx.new(|cx| TextInput::new(window, cx).label(name));
        let subscription = cx.subscribe(&code, |panel, code, event, cx| match event {
            InputEvent::Focus => panel.editing = true,
            InputEvent::Blur => {
                panel.editing = false;
                panel.read = None;
                panel.reread(cx);
            }
            InputEvent::Submit => {
                let text = code.read(cx).text().trim().to_string();
                panel.apply_code(&text, cx);
            }
            InputEvent::Changed => {}
        });
        Panel {
            book,
            worker,
            shown: None,
            code,
            editing: false,
            read: None,
            reading: false,
            number: None,
            chosen: None,
            choices: 0,
            decimals: None,
            seen: None,
            fonts: Vec::new(),
            line: Line::default(),
            drawn: None,
            _code: subscription,
        }
    }

    /// Follows the active workbook.
    pub fn show(&mut self, tab: Option<(&Entity<LokView>, &Doc)>, cx: &mut Context<Self>) {
        let id = tab.map(|(view, _)| view.entity_id());
        if self.shown.as_ref().map(|shown| shown.view.entity_id()) == id {
            return;
        }
        if let Some(chosen) = self.chosen.take() {
            log::info!(
                "table: number kind {} chosen; the panel left the workbook before a read",
                chosen.kind
            );
        }
        self.shown = tab.map(|(view, doc)| Shown {
            view: view.clone(),
            doc: doc.clone(),
            _observe: cx.subscribe(view, |panel, _, _: &Reported, cx| {
                panel.reread(cx);
                cx.notify();
            }),
        });
        self.read = None;
        // Another workbook's edges are not restyled here.
        self.drawn = None;
        if let Some(shown) = self.shown.as_ref().filter(|_| self.fonts.is_empty()) {
            let doc = shown.doc.clone();
            self.read_fonts(&doc, cx);
        }
        self.reread(cx);
    }

    /// Rereads the number format after a move or edit.
    fn reread(&mut self, cx: &mut Context<Self>) {
        let Some(shown) = &self.shown else {
            return;
        };
        let view = shown.view.read(cx);
        let at: Spot = (
            view.cell().sheets,
            view.cell().address.clone(),
            view.edited(),
        );
        if self
            .drawn
            .as_ref()
            .is_some_and(|(spot, _)| spot.0 != at.0 || spot.1 != at.1)
        {
            self.drawn = None;
        }
        // A revision alone moves on a widened selection.
        let at = (at, view.changes().0);
        if self.reading || !view.settled() || self.read.as_ref() == Some(&at) {
            return;
        }
        let cell = (at.0.0, at.0.1.clone());
        (self.read, self.reading) = (Some(at), true);
        let reader = shown.view.entity_id();
        let judges = match self.chosen.as_mut() {
            Some(chosen) if !chosen.issued && chosen.view == reader => {
                chosen.issued = true;
                Some(chosen.serial)
            }
            _ => None,
        };
        ely_lok::read_off(
            &self.worker,
            &shown.doc,
            |worker, doc| {
                let json = worker.values(doc, sheet::NUMBER)?;
                Ok((
                    sheet::number_format(&json)?,
                    sheet::decimals(&json)?,
                    (worker.now(doc)?, sheet::marks(&json)?),
                ))
            },
            move |panel: &mut Self, read, cx| {
                panel.reading = false;
                if panel.shown.as_ref().map(|shown| shown.view.entity_id()) != Some(reader) {
                    return panel.reread(cx);
                }
                match read {
                    Ok((number, decimals, seen)) => {
                        if !panel.editing {
                            let code = number.0.clone();
                            panel.code.update(cx, |input, cx| input.set_text(code, cx));
                        }
                        if let Some(chosen) = chosen::own(&mut panel.chosen, judges) {
                            chosen.judge(&number.1, &cell);
                        }
                        panel.number = Some(number);
                        panel.decimals = Some(decimals);
                        panel.seen = Some(seen);
                    }
                    Err(error) => {
                        if let Some(chosen) = chosen::own(&mut panel.chosen, judges) {
                            log::warn!(
                                "table: number kind {} chosen; the read after it failed",
                                chosen.kind
                            );
                        }
                        panel.toast(&format!("{error}"), cx)
                    }
                }
                cx.notify();
                // The cell may have moved meanwhile.
                panel.reread(cx);
            },
            cx,
        );
    }

    /// Marks a chosen kind; the next issued read judges it.
    fn choose(&mut self, kind: &'static str, cx: &App) {
        let Some(shown) = &self.shown else {
            return;
        };
        let view = shown.view.read(cx);
        let cell = (view.cell().sheets, view.cell().address.clone());
        let view = shown.view.entity_id();
        self.choices += 1;
        if let Some(chosen) = self.chosen.take() {
            log::info!(
                "table: number kind {} chosen; another choice came before its read",
                chosen.kind
            );
        }
        self.chosen = Some(Chosen {
            kind,
            at: Instant::now(),
            view,
            cell,
            issued: false,
            serial: self.choices,
        });
        self.read = None;
    }

    /// Reads again, as a refused step's state was stale.
    pub(crate) fn refresh(&mut self, cx: &mut Context<Self>) {
        self.read = None;
        self.reread(cx);
    }

    fn toast(&self, error: &str, cx: &mut Context<Self>) {
        if let Some(book) = self.book.upgrade() {
            book.update(cx, |book, cx| book.engine_failed(error, cx));
        }
    }

    /// Sets a typed format code once the kernel takes it.
    pub(crate) fn apply_code(&mut self, code: &str, cx: &mut Context<Self>) {
        let Some(shown) = &self.shown else {
            return;
        };
        // The workbook that asked, not the one active later.
        let Some(tab) = self
            .book
            .upgrade()
            .and_then(|book| book.read(cx).core.active())
        else {
            return;
        };
        let code = code.to_string();
        let asked = code.clone();
        ely_lok::read_off(
            &self.worker,
            &shown.doc,
            move |worker, doc| {
                sheet::number_valid(&worker.values(doc, &sheet::number_check_query(&asked))?)
            },
            move |panel: &mut Self, check, cx| match check {
                Ok(true) => {
                    if let Some(book) = panel.book.upgrade() {
                        book.update(cx, |book, cx| {
                            book.run_in(Some(tab), "number.code", &[&code], cx)
                        });
                    }
                }
                Ok(false) => {
                    if let Some(book) = panel.book.upgrade() {
                        book.update(cx, |book, cx| {
                            let text = Book::text(cx, "table.format.invalid", &[("code", &code)]);
                            book.toast(text, Severity::Warning, cx);
                        });
                    }
                }
                Err(error) => panel.toast(&error.to_string(), cx),
            },
            cx,
        );
    }

    /// A kernel-lit toggle for `command`, mixed and why shared.
    pub(super) fn toggle(
        &self,
        prefix: &'static str,
        command: &'static str,
        icon: Option<IconName>,
        key: &str,
        cx: &Context<Self>,
    ) -> AnyElement {
        let label = match icon {
            Some(_) => SharedString::default(),
            None => Book::text(cx, key, &[]),
        };
        let button =
            ely_office::panel::toggle(self, command, (icon, &label), (key, "table.format.why"), cx);
        div()
            .debug_selector(move || format!("{prefix} {command}"))
            .child(button)
            .into_any_element()
    }

    fn number_group(&self, cx: &Context<Self>) -> PropertyGroup {
        let label = |key: &str| Book::text(cx, key, &[]);
        let kind = self
            .number
            .as_ref()
            .map_or("general", |(_, kind)| kind.as_str());
        let listed = KINDS.iter().any(|(value, ..)| *value == kind);
        let mut choices: Vec<Choice> = KINDS
            .iter()
            .map(|(value, _, key, _)| Choice::new(*value, label(key)))
            .collect();
        if !listed {
            choices.push(Choice::new(kind.to_string(), label("table.format.custom")));
        }
        let book = self.book.clone();
        let panel = cx.weak_entity();
        let kinds = Select::new("table-format-kind", choices)
            .label(label("table.format.kind"))
            .selected(kind.to_string())
            .size(ControlSize::Sm)
            .on_change(move |value, _, cx| {
                if let Some((kind, command, _, values)) =
                    KINDS.iter().find(|(kind, ..)| *kind == value.as_ref())
                {
                    run(&book, command, values, cx);
                    panel.update(cx, |panel, cx| panel.choose(kind, cx)).ok();
                }
            });
        let group =
            PropertyGroup::new(label("table.format.number")).row(label("table.format.kind"), kinds);
        let group = match kind {
            "currency" => group.row(label("table.format.symbol"), self.symbols(cx)),
            _ => group,
        };
        group
            .row(
                label("table.format.decimals"),
                self.decimals_row("table-panel", cx),
            )
            .row(
                label("table.format.code"),
                Input::new(&self.code).size(ControlSize::Sm),
            )
    }

    fn symbols(&self, cx: &Context<Self>) -> Select {
        let choices: Vec<Choice> = CURRENCIES
            .iter()
            .map(|(name, _)| Choice::new(*name, *name))
            .collect();
        let code = self.number.as_ref().map_or("", |(code, _)| code.as_str());
        let panel = cx.weak_entity();
        let select = Select::new("table-format-symbol", choices)
            .label(Book::text(cx, "table.format.symbol", &[]))
            .size(ControlSize::Sm)
            .on_change(move |value, _, cx| {
                if let Some((_, code)) = CURRENCIES.iter().find(|(name, _)| *name == value.as_ref())
                {
                    panel
                        .update(cx, |panel, cx| panel.apply_code(code, cx))
                        .ok();
                }
            });
        match currency(code) {
            Some(name) => select.selected(name),
            None => select,
        }
    }

    fn align_group(&self, cx: &Context<Self>) -> PropertyGroup {
        let label = |key: &str| Book::text(cx, key, &[]);
        let p = "table-panel";
        let across = row([
            self.toggle(
                p,
                "align.left",
                Some(IconName::AlignLeft),
                "table.format.left",
                cx,
            ),
            self.toggle(
                p,
                "align.center",
                Some(IconName::AlignCenter),
                "table.format.center",
                cx,
            ),
            self.toggle(
                p,
                "align.right",
                Some(IconName::AlignRight),
                "table.format.right",
                cx,
            ),
            self.toggle(
                p,
                "align.justify",
                Some(IconName::AlignJustify),
                "table.format.justify",
                cx,
            ),
        ]);
        let down = row([
            self.toggle(
                p,
                "align.top",
                Some(IconName::AlignStartHorizontal),
                "table.format.top",
                cx,
            ),
            self.toggle(
                p,
                "align.middle",
                Some(IconName::AlignCenterHorizontal),
                "table.format.middle",
                cx,
            ),
            self.toggle(
                p,
                "align.bottom",
                Some(IconName::AlignEndHorizontal),
                "table.format.bottom",
                cx,
            ),
        ]);
        let split = div()
            .debug_selector(move || format!("{p} cells.split"))
            .child(ely_office::panel::button(
                self,
                "cells.split",
                "table.cells.split",
                "table.format.why",
                cx,
            ))
            .into_any_element();
        PropertyGroup::new(label("table.format.alignment"))
            .row(label("table.format.across"), across)
            .row(label("table.format.down"), down)
            .row(
                label("table.format.text"),
                self.toggle(p, "cells.wrap", None, "table.format.wrap", cx),
            )
            .row(
                label("table.format.merging"),
                row([self.merge_button(p, cx), split]),
            )
    }

    /// Merges as the menu does: asks first over data.
    fn merge_button(&self, prefix: &'static str, cx: &Context<Self>) -> AnyElement {
        let state = <Self as ely_office::panel::Panel>::state(self, ".uno:MergeCells", cx);
        let why =
            (state.as_deref() == Some("disabled")).then(|| Book::text(cx, "table.format.why", &[]));
        let book = self.book.clone();
        let button = Button::new("cells.merge", Book::text(cx, "table.cells.merge", &[]))
            .size(ControlSize::Sm)
            .on_click(move |_, _, cx| {
                book.update(cx, |book, cx| book.merge(book.core.active(), cx))
                    .ok();
            });
        let off = if why.is_some() { " off" } else { "" };
        div()
            .debug_selector(move || format!("{prefix} cells.merge{off}"))
            .child(ely_office::panel::guarded(button, "cells.merge", why))
            .into_any_element()
    }

    fn cell_group(&self, window: &mut Window, cx: &mut Context<Self>) -> PropertyGroup {
        let [font, size] = self.font_rows(window, cx);
        let label = |key: &str| Book::text(cx, key, &[]);
        let mut group = PropertyGroup::new(label("table.format.cell"))
            .row(label("table.format.font"), font)
            .row(label("table.format.size"), size)
            .row(
                label("table.format.style"),
                self.style_row("table-panel", cx),
            );
        for (name, control) in self.border_rows(cx) {
            group = group.row(name, control);
        }
        group
            .row(
                label("table.format.fill"),
                self.colors("table-panel", &FILL, cx),
            )
            .row(
                label("table.format.text_color"),
                self.colors("table-panel", &TEXT, cx),
            )
    }

    /// A cell color as a swatch; it opens the palette.
    fn colors(&self, prefix: &'static str, pick: &'static Pick, cx: &Context<Self>) -> AnyElement {
        let paint = paint(ely_office::panel::Panel::state(self, pick.state, cx).as_deref());
        let current = match paint {
            Paint::Color(color) => Some(color),
            _ => None,
        };
        let none = Book::text(cx, pick.none, &[]);
        let (shown, tip) = match paint {
            Paint::Color(color) => (Hsla::from(rgb(color)), format!("#{color:06X}").into()),
            Paint::Mixed => (
                gpui::transparent_black(),
                Book::text(cx, "office.props.mixed", &[]),
            ),
            Paint::None => (gpui::transparent_black(), none.clone()),
        };
        let label = (paint == Paint::Mixed).then(|| ely_office::panel::muted(tip.clone(), cx));
        let book = self.book.clone();
        let popover = Popover::with_opener(
            SharedString::from(format!("{prefix}-{}-popover", pick.id)),
            move |toggle| {
                ColorSwatch::new(
                    SharedString::from(format!("{prefix}-{}-swatch", pick.id)),
                    shown,
                )
                .tooltip(tip)
                .on_click(move |window, cx| toggle(window, cx))
            },
            move |close, _, _| {
                let swatches = pick
                    .colors
                    .map(|color| (format!("#{color:06X}"), Hsla::from(rgb(color))));
                let picked = book.clone();
                let mut palette = ColorPalette::new(
                    SharedString::from(format!("{prefix}-{}", pick.id)),
                    swatches.clone(),
                )
                .columns(5)
                .on_change({
                    let close = close.clone();
                    move |color, window, cx| {
                        let at = swatches
                            .iter()
                            .position(|(_, swatch)| *swatch == color)
                            .expect("the palette hands back its own colors");
                        close(window, cx);
                        run(&picked, pick.command, &[&pick.colors[at].to_string()], cx);
                    }
                });
                if let Some(color) = current.filter(|color| pick.colors.contains(color)) {
                    palette = palette.selected(rgb(color));
                }
                let book = book.clone();
                let clear = Button::new(
                    SharedString::from(format!("{prefix}-{}-none", pick.id)),
                    none.clone(),
                )
                .size(ControlSize::Sm)
                .on_click(move |_, window, cx| {
                    close(window, cx);
                    run(&book, pick.command, &["-1"], cx);
                });
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_2()
                    .child(palette)
                    .child(clear)
            },
        );
        row([popover.into_any_element()].into_iter().chain(label))
    }
}

/// Runs a command on the active workbook.
fn run(book: &WeakEntity<Book>, id: &str, values: &[&str], cx: &mut App) {
    if let Some(book) = book.upgrade() {
        book.update(cx, |book, cx| book.run_active(id, values, cx));
    }
}

/// Controls side by side, wrapping when narrow.
fn row(items: impl IntoIterator<Item = AnyElement>) -> AnyElement {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_1()
        .children(items)
        .into_any_element()
}

impl Render for Panel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let grid = PropertyGrid::new("table-format")
            .group(self.number_group(cx))
            .group(self.align_group(cx))
            .group(self.cell_group(window, cx));
        div().size_full().child(
            ScrollArea::new("table-format-scroll")
                .vertical()
                .size_full()
                .child(grid),
        )
    }
}

#[cfg(test)]
#[path = "format/bar_tests.rs"]
mod bar_tests;
