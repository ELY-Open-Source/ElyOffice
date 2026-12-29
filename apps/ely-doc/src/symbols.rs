//! Insert Symbol: categorized, searchable characters typed at the cursor.

mod catalog;
pub(crate) use catalog::Group;

use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    forms::{Input, TextInput},
    layout::ScrollArea,
    overlays::Dialog as Card,
    primitives::Tooltip,
    theme::{ActiveTheme as _, ControlSize},
};
use gpui::{
    App, AppContext as _, Context, Entity, Focusable as _, InteractiveElement as _,
    ParentElement as _, SharedString, StatefulInteractiveElement as _, Styled as _, Window, div,
    rems,
};

use crate::actions::{Dialog, Over};
use crate::docs::Docs;

gpui::actions!(doc, [InsertSymbol]);

/// Maximum recently used symbols kept in memory.
const RECENT_LIMIT: usize = 12;

impl Docs {
    pub fn on_symbol(&mut self, _: &InsertSymbol, window: &mut Window, cx: &mut Context<Self>) {
        let Some(over) = self.front(cx) else {
            return self.no_document(cx);
        };
        let hint = Docs::text(cx, "doc.symbol.search", &[]);
        let query = cx.new(|cx| TextInput::new(window, cx).placeholder(hint));
        cx.observe(&query, |_, _, cx| cx.notify()).detach();
        self.dialog = Some(Dialog::Symbols {
            query,
            group: Group::All,
            over,
        });
        cx.notify();
    }

    /// Types `symbol` and records it as recent.
    pub(crate) fn type_symbol(&mut self, symbol: char, over: &Over, cx: &mut Context<Self>) {
        if !self.asked_in_front(over, cx) {
            return;
        }
        record_recent(&mut self.recent_symbols, symbol);
        over.view
            .update(cx, |view, _| view.insert(&symbol.to_string()));
    }
}

fn record_recent(recent: &mut Vec<char>, symbol: char) {
    recent.retain(|&seen| seen != symbol);
    recent.insert(0, symbol);
    recent.truncate(RECENT_LIMIT);
}

fn symbol_button(
    this: Entity<Docs>,
    over: &Over,
    id: SharedString,
    symbol: char,
    cx: &App,
) -> gpui::Stateful<gpui::Div> {
    let over = over.clone();
    let button = SharedString::from(format!("{id}-button"));
    let place = id.clone();
    div()
        .id(id)
        .debug_selector(move || format!("{place} {symbol}"))
        .tooltip(Tooltip::text(catalog::tip(symbol, cx)))
        .child(
            Button::new(button, symbol.to_string())
                .size(ControlSize::Sm)
                .on_click(move |_, _, cx| {
                    this.update(cx, |docs, cx| docs.type_symbol(symbol, &over, cx))
                }),
        )
}

/// The Insert Symbol dialog.
pub fn symbol_dialog(
    this: Entity<Docs>,
    (query, group, recent, over): (&Entity<TextInput>, Group, &[char], &Over),
    dismiss: impl Fn(&mut Window, &mut App) + 'static,
    cx: &App,
) -> Card {
    let opened = over.opened;
    let text = query.read(cx).text().to_string();
    let shown = catalog::filtered(group, &text, cx);
    let muted = cx.theme().colors.fg_muted;
    let tabs = Group::ALL
        .into_iter()
        .fold(div().flex().flex_wrap().gap_1(), |row, pick| {
            let this = this.clone();
            let active = pick == group;
            row.child(
                div().debug_selector(move || pick.label_key().into()).child(
                    Button::new(pick.label_key(), Docs::text(cx, pick.label_key(), &[]))
                        .size(ControlSize::Sm)
                        .variant(if active {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Ghost
                        })
                        .on_click(move |_, _, cx| {
                            this.update(cx, |docs, cx| {
                                if let Some(Dialog::Symbols { group, .. }) =
                                    docs.dialog_opened(opened)
                                {
                                    *group = pick;
                                }
                                cx.notify();
                            })
                        }),
                ),
            )
        });
    let mut body = div()
        .flex()
        .flex_col()
        .gap_2()
        .w(rems(26.))
        .child(Input::new(query))
        .child(tabs);
    if !recent.is_empty() && text.trim().is_empty() {
        let strip = recent.iter().enumerate().fold(
            div().flex().flex_wrap().gap_1(),
            |row, (index, &symbol)| {
                let id = SharedString::from(format!("doc-symbol-recent-{index}"));
                row.child(symbol_button(this.clone(), over, id, symbol, cx))
            },
        );
        body = body.child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(div().text_xs().text_color(muted).child(Docs::text(
                    cx,
                    "doc.symbol.recent",
                    &[],
                )))
                .child(strip),
        );
    }
    let grid = if shown.is_empty() {
        div()
            .py_4()
            .text_sm()
            .text_color(muted)
            .child(Docs::text(cx, "doc.symbol.empty", &[]))
    } else {
        shown.into_iter().enumerate().fold(
            div().flex().flex_wrap().gap_1(),
            |grid, (index, symbol)| {
                let id = SharedString::from(format!("doc-symbol-{index}"));
                grid.child(symbol_button(this.clone(), over, id, symbol, cx))
            },
        )
    };
    body = body.child(
        ScrollArea::new("doc-symbols-scroll")
            .vertical()
            .max_h(rems(14.))
            .child(grid),
    );
    let cancel = Docs::text(cx, "office.cancel", &[]);
    let id = SharedString::from(format!("doc-symbols-{}", over.opened));
    Card::new(id, Docs::text(cx, "doc.symbol.title", &[]), dismiss)
        .focus_first(query.read(cx).focus_handle(cx))
        .child(body)
        .action(move |close| {
            Button::new("doc-symbols-cancel", cancel)
                .on_click(move |_, window, cx| close(window, cx))
        })
}

#[cfg(test)]
mod tests;
