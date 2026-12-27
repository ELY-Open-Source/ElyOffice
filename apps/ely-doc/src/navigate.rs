//! Outline, pages and bookmarks beside the page (DOC-16).

use std::sync::{Arc, Mutex};

use ely_gpui_component::{
    buttons::{Button, ButtonVariant, SegmentedControl},
    layout::ScrollArea,
    lists::{List, ListItem, Outline},
    primitives::{IconName, Severity},
    theme::ControlSize,
};
use ely_lok::{
    Doc, LokError, LokView, Rect, Reported, Worker,
    review::{Bookmark, Heading},
};
use gpui::{
    App, Context, Div, Entity, EventEmitter, InteractiveElement as _, IntoElement, Menu, MenuItem,
    ParentElement as _, Render, SharedString, Styled as _, Subscription, WeakEntity, Window,
    actions, div,
};

use crate::docs::Docs;
use ely_office::prelude::*;

actions!(
    doc,
    [
        GoBack,
        MoveParagraphUp,
        MoveParagraphDown,
        JumpNextTable,
        JumpPrevTable,
        JumpNextFootnote,
        JumpPrevFootnote,
        JumpFootnoteAnchor,
        JumpNextBookmark,
        JumpPrevBookmark
    ]
);

/// Submenu of structural jumps: tables, footnotes, and bookmarks.
pub(crate) fn jump_menu(cx: &App) -> MenuItem {
    let label = |key: &str| Docs::text(cx, key, &[]);
    MenuItem::submenu(Menu::new(label("doc.nav.jump")).items([
        MenuItem::action(label("doc.nav.next_table"), JumpNextTable),
        MenuItem::action(label("doc.nav.prev_table"), JumpPrevTable),
        MenuItem::separator(),
        MenuItem::action(label("doc.nav.next_footnote"), JumpNextFootnote),
        MenuItem::action(label("doc.nav.prev_footnote"), JumpPrevFootnote),
        MenuItem::action(label("doc.nav.footnote_anchor"), JumpFootnoteAnchor),
        MenuItem::separator(),
        MenuItem::action(label("doc.nav.next_bookmark"), JumpNextBookmark),
        MenuItem::action(label("doc.nav.prev_bookmark"), JumpPrevBookmark),
    ]))
}

/// Binds Back, paragraph reorder, and jump actions on root.
pub(crate) fn bind(root: Div, cx: &mut Context<Docs>) -> Div {
    root.on_action(cx.listener(Docs::on_back))
        .on_action(cx.listener(|docs, _: &MoveParagraphUp, _, cx| {
            docs.run_active("paragraph.move_up", &[], cx)
        }))
        .on_action(cx.listener(|docs, _: &MoveParagraphDown, _, cx| {
            docs.run_active("paragraph.move_down", &[], cx)
        }))
        .on_action(
            cx.listener(|docs, _: &JumpNextTable, _, cx| docs.jump_command("table.next", cx)),
        )
        .on_action(
            cx.listener(|docs, _: &JumpPrevTable, _, cx| docs.jump_command("table.previous", cx)),
        )
        .on_action(
            cx.listener(|docs, _: &JumpNextFootnote, _, cx| docs.jump_command("note.next", cx)),
        )
        .on_action(
            cx.listener(|docs, _: &JumpPrevFootnote, _, cx| docs.jump_command("note.previous", cx)),
        )
        .on_action(
            cx.listener(|docs, _: &JumpFootnoteAnchor, _, cx| docs.jump_command("note.anchor", cx)),
        )
        .on_action(
            cx.listener(|docs, _: &JumpNextBookmark, _, cx| docs.jump_command("bookmark.next", cx)),
        )
        .on_action(cx.listener(|docs, _: &JumpPrevBookmark, _, cx| {
            docs.jump_command("bookmark.previous", cx)
        }))
}

/// Where Back returns: a cursor spot, or a view.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Place {
    Cursor(Rect),
    View(ely_lok::ViewPlace),
}

#[derive(Clone, Copy, PartialEq)]
enum Pane {
    Outline,
    Pages,
    Marks,
}

struct Shown {
    view: Entity<LokView>,
    doc: Doc,
    /// Edits, cursor and inputs taken at the last read.
    read: Option<(u64, Option<Rect>, u64)>,
    /// A read is on its way.
    reading: bool,
    _observe: Subscription,
}

pub struct Navigator {
    docs: WeakEntity<Docs>,
    worker: Arc<Mutex<Worker>>,
    shown: Option<Shown>,
    outline: Vec<Heading>,
    marks: Vec<Bookmark>,
    pane: Pane,
}

impl EventEmitter<LokError> for Navigator {}

impl Navigator {
    pub fn new(docs: WeakEntity<Docs>, worker: Arc<Mutex<Worker>>) -> Self {
        Navigator {
            docs,
            worker,
            shown: None,
            outline: Vec::new(),
            marks: Vec::new(),
            pane: Pane::Outline,
        }
    }

    /// Follows the active tab; reads the lists after edits.
    pub fn show(&mut self, tab: Option<(&Entity<LokView>, &Doc)>, cx: &mut Context<Self>) {
        let id = tab.map(|(view, _)| view.entity_id());
        if self.shown.as_ref().map(|shown| shown.view.entity_id()) == id {
            return;
        }
        self.shown = None;
        self.outline.clear();
        self.marks.clear();
        cx.notify();
        let Some((view, doc)) = tab else {
            return;
        };
        let observe = cx.subscribe(view, |navigator, _, _: &Reported, cx| navigator.refresh(cx));
        self.shown = Some(Shown {
            view: view.clone(),
            doc: doc.clone(),
            read: None,
            reading: false,
            _observe: observe,
        });
        self.refresh(cx);
    }

    /// Rereads the lists after edits or moves.
    fn refresh(&mut self, cx: &mut Context<Self>) {
        let Some(shown) = self.shown.as_mut() else {
            return;
        };
        let view = shown.view.read(cx);
        // The kernel may be past the cursor seen here.
        let seen = Some((view.edited(), view.cursor(), view.applied()));
        if shown.reading || shown.read == seen {
            return;
        }
        log::debug!("doc: navigator reads at input {}", view.applied());
        (shown.read, shown.reading) = (seen, true);
        let reader = shown.view.entity_id();
        ely_lok::read_off(
            &self.worker,
            &shown.doc,
            |worker, doc| {
                let json = worker.values(doc, ".uno:Outline")?;
                let outline = ely_lok::review::outline(&json)?;
                let json = worker.values(doc, ".uno:Bookmarks")?;
                Ok((outline, ely_lok::review::bookmarks(&json)?))
            },
            move |navigator: &mut Self, read, cx| {
                let Some(shown) = navigator.shown.as_mut() else {
                    return;
                };
                if shown.view.entity_id() != reader {
                    return;
                }
                shown.reading = false;
                navigator.take_lists(read, cx);
                navigator.refresh(cx);
            },
            cx,
        );
    }

    fn take_lists(
        &mut self,
        read: std::io::Result<(Vec<Heading>, Vec<Bookmark>)>,
        cx: &mut Context<Self>,
    ) {
        match read {
            Ok((outline, marks)) => {
                let (placed, hidden): (Vec<_>, Vec<_>) =
                    marks.into_iter().partition(|mark| mark.rect.is_some());
                log::info!(
                    "doc: {} headings, {} bookmarks, {} not laid out",
                    outline.len(),
                    placed.len(),
                    hidden.len()
                );
                self.outline = outline;
                self.marks = placed;
            }
            Err(error) => cx.emit(LokError(format!(
                "the navigator lists are unreadable: {error}"
            ))),
        }
        cx.notify();
    }

    fn jump(docs: &WeakEntity<Docs>, to: Rect, cx: &mut App) {
        docs.update(cx, |docs, cx| docs.jump(to, cx))
            .expect("the documents live");
    }

    /// Shows page `at` from its top; Back returns.
    fn show_page(docs: &WeakEntity<Docs>, at: usize, cx: &mut App) {
        let shown = docs.update(cx, |docs, cx| {
            let Some(view) = docs.displayed_view(cx) else {
                return log::info!("doc: a page picked with no view shown");
            };
            if at >= view.read(cx).pages().len() {
                return log::info!("doc: page {at} picked is gone");
            }
            // The view, not the cursor, as the status bar's jump.
            docs.mark_view(cx);
            view.update(cx, |view, cx| view.show_page(at, cx));
        });
        if let Err(error) = shown {
            log::warn!("doc: a page picked without its window: {error}");
        }
    }
}

impl Docs {
    /// Goes to `to`; Back returns to what was shown.
    pub(crate) fn jump(&mut self, to: Rect, cx: &mut Context<Self>) {
        self.mark_place(cx);
        self.go(to, cx);
    }

    /// Remembers the place of the active tab for Back.
    pub(crate) fn mark_place(&mut self, cx: &mut Context<Self>) {
        let Some(tab) = self.active_tab() else {
            return;
        };
        let view = tab.view.read(cx);
        // A picked page still shown: the view is the place.
        if view.view_place().page.is_some() {
            return self.mark_view(cx);
        }
        let Some(cursor) = view.cursor() else {
            return;
        };
        // A jump the cursor has not caught up with.
        let place = match self.going {
            // Unless the user scrolled since.
            Some((id, seq, after, to))
                if id == tab.id && view.scroll() == after && !view.reported(seq) =>
            {
                to
            }
            // Scrolled away from the caret: the view is the place.
            _ if view.viewport().1 > 0.0
                && !view.was_shown((cursor.0, cursor.1, cursor.2.max(1), cursor.3.max(1))) =>
            {
                return self.mark_view(cx);
            }
            _ => cursor,
        };
        self.back.push((tab.id, Place::Cursor(place)));
        cx.notify();
    }

    /// Remembers the active tab's view for Back.
    pub(crate) fn mark_view(&mut self, cx: &mut Context<Self>) {
        let Some(tab) = self.active_tab() else {
            return;
        };
        let at = tab.view.read(cx).view_place();
        self.back.push((tab.id, Place::View(at)));
        cx.notify();
    }

    /// Puts the active tab's cursor at `to`.
    fn go(&mut self, to: Rect, cx: &mut Context<Self>) {
        let Some(tab) = self.active_tab() else {
            return;
        };
        let (id, view) = (tab.id, tab.view.clone());
        let (seq, after) = view.update(cx, |view, cx| {
            view.reveal(to, cx);
            (view.sent(), view.scroll())
        });
        self.going = Some((id, seq, after, to));
    }

    /// History left, and no original over the tab.
    pub(crate) fn can_back(&self, cx: &App) -> bool {
        !self.back.is_empty() && self.review.read(cx).original_view().is_none()
    }

    /// Marks the current place, then runs a jump command.
    pub(crate) fn jump_command(&mut self, id: &str, cx: &mut Context<Self>) {
        self.mark_place(cx);
        self.run_active(id, &[], cx);
    }

    pub fn on_back(&mut self, _: &GoBack, _: &mut Window, cx: &mut Context<Self>) {
        if self.review.read(cx).original_view().is_some() {
            return log::info!("doc: back waits while the original shows");
        }
        let Some((id, place)) = self.back.pop() else {
            return;
        };
        let Some(view) = self.tab(id).map(|tab| tab.view.clone()) else {
            let text = Docs::text(cx, "doc.nav.gone", &[]);
            return self.toast(text, Severity::Warning, cx);
        };
        log::info!("doc: back to tab {id}");
        // Back abandons a jump still on its way.
        self.going = None;
        self.core.set_active(Some(id));
        match place {
            Place::Cursor(to) => self.go(to, cx),
            Place::View(at) => view.update(cx, |view, cx| view.return_to(at, cx)),
        }
        cx.notify();
    }
}

impl Render for Navigator {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        let text = |key: &str| Docs::text(cx, key, &[]);
        let docs = self.docs.clone();
        let back = docs
            .upgrade()
            .is_some_and(|docs| docs.read(cx).can_back(cx));
        let head = Button::new("doc-nav-back", text("doc.nav.back"))
            .size(ControlSize::Sm)
            .variant(ButtonVariant::Ghost)
            .icon(IconName::ArrowLeft)
            .disabled(!back)
            .on_click(move |_, window, cx| window.dispatch_action(Box::new(GoBack), cx));
        let pane = SegmentedControl::new(
            "doc-nav-pane",
            match self.pane {
                Pane::Outline => "outline",
                Pane::Pages => "pages",
                Pane::Marks => "marks",
            },
        )
        .size(ControlSize::Sm)
        .segment("outline", text("doc.nav.outline"), Some(IconName::List))
        .segment("pages", text("doc.nav.pages"), Some(IconName::FileText))
        .segment("marks", text("doc.nav.marks"), Some(IconName::Bookmark))
        .on_change({
            let this = this.clone();
            move |value, _, cx| {
                this.update(cx, |navigator, cx| {
                    navigator.pane = match value.as_ref() {
                        "pages" => Pane::Pages,
                        "marks" => Pane::Marks,
                        _ => Pane::Outline,
                    };
                    cx.notify();
                })
            }
        });
        let body = match self.pane {
            Pane::Outline => {
                let mut outline = Outline::new("doc-nav-outline");
                for (at, heading) in self.outline.iter().enumerate() {
                    let level = usize::try_from(heading.level).expect("a level") + 1;
                    outline = outline.item(at.to_string(), heading.text.clone(), level);
                }
                if let Some(at) = self.outline.iter().position(|heading| heading.current) {
                    outline = outline.current(at.to_string());
                }
                // The places shown: a reread may change the list.
                let places: Vec<_> = self.outline.iter().map(|heading| heading.rect).collect();
                let docs = self.docs.clone();
                outline
                    .on_select(move |key, _, cx| {
                        let at: usize = key.parse().expect("an outline index");
                        Navigator::jump(&docs, places[at], cx);
                    })
                    .into_any_element()
            }
            Pane::Pages => {
                let pages = self
                    .shown
                    .as_ref()
                    .map(|shown| shown.view.read(cx).pages().to_vec())
                    .unwrap_or_default();
                // The page the status bar names.
                let current = self
                    .shown
                    .as_ref()
                    .and_then(|shown| shown.view.read(cx).active_page());
                let rows = pages.iter().enumerate().map(|(at, _)| {
                    let docs = docs.clone();
                    let label: SharedString =
                        Docs::text(cx, "doc.nav.page", &[("n", &(at + 1).to_string())]);
                    ListItem::new(("doc-nav-page", at), label)
                        .selected(current == Some(at))
                        .on_click(move |_, _, cx| Navigator::show_page(&docs, at, cx))
                });
                List::new().children(rows).into_any_element()
            }
            Pane::Marks => {
                let rows = self.marks.iter().enumerate().map(|(at, mark)| {
                    let docs = docs.clone();
                    let to = mark.rect.expect("listed marks are placed");
                    ListItem::new(("doc-nav-mark", at), mark.name.clone())
                        .on_click(move |_, _, cx| Navigator::jump(&docs, to, cx))
                });
                List::new().children(rows).into_any_element()
            }
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_2()
            .p_2()
            .child(head)
            .child(pane)
            .child(
                ScrollArea::new("doc-nav-scroll")
                    .vertical()
                    .flex_1()
                    .min_h_0()
                    .child(body),
            )
    }
}

#[cfg(test)]
mod tests;
