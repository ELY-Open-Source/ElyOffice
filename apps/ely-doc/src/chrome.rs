//! Tabs, page, status line and side panel.

use ely_gpui_component::{
    feedback::Banner,
    forms::Choice,
    navigation::Tabs as TabStrip,
    primitives::{IconName, Severity},
    shell::{StatusBar, StatusBarItem},
};
use ely_lok::LokView;
use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, AnyView, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _,
    WeakEntity, Window, div,
};

use ely_office::prelude::*;

use crate::docs::{Docs, Side};

impl Docs {
    /// The save state, page indicator, word count, and zoom controls.
    pub(crate) fn status(&self, cx: &mut Context<Self>) -> StatusBar {
        if self.core.showing_home() {
            return StatusBar::new();
        }
        let status = StatusBar::new().left(self.state_item("doc-state", cx));
        let status = status.when_some(self.page_item(cx), |status, item| status.left(item));
        let status = status.when_some(self.links_item(cx), |status, item| status.left(item));
        let locked = self
            .review
            .read(cx)
            .original_view()
            .map(|_| Self::text(cx, "doc.review.view.read_only", &[]));
        let status = status.when_some(locked, |status, said| {
            status.left(StatusBarItem::new("doc-read-only").label(said))
        });
        // The original's words are not the document's.
        let count = self
            .active_tab()
            .filter(|_| !self.behind_original(cx))
            .and_then(|tab| tab.extra.counts)
            .map(|counts| {
                // The kernel counts selected words only; none reads as none.
                let selected = (counts.selected_words > 0).then_some(counts.selected_words);
                let label = ely_ui::i18n::word_count(cx, counts.words, counts.characters, selected);
                StatusBarItem::new("doc-count")
                    .label(label)
                    .tooltip(Self::text(cx, "doc.count.open", &[]))
                    .on_click(|_, window, cx| {
                        window.dispatch_action(Box::new(crate::status::WordCount), cx)
                    })
            });
        let status = status.when_some(count, |status, item| status.right(item));
        let status = status.when_some(self.fit_items(cx), |status, [width, page]| {
            status.right(width).right(page)
        });
        status.when_some(self.zoom_control(cx), |status, zoom| status.right(zoom))
    }

    fn fonts_banner(&self, cx: &mut Context<Self>) -> Option<Banner> {
        let fonts = self.stand_ins(cx)?;
        let warning = Self::text(cx, "doc.fonts.missing", &[("fonts", &fonts)]);
        let this = cx.entity();
        Some(
            Banner::new("doc-fonts", Severity::Warning, warning)
                .action(Self::text(cx, "doc.fonts.pick", &[]), move |_, cx| {
                    this.update(cx, |docs, cx| docs.ask_fonts(cx))
                }),
        )
    }

    pub(crate) fn body(&self, cx: &mut Context<Self>) -> AnyElement {
        if let Some(page) = self.stopped_page(cx) {
            return page;
        }
        if self.core.showing_home() {
            return self.start_body("doc-empty", IconName::FileText, self.start_actions(cx), cx);
        }
        if let Some(tab) = self.active_tab() {
            self.minibar
                .update(cx, |mini, cx| mini.follow(Some(&tab.view), cx));
            let view = crate::review::watch(&self.review, div())
                .relative()
                .size_full()
                .child(
                    self.review
                        .read(cx)
                        .original_view()
                        .unwrap_or_else(|| tab.view.clone()),
                )
                .child(self.minibar.clone())
                .children(self.review.update(cx, |review, cx| review.card(cx)))
                .children(self.find_box(cx))
                .children(self.context_menu(cx))
                .into_any_element();
            return div()
                .size_full()
                .flex()
                .flex_col()
                .child(self.bar.clone())
                .children(self.fonts_banner(cx))
                .child(div().flex_1().min_h_0().child(view))
                .into_any_element();
        }
        self.start_body("doc-empty", IconName::FileText, self.start_actions(cx), cx)
    }

    /// The navigator column, while shown.
    pub(crate) fn left_view(&mut self, cx: &mut Context<Self>) -> Option<AnyView> {
        let shown = self
            .active_tab()
            .map(|tab| (tab.view.clone(), tab.doc.clone()));
        // Hidden, it follows nothing: no reads on every move.
        let open = ely_ui::settings::panels::shown(true, cx);
        // The original covers the tab: nothing to jump in.
        let front = self.displayed_view(cx).is_some();
        let tab = shown
            .as_ref()
            .filter(|_| open && front)
            .map(|(view, doc)| (view, doc));
        self.navigator
            .update(cx, |navigator, cx| navigator.show(tab, cx));
        shown?;
        Some(self.navigator.clone().into())
    }

    /// The review panel follows the active tab.
    pub(crate) fn show_review(&mut self, cx: &mut Context<Self>) {
        let shown = self
            .active_tab()
            .map(|tab| (tab.view.clone(), tab.doc.clone(), tab.work.clone()));
        let tab = (shown.as_ref()).map(|(view, doc, work)| (view, doc, work.as_path()));
        self.review.update(cx, |review, cx| review.show(tab, cx));
    }

    /// The right column for the active tab.
    pub(crate) fn side_view(&mut self, cx: &mut Context<Self>) -> Option<AnyView> {
        let shown = self
            .active_tab()
            .map(|tab| (tab.view.clone(), tab.doc.clone()));
        let tab = shown.as_ref().map(|(view, doc)| (view, doc));
        let locked = self.behind_original(cx);
        self.props.update(cx, |props, cx| {
            props.show(tab, cx);
            props.lock(locked, cx);
        });
        self.show_review(cx);
        self.cover_views(cx);
        shown.as_ref()?;
        Some(self.column.clone().into())
    }

    /// The document under its original takes no edits.
    fn cover_views(&self, cx: &mut Context<Self>) {
        let covered = self.core.active().filter(|_| self.behind_original(cx));
        for tab in &self.core.tabs {
            tab.view
                .update(cx, |view, _| view.cover(covered == Some(tab.id)));
        }
    }

    /// Reads the counts, again when the kernel's count moves.
    pub(crate) fn count(&mut self, id: u64, view: &Entity<LokView>, cx: &mut Context<Self>) {
        let state = view
            .read(cx)
            .state(".uno:StateWordCount")
            .map(str::to_string);
        let Some(tab) = self.tab(id) else {
            return;
        };
        // With a selection the status holds the selection's count alone.
        let selected = tab
            .extra
            .counts
            .is_some_and(|counts| counts.selected_characters > 0);
        let edits = selected.then(|| view.read(cx).changes());
        let state = (state, edits);
        // The kernel reports its count only once the status moves.
        let asked = tab.extra.counted.as_ref() == Some(&state);
        if tab.extra.counting || asked {
            return;
        }
        let doc = tab.doc.clone();
        // Asked now: a failure waits for the next change.
        let extra = &mut self.tab_mut(id).expect("the tab is open").extra;
        (extra.counting, extra.counted) = (true, Some(state));
        self.read_for_tab(
            id,
            &doc,
            |worker, doc| {
                let json = worker.values(doc, ".uno:WordCount")?;
                ely_lok::review::counts(&json)
            },
            move |docs: &mut Self, read, cx| docs.counted(id, read, cx),
            cx,
        );
    }

    /// Tab `id`'s count landed; asks again if its status moved.
    fn counted(
        &mut self,
        id: u64,
        read: std::io::Result<ely_lok::review::Counts>,
        cx: &mut Context<Self>,
    ) {
        let Some(tab) = self.tab_mut(id) else {
            return;
        };
        tab.extra.counting = false;
        match read {
            Ok(counts) => tab.extra.counts = Some(counts),
            Err(error) => self.engine_failed(&error.to_string(), cx),
        }
        cx.notify();
        let view = self.tab(id).map(|tab| tab.view.clone());
        if let Some(view) = view {
            self.count(id, &view, cx);
        }
    }
}

/// The right column: panel tabs, then the chosen panel.
pub struct Column {
    pub docs: WeakEntity<Docs>,
}

impl Render for Column {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(docs) = self.docs.upgrade() else {
            return div().into_any_element();
        };
        let read = docs.read(cx);
        let (side, panel): (Side, AnyView) = match read.side {
            Side::Props => (Side::Props, read.props.clone().into()),
            Side::Review => (Side::Review, read.review.clone().into()),
            Side::Merge => (Side::Merge, read.merge.clone().into()),
        };
        let text = |key: &str| Docs::text(cx, key, &[]);
        let tabs = [
            Choice::new("props", text("menu.format")),
            Choice::new("review", text("menu.review")),
            Choice::new("merge", text("doc.merge.title")),
        ];
        let chosen = match side {
            Side::Props => "props",
            Side::Review => "review",
            Side::Merge => "merge",
        };
        let this = self.docs.clone();
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(
                TabStrip::new("doc-side", tabs, chosen).on_change(move |value, _, cx| {
                    let side = match value.as_ref() {
                        "review" => Side::Review,
                        "merge" => Side::Merge,
                        _ => Side::Props,
                    };
                    if let Some(docs) = this.upgrade() {
                        docs.update(cx, |docs, cx| docs.show_side(side, cx));
                    }
                }),
            )
            .child(div().flex_1().min_h_0().child(panel))
            .into_any_element()
    }
}
