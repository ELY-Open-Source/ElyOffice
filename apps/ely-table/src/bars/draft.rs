//! The formula bar's draft: the kernel's function hints under it.

use ely_gpui_component::{
    editor::{CompletionMenu, SignatureHelp},
    primitives::raise,
};
use ely_office::prelude::*;
use gpui::{
    AnyElement, Context, InteractiveElement as _, IntoElement, ParentElement as _, Styled as _,
    Window, div,
};

use super::Bar;
use crate::book::Book;

impl Book {
    /// Sends a changed text and caret for hints.
    pub(super) fn draft_formula(&mut self, cx: &mut Context<Self>) {
        let (Some(tab), Some(Bar::Formula)) = (self.core.active(), self.bars.editing) else {
            return;
        };
        let input = self.bars.formula.read(cx);
        let (text, caret) = (input.text().to_string(), input.cursor());
        if self
            .bars
            .drafted
            .as_ref()
            .is_some_and(|(at, drafted, sent)| *at == tab && *drafted == text && *sent == caret)
        {
            return;
        }
        let Some(view) = self.tab(tab).map(|open| open.view.clone()) else {
            return;
        };
        // The kernel counts UTF-16 units.
        let units = text[..caret].encode_utf16().count() as i64;
        let sent = view.update(cx, |view, cx| view.draft(&text, units, cx));
        if let Err(error) = sent {
            return self.engine_failed(&error.to_string(), cx);
        }
        self.bars.drafted = Some((tab, text, caret));
        self.bars.picked = 0;
    }

    /// Ends the kernel's draft edit; the cell keeps its content.
    pub(crate) fn end_draft(&mut self, cx: &mut Context<Self>) {
        let Some((tab, _, _)) = self.bars.drafted.take() else {
            return;
        };
        let Some(view) = self.tab(tab).map(|open| open.view.clone()) else {
            return;
        };
        let sent = view.update(cx, |view, cx| view.end_draft(cx));
        if let Err(error) = sent {
            self.engine_failed(&error.to_string(), cx);
        }
    }

    /// Hints under the bar, and whether functions are offered.
    pub(crate) fn formula_hints(&self, cx: &mut Context<Self>) -> Option<(AnyElement, bool)> {
        let view = self.active_tab()?.view.read(cx);
        let offered = view.draft_functions();
        let offering = !offered.is_empty();
        let hint = if offered.is_empty() {
            SignatureHelp::new("table-formula-usage", [view.draft_usage()?]).into_any_element()
        } else {
            let this = cx.entity();
            CompletionMenu::new("table-formula-functions", offered.clone())
                .selected(self.bars.picked.min(offered.len() - 1))
                .on_pick(move |item, window, cx| {
                    let name = item.label.to_string();
                    this.update(cx, |book, cx| book.pick_offer(&name, window, cx));
                })
                .into_any_element()
        };
        let place = div()
            .debug_selector(|| "table-formula-hints".into())
            .absolute()
            .top_full()
            .left_0()
            .block_mouse_except_scroll()
            .child(hint);
        Some((
            raise("table-formula-hints", place).into_any_element(),
            offering,
        ))
    }

    /// The functions on offer to the current draft.
    fn draft_offers(&self, cx: &Context<Self>) -> Vec<String> {
        self.active_tab().map_or_else(Vec::new, |tab| {
            tab.view
                .read(cx)
                .draft_functions()
                .iter()
                .map(|item| item.label.to_string())
                .collect()
        })
    }

    /// A clicked function, if the current draft still offers it.
    pub(super) fn pick_offer(&mut self, name: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self
            .active_tab()
            .is_some_and(|tab| tab.view.read(cx).draft_offers(name))
        {
            self.take_function(name, window, cx);
        }
    }

    /// Down and Up walk the offered functions.
    pub(super) fn step_offer(&mut self, forward: bool, cx: &mut Context<Self>) {
        let count = self.draft_offers(cx).len();
        if count == 0 {
            // No list for this draft: the key moves the caret.
            return cx.propagate();
        }
        self.bars.picked = match forward {
            true => (self.bars.picked + 1) % count,
            false => (self.bars.picked + count - 1) % count,
        };
        cx.notify();
    }

    /// Enter and Tab take the chosen function.
    pub(super) fn take_offer(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let offers = self.draft_offers(cx);
        match offers.get(self.bars.picked.min(offers.len().saturating_sub(1))) {
            Some(name) => self.take_function(&name.clone(), window, cx),
            // No list for this draft: Enter confirms, Tab goes on.
            None => cx.propagate(),
        }
    }

    /// Puts `name(` in place of the word before the caret.
    fn take_function(&mut self, name: &str, window: &mut Window, cx: &mut Context<Self>) {
        log::info!("table: the formula bar takes an offered function");
        self.bars.formula.update(cx, |input, cx| {
            let (text, caret) = (input.text().to_string(), input.cursor());
            let (taken, at) = with_function(&text, caret, name);
            input.set_text(taken, cx);
            input.select(at..at, cx);
        });
        let focus = self.bars.formula.read(cx).focus().clone();
        window.focus(&focus, cx);
        self.draft_formula(cx);
        cx.notify();
    }
}

/// The word before `caret` as `name(`, and the new caret.
fn with_function(text: &str, caret: usize, name: &str) -> (String, usize) {
    let start = text[..caret]
        .char_indices()
        .rev()
        .take_while(|(_, c)| c.is_alphanumeric() || matches!(c, '_' | '.'))
        .last()
        .map_or(caret, |(at, _)| at);
    let rest = &text[caret..];
    let call = if rest.starts_with('(') {
        name.to_string()
    } else {
        format!("{name}(")
    };
    let taken = format!("{}{call}{rest}", &text[..start]);
    // The caret goes inside the call.
    (taken, start + name.len() + 1)
}

#[cfg(test)]
mod tests {
    use super::with_function;

    #[test]
    fn a_taken_function_replaces_the_word_before_the_caret() {
        assert_eq!(with_function("=su", 3, "SUM"), ("=SUM(".to_string(), 5));
        assert_eq!(
            with_function("=1+cou+2", 6, "COUNT"),
            ("=1+COUNT(+2".to_string(), 9)
        );
        assert_eq!(with_function("=A1*", 4, "PI"), ("=A1*PI(".to_string(), 7));
        assert_eq!(
            with_function("=数值+su", 10, "SUM"),
            ("=数值+SUM(".to_string(), 12)
        );
        assert_eq!(
            with_function("=SU(A1)", 3, "SUM"),
            ("=SUM(A1)".to_string(), 5),
            "the arguments stay"
        );
    }
}
