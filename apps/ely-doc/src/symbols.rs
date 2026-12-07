//! Insert Symbol: common characters typed at the cursor.

use ely_gpui_component::{buttons::Button, overlays::Dialog as Card, theme::ControlSize};
use gpui::{App, Context, Entity, ParentElement as _, SharedString, Styled as _, Window, div};

use crate::actions::{Dialog, Over};
use crate::docs::Docs;

gpui::actions!(doc, [InsertSymbol]);

/// Punctuation, currency, math, arrows, Greek, fractions, marks.
const SYMBOLS: &str = "©®™§¶†‡•…‰′″°±×÷≠≈≤≥∞√∑∏∫∂∆∇∈∉∩∪⊂⊃⊆⊇∧∨¬∀∃∴←↑→↓↔⇐⇒⇔€£¥¢₹₩₽₿«»‹›“”‘’„‚–—¡¿½⅓⅔¼¾⅛µαβγδεζηθικλμνξοπρστυφχψωΑΒΓΔΘΛΞΠΣΦΨΩ✓✗★☆♠♣♥♦♪☺";

impl Docs {
    pub fn on_symbol(&mut self, _: &InsertSymbol, _: &mut Window, cx: &mut Context<Self>) {
        let Some(over) = self.front(cx) else {
            return self.no_document(cx);
        };
        self.dialog = Some(Dialog::Symbols { over });
        cx.notify();
    }

    /// Types `symbol` into the tab asked over.
    pub(crate) fn type_symbol(&mut self, symbol: char, over: &Over, cx: &mut Context<Self>) {
        if !self.asked_in_front(over, cx) {
            return;
        }
        over.view
            .update(cx, |view, _| view.insert(&symbol.to_string()));
    }
}

/// The Insert Symbol dialog.
pub fn symbol_dialog(
    this: Entity<Docs>,
    over: &Over,
    dismiss: impl Fn(&mut Window, &mut App) + 'static,
    cx: &App,
) -> Card {
    let grid = SYMBOLS.chars().enumerate().fold(
        div().flex().flex_wrap().gap_1().max_w_96(),
        |grid, (index, symbol)| {
            let (this, over) = (this.clone(), over.clone());
            grid.child(
                Button::new(
                    SharedString::from(format!("doc-symbol-{index}")),
                    symbol.to_string(),
                )
                .size(ControlSize::Sm)
                .on_click(move |_, _, cx| {
                    this.update(cx, |docs, cx| docs.type_symbol(symbol, &over, cx))
                }),
            )
        },
    );
    let cancel = Docs::text(cx, "office.cancel", &[]);
    let id = SharedString::from(format!("doc-symbols-{}", over.opened));
    Card::new(id, Docs::text(cx, "doc.symbol.title", &[]), dismiss)
        .child(grid)
        .action(move |close| {
            Button::new("doc-symbols-cancel", cancel)
                .on_click(move |_, window, cx| close(window, cx))
        })
}
