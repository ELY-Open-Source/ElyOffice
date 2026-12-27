//! Doc status bar: page indicator, go to page, fit zoom.

use std::sync::atomic::{AtomicU64, Ordering};

use ely_gpui_component::{
    buttons::Button,
    data_display::DescriptionList,
    forms::TextInput,
    overlays::{Dialog as Card, PromptDialog},
    primitives::{IconName, Severity},
    shell::StatusBarItem,
};
use ely_lok::{LokView, review::Counts};
use ely_office::prelude::*;
use gpui::{App, AppContext as _, Context, Entity, ParentElement as _, Window, actions};

use crate::actions::{Dialog, Over};
use crate::docs::Docs;

actions!(doc, [GoToPage, FitWidth, FitPage, WordCount]);

impl Docs {
    /// The editable view in front; the review original offers none.
    pub(crate) fn displayed_view(&self, cx: &App) -> Option<Entity<LokView>> {
        // The original keeps no Back history nor its own zoom.
        if self.review.read(cx).original_view().is_some() {
            return None;
        }
        // A stopped engine's page covers the document.
        if self.core.shared.get().stopped.is_some() {
            return None;
        }
        Some(self.active_tab()?.view.clone())
    }

    /// Current page and total pages for the displayed view.
    pub(crate) fn page_position(&self, cx: &App) -> Option<(usize, usize)> {
        let view = self.displayed_view(cx)?;
        let view = view.read(cx);
        let total = view.pages().len();
        let current = view.active_page()? + 1;
        Some((current, total))
    }

    /// Clickable `Page X of Y` item opening Go to Page.
    pub(crate) fn page_item(&self, cx: &mut Context<Self>) -> Option<StatusBarItem> {
        let (current, total) = self.page_position(cx)?;
        let label = Self::text(
            cx,
            "doc.status.page",
            &[
                ("current", &current.to_string()),
                ("total", &total.to_string()),
            ],
        );
        let tip = Self::text(cx, "doc.goto.open", &[]);
        Some(
            StatusBarItem::new("doc-page")
                .icon(IconName::FileText)
                .label(label)
                .tooltip(tip)
                .on_click(|_, window, cx| window.dispatch_action(Box::new(GoToPage), cx)),
        )
    }

    /// Quick Fit Width and Fit Page status bar buttons.
    pub(crate) fn fit_items(&self, cx: &mut Context<Self>) -> Option<[StatusBarItem; 2]> {
        self.displayed_view(cx)?;
        let this = cx.entity().downgrade();
        let width_this = this.clone();
        let fit_width = StatusBarItem::new("doc-fit-width")
            .label(Self::text(cx, "doc.zoom.fit_width", &[]))
            .tooltip(Self::text(cx, "doc.zoom.fit_width", &[]))
            .on_click(move |_, _, cx| {
                let _ = width_this.update(cx, |docs, cx| docs.fit_width(cx));
            });
        let fit_page = StatusBarItem::new("doc-fit-page")
            .label(Self::text(cx, "doc.zoom.fit_page", &[]))
            .tooltip(Self::text(cx, "doc.zoom.fit_page", &[]))
            .on_click(move |_, _, cx| {
                let _ = this.update(cx, |docs, cx| docs.fit_page(cx));
            });
        Some([fit_width, fit_page])
    }

    /// Opens the Word Count statistics dialog.
    pub fn on_word_count(&mut self, _: &WordCount, _: &mut Window, cx: &mut Context<Self>) {
        if self.asking(cx) {
            return log::info!("doc: no word count under a dialog");
        }
        let (Some(tab), Some(view)) = (self.core.active(), self.displayed_view(cx)) else {
            return self.no_document(cx);
        };
        self.dialog = Some(Dialog::WordCount { tab, view });
        cx.notify();
    }

    /// Opens the Go to Page prompt.
    pub fn on_go_to_page(&mut self, _: &GoToPage, window: &mut Window, cx: &mut Context<Self>) {
        if self.asking(cx) {
            return log::info!("doc: no page prompt under a dialog");
        }
        let shown = (
            self.page_position(cx),
            self.core.active(),
            self.displayed_view(cx),
        );
        let (Some((current, _)), Some(tab), Some(view)) = shown else {
            return log::info!("doc: go to page has no page here");
        };
        let field = cx.new(|cx| TextInput::new(window, cx));
        field.update(cx, |field, cx| field.set_text(current.to_string(), cx));
        self.dialog = Some(Dialog::GoToPage { field, tab, view });
        cx.notify();
    }

    /// The tab in front and its shown view.
    pub(crate) fn front(&self, cx: &App) -> Option<crate::actions::Over> {
        static OPENED: AtomicU64 = AtomicU64::new(0);
        let (tab, view, turns) = (
            self.core.active()?,
            self.displayed_view(cx)?,
            self.core.turns(),
        );
        Some(crate::actions::Over {
            tab,
            view,
            opened: OPENED.fetch_add(1, Ordering::Relaxed),
            turns,
        })
    }

    /// The open dialog, if it is the opening `opened`.
    pub(crate) fn dialog_opened(&mut self, opened: u64) -> Option<&mut Dialog> {
        self.dialog
            .as_mut()
            .filter(|open| open.opened() == Some(opened))
    }

    /// Whether tab `tab` still shows `view` in front.
    fn in_front(&self, tab: u64, view: &Entity<LokView>, cx: &App) -> bool {
        self.core.active() == Some(tab) && self.displayed_view(cx).as_ref() == Some(view)
    }

    /// Closes `over`'s dialog; false, and says so, off the front.
    pub(crate) fn asked_in_front(&mut self, over: &Over, cx: &mut Context<Self>) -> bool {
        // Open, or just closed by its own button: not revoked.
        let own = if self.dialog_opened(over.opened).is_some() {
            self.dialog = None;
            cx.notify();
            true
        } else {
            self.dismissed.take() == Some(over.opened)
        };
        if own && self.core.turns() == over.turns && self.in_front(over.tab, &over.view, cx) {
            return true;
        }
        log::warn!(
            "doc: dialog {} of tab {} was withdrawn; it runs nothing",
            over.opened,
            over.tab
        );
        let text = Self::text(cx, "office.error.changed", &[]);
        self.toast(text, Severity::Warning, cx);
        false
    }

    /// A dialog leaves with its tab.
    pub(crate) fn drop_stale_dialog(&mut self, cx: &mut Context<Self>) {
        let Some((tab, view)) = self.dialog.as_ref().and_then(Dialog::over) else {
            return;
        };
        let turned = self
            .dialog
            .as_ref()
            .and_then(Dialog::asked)
            .is_some_and(|over| over.turns != self.core.turns());
        if !turned && self.in_front(tab, view, cx) {
            return;
        }
        log::info!("doc: a dialog for tab {tab} dropped, its tab left the front");
        self.dialog = None;
        cx.notify();
    }

    /// Shows 1-based `page` of tab `tab`; Back returns.
    pub(crate) fn go_to_page(&mut self, tab: u64, page: usize, cx: &mut Context<Self>) {
        self.dialog = None;
        cx.notify();
        // Asked of one tab, never done to another.
        let front = self
            .displayed_view(cx)
            .filter(|_| self.core.active() == Some(tab));
        let Some(view) = front.filter(|view| (1..=view.read(cx).pages().len()).contains(&page))
        else {
            log::warn!("doc: page {page} of tab {tab} no longer shows");
            let text = Self::text(cx, "office.error.changed", &[]);
            return self.toast(text, Severity::Warning, cx);
        };
        // The view, not the cursor: a page jump only scrolls.
        self.mark_view(cx);
        // The page top: a blank page has no cursor spot.
        view.update(cx, |view, cx| view.show_page(page - 1, cx));
        log::info!("doc: tab {tab} shows page {page}");
    }

    pub fn on_fit_width(&mut self, _: &FitWidth, _: &mut Window, cx: &mut Context<Self>) {
        self.fit_width(cx);
    }

    pub fn on_fit_page(&mut self, _: &FitPage, _: &mut Window, cx: &mut Context<Self>) {
        self.fit_page(cx);
    }

    fn fit_width(&mut self, cx: &mut Context<Self>) {
        let Some(view) = self.displayed_view(cx) else {
            return;
        };
        view.update(cx, |view, cx| view.fit_width(cx));
        cx.notify();
    }

    fn fit_page(&mut self, cx: &mut Context<Self>) {
        let Some(view) = self.displayed_view(cx) else {
            return;
        };
        view.update(cx, |view, cx| view.fit_one_page(cx));
        cx.notify();
    }
}

/// Prompt dialog asking for a 1-based page number.
pub fn goto_dialog(
    this: Entity<Docs>,
    field: &Entity<TextInput>,
    (tab, total): (u64, usize),
    dismiss: impl Fn(&mut Window, &mut App) + 'static,
    cx: &App,
) -> PromptDialog {
    let invalid = Docs::text(cx, "doc.goto.invalid", &[("total", &total.to_string())]);
    PromptDialog::new(
        "doc-goto",
        Docs::text(cx, "doc.goto.title", &[]),
        field,
        dismiss,
    )
    .label(Docs::text(cx, "doc.goto.label", &[]))
    .submit(Docs::text(cx, "doc.goto.go", &[]))
    .check(move |value| {
        parse_page(value, total)
            .map(|_| ())
            .map_err(|_| invalid.clone())
    })
    .on_submit(move |value, _, cx| {
        if let Ok(page) = parse_page(value, total) {
            this.update(cx, |docs, cx| docs.go_to_page(tab, page, cx));
        }
    })
}

/// The dialog's rows; counts not read yet show no number.
fn count_rows(pages: usize, counts: Option<Counts>) -> Vec<(&'static str, String)> {
    let said = |of: fn(&Counts) -> u64| {
        counts
            .as_ref()
            .map_or_else(|| "…".to_string(), |counts| of(counts).to_string())
    };
    let mut rows = vec![
        ("doc.count.pages", pages.to_string()),
        ("doc.count.words", said(|counts| counts.words)),
        ("doc.count.characters", said(|counts| counts.characters)),
    ];
    if counts.is_some_and(|counts| counts.selected_words > 0 || counts.selected_characters > 0) {
        rows.extend([
            (
                "doc.count.selected_words",
                said(|counts| counts.selected_words),
            ),
            (
                "doc.count.selected_characters",
                said(|counts| counts.selected_characters),
            ),
        ]);
    }
    rows
}

/// Dialog listing document and selection counts.
pub fn word_count_dialog(
    pages: usize,
    counts: Option<Counts>,
    dismiss: impl Fn(&mut Window, &mut App) + 'static,
    cx: &App,
) -> Card {
    let rows = count_rows(pages, counts)
        .into_iter()
        .fold(DescriptionList::new(), |list, (key, value)| {
            list.item(Docs::text(cx, key, &[]), value)
        });
    let done = Docs::text(cx, "office.close", &[]);
    Card::new(
        "doc-word-count",
        Docs::text(cx, "doc.count.title", &[]),
        dismiss,
    )
    .child(rows)
    .action(move |close| {
        Button::new("doc-word-count-close", done).on_click(move |_, window, cx| close(window, cx))
    })
}

/// Parses a 1-based page number within `1..=total`.
pub(crate) fn parse_page(raw: &str, total: usize) -> Result<usize, ()> {
    let page = raw.trim().parse::<usize>().map_err(|_| ())?;
    if page >= 1 && page <= total {
        Ok(page)
    } else {
        Err(())
    }
}

#[cfg(test)]
mod tests {
    use super::parse_page;
    use crate::actions::Dialog;
    use crate::props::bar_tests::{frames, typed};
    use crate::tests::settle;
    use ely_gpui_component::secondary;
    use ely_office::prelude::*;
    use gpui::TestAppContext;

    #[test]
    fn parse_page_accepts_only_in_range_positive_numbers() {
        assert_eq!(parse_page("1", 5), Ok(1));
        assert_eq!(parse_page(" 5 ", 5), Ok(5));
        assert_eq!(parse_page("0", 5), Err(()));
        assert_eq!(parse_page("6", 5), Err(()));
        assert_eq!(parse_page("-2", 5), Err(()));
        assert_eq!(parse_page("abc", 5), Err(()));
        assert_eq!(parse_page("", 5), Err(()));
        assert_eq!(parse_page("1", 0), Err(()));
    }

    #[test]
    fn the_word_count_chord_draws_live_counts() {
        let dir = tempfile::tempdir().expect("a temp dir");
        let mut cx = TestAppContext::single();
        let Some((docs, mut shown)) = typed(&mut cx, dir.path(), "One two three") else {
            eprintln!("SKIP: no LOK build");
            return;
        };
        let counts = |app: &gpui::App| docs.read(app).active_tab()?.extra.counts;
        settle(&cx, |app| {
            counts(app).is_some_and(|counts| counts.words == 3)
        });
        let open = |app: &gpui::App| docs.read(app).dialog.as_ref().map(std::mem::discriminant);
        shown.simulate_keystrokes(secondary!("shift-g"));
        frames(&mut shown);
        let shows = cx.update(|app| open(app));
        let asked =
            |app: &gpui::App| matches!(docs.read(app).dialog, Some(Dialog::WordCount { .. }));
        assert!(cx.update(|app| asked(app)), "the chord opens it");
        shown.simulate_keystrokes(secondary!("g"));
        frames(&mut shown);
        assert_eq!(cx.update(|app| open(app)), shows, "no prompt replaces it");
        shown.simulate_keystrokes("escape");
        frames(&mut shown);
        assert_eq!(cx.update(|app| open(app)), None, "Escape closes it");
        shown.simulate_keystrokes(secondary!("g"));
        frames(&mut shown);
        let prompt = cx.update(|app| open(app));
        assert!(prompt.is_some(), "Go to Page asks");
        shown.simulate_keystrokes(secondary!("shift-g"));
        frames(&mut shown);
        assert_eq!(
            cx.update(|app| open(app)),
            prompt,
            "nor does it replace one"
        );
    }

    #[test]
    fn words_added_past_a_selection_are_counted() {
        added_past(&["ctrl-a"], (3, 13));
    }

    /// A lone space is a selection without words.
    #[test]
    fn words_added_past_a_selected_space_are_counted() {
        added_past(&["home", "right", "right", "right", "shift-right"], (0, 1));
    }

    #[track_caller]
    fn added_past(keys: &[&str], selected: (u64, u64)) {
        let dir = tempfile::tempdir().expect("a temp dir");
        let mut cx = TestAppContext::single();
        let Some((docs, mut shown)) = typed(&mut cx, dir.path(), "One two three") else {
            eprintln!("SKIP: no LOK build");
            return;
        };
        let counts = |app: &gpui::App| docs.read(app).active_tab()?.extra.counts;
        let holds = |counts: ely_lok::review::Counts| {
            (counts.selected_words, counts.selected_characters) == selected
        };
        for keys in keys {
            match *keys {
                "ctrl-a" => cx.update(|app| {
                    docs.update(app, |docs, cx| docs.run_active("edit.select_all", &[], cx))
                }),
                keys => shown.simulate_keystrokes(keys),
            }
        }
        settle(&cx, |app| counts(app).is_some_and(holds));
        crate::tests::settled(&cx, &docs);
        // As `ely-doc text append` writes: the selection stays.
        cx.update(|app| {
            docs.update(app, |docs, cx| {
                let id = docs.core.active().expect("open");
                docs.write_in(
                    id,
                    |worker, doc| worker.run(doc, "text.append", &["four five", ""]),
                    ely_office::wrote,
                    |_, done, _, _| done.expect("appends"),
                    cx,
                )
            })
        });
        settle(&cx, |app| {
            counts(app).is_some_and(|counts| counts.words == 5 && holds(counts))
        });
    }

    #[test]
    fn counts_not_read_yet_are_no_zero() {
        let shown = |counts| {
            let rows = super::count_rows(2, counts);
            rows.into_iter().map(|(_, value)| value).collect::<Vec<_>>()
        };
        assert_eq!(shown(None), ["2", "…", "…"]);
        let mut counts = ely_lok::review::Counts {
            words: 3,
            characters: 13,
            selected_words: 0,
            selected_characters: 0,
        };
        assert_eq!(shown(Some(counts)), ["2", "3", "13"]);
        counts.selected_characters = 1;
        assert_eq!(shown(Some(counts)), ["2", "3", "13", "0", "1"]);
    }
}

#[cfg(test)]
pub(crate) mod asked;
