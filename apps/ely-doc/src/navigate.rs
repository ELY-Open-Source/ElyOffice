//! Outline, pages and bookmarks beside the page (DOC-16).

use std::sync::{Arc, Mutex};

use ely_gpui_component::{
    buttons::{Button, ButtonVariant, IconButton, SegmentedControl},
    forms::{Input, InputEvent, TextInput},
    layout::ScrollArea,
    lists::{List, ListItem, Outline},
    primitives::{IconName, Severity},
    theme::{ActiveTheme as _, ControlSize},
};
use ely_lok::{
    Doc, LokError, LokView, Rect, Reported, Worker,
    review::{Bookmark, Heading},
};
use gpui::{
    App, AppContext as _, Context, Entity, EventEmitter, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, SharedString, Styled as _, Subscription, WeakEntity, Window,
    actions, div,
};

use crate::docs::Docs;
use ely_office::prelude::*;

actions!(doc, [GoBack]);

pub(crate) mod jump;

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
    /// Bookmarks not laid out; none before the first read.
    unplaced: Option<usize>,
    pane: Pane,
    /// Maximum 1-based heading level shown in Outline.
    max_level: Option<usize>,
    filter: Option<Entity<TextInput>>,
    _filter_sub: Option<Subscription>,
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
            unplaced: None,
            pane: Pane::Outline,
            max_level: None,
            filter: None,
            _filter_sub: None,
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
        self.unplaced = None;
        self.max_level = None;
        if let Some(filter) = &self.filter {
            filter.update(cx, |input, cx| input.set_text("", cx));
        }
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
                self.unplaced = Some(hidden.len());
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

    /// The button that deletes the bookmark `name`.
    fn delete_button(docs: &WeakEntity<Docs>, at: usize, name: &str, cx: &App) -> IconButton {
        let (docs, name) = (docs.clone(), name.to_string());
        IconButton::new(("doc-nav-mark-delete", at), IconName::Trash2)
            .size(ControlSize::Sm)
            .variant(ButtonVariant::Ghost)
            .tooltip(Docs::text(cx, "doc.nav.delete_bookmark", &[]))
            .on_click(move |_, _, cx| {
                cx.stop_propagation();
                let sent = docs.update(cx, |docs, cx| {
                    docs.run_active("bookmark.delete", &[&name], cx)
                });
                if let Err(error) = sent {
                    log::warn!("doc: a bookmark deleted without its window: {error}");
                }
            })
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

    /// Jumps to the first item matching the current filter.
    pub(crate) fn jump_first(&self, cx: &mut App) {
        let query = self
            .filter
            .as_ref()
            .map(|input| input.read(cx).text().to_string())
            .unwrap_or_default();
        if query.trim().is_empty() {
            return;
        }
        match self.pane {
            Pane::Outline => {
                if let Some(&at) = filter_outline(&self.outline, &query, self.max_level).first() {
                    Self::jump(&self.docs, self.outline[at].rect, cx);
                }
            }
            Pane::Pages => {
                let count = self
                    .shown
                    .as_ref()
                    .map_or(0, |shown| shown.view.read(cx).pages().len());
                let matches = filter_pages(count, &query, |n| {
                    Docs::text(cx, "doc.nav.page", &[("n", &n.to_string())]).to_string()
                });
                if let Some(&at) = matches.first() {
                    Self::show_page(&self.docs, at, cx);
                }
            }
            Pane::Marks => {
                if let Some(&at) = filter_marks(&self.marks, &query).first()
                    && let Some(to) = self.marks[at].rect
                {
                    Self::jump(&self.docs, to, cx);
                }
            }
        }
    }

    /// The note for a pane known to list nothing.
    fn empty_note(&self) -> Option<&'static str> {
        let unplaced = self.unplaced?;
        match self.pane {
            Pane::Outline if self.outline.is_empty() => Some("doc.nav.empty_outline"),
            Pane::Marks if self.marks.is_empty() && unplaced == 0 => Some("doc.nav.empty_marks"),
            _ => None,
        }
    }

    fn ensure_filter(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Entity<TextInput> {
        let hint = Docs::text(
            cx,
            match self.pane {
                Pane::Outline => "doc.nav.filter_outline",
                Pane::Pages => "doc.nav.filter_pages",
                Pane::Marks => "doc.nav.filter_marks",
            },
            &[],
        );
        if let Some(filter) = &self.filter {
            filter.update(cx, |input, cx| input.set_placeholder(hint, cx));
            return filter.clone();
        }
        let filter = cx.new(|cx| TextInput::new(window, cx).placeholder(hint));
        let sub = cx.subscribe(
            &filter,
            |navigator, _, event: &InputEvent, cx| match event {
                InputEvent::Changed => cx.notify(),
                InputEvent::Submit => navigator.jump_first(cx),
                InputEvent::Focus | InputEvent::Blur => {}
            },
        );
        self.filter = Some(filter.clone());
        self._filter_sub = Some(sub);
        filter
    }
}

/// Case-insensitive substring match; blank queries match every item.
fn matches_query(haystack: &str, query: &str) -> bool {
    let needle = query.trim();
    needle.is_empty() || haystack.to_lowercase().contains(&needle.to_lowercase())
}

/// Indices of headings matching `query` and `max_level`.
pub(super) fn filter_outline(
    outline: &[Heading],
    query: &str,
    max_level: Option<usize>,
) -> Vec<usize> {
    outline
        .iter()
        .enumerate()
        .filter(|(_, heading)| {
            let level = usize::try_from(heading.level).unwrap_or(0) + 1;
            max_level.is_none_or(|limit| level <= limit) && matches_query(&heading.text, query)
        })
        .map(|(at, _)| at)
        .collect()
}

/// Zero-based page indices matching `query` by number or label.
pub(super) fn filter_pages(
    count: usize,
    query: &str,
    label: impl Fn(usize) -> String,
) -> Vec<usize> {
    let needle = query.trim();
    (0..count)
        .filter(|&at| {
            let n = at + 1;
            needle.is_empty() || n.to_string().contains(needle) || matches_query(&label(n), needle)
        })
        .collect()
}

/// Indices of bookmarks matching `query`.
pub(super) fn filter_marks(marks: &[Bookmark], query: &str) -> Vec<usize> {
    marks
        .iter()
        .enumerate()
        .filter(|(_, mark)| matches_query(&mark.name, query))
        .map(|(at, _)| at)
        .collect()
}

impl Docs {
    /// Goes to `to`; Back returns to what was shown.
    pub(crate) fn jump(&mut self, to: Rect, cx: &mut Context<Self>) {
        self.mark_place(cx);
        self.go(to, cx);
    }

    /// Remembers the place of the active tab for Back.
    pub(crate) fn mark_place(&mut self, cx: &mut Context<Self>) {
        self.back.extend(self.place(cx));
        cx.notify();
    }

    /// Where Back would return to in the active tab.
    fn place(&self, cx: &App) -> Option<(u64, Place)> {
        let tab = self.active_tab()?;
        let view = tab.view.read(cx);
        let shown = view.view_place();
        // A picked page still shown: the view is the place.
        if shown.page.is_some() {
            return Some((tab.id, Place::View(shown)));
        }
        let cursor = view.cursor()?;
        // A jump the cursor has not caught up with.
        let place = match self.going {
            // Unless the user scrolled since.
            Some((id, seq, after, to))
                if id == tab.id && view.scroll() == after && !view.reported(seq) =>
            {
                Place::Cursor(to)
            }
            // Scrolled away from the caret: the view is the place.
            _ if view.viewport().1 > 0.0
                && !view.was_shown((cursor.0, cursor.1, cursor.2.max(1), cursor.3.max(1))) =>
            {
                Place::View(shown)
            }
            _ => Place::Cursor(cursor),
        };
        Some((tab.id, place))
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
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let filter = self.ensure_filter(window, cx);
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
        let query = filter.read(cx).text().to_string();
        let filter_row = {
            let mut row = div().flex().items_center().gap_1().child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(Input::new(&filter).size(ControlSize::Sm)),
            );
            if !query.is_empty() {
                let clear = filter.clone();
                row = row.child(
                    IconButton::new("doc-nav-filter-clear", IconName::X)
                        .size(ControlSize::Sm)
                        .variant(ButtonVariant::Ghost)
                        .tooltip(text("doc.nav.clear_filter"))
                        .on_click(move |_, _, cx| {
                            clear.update(cx, |input, cx| input.set_text("", cx));
                        }),
                );
            }
            row
        };
        let depth =
            (self.pane == Pane::Outline && self.outline.iter().any(|h| h.level > 0)).then(|| {
                let picked = match self.max_level {
                    Some(1) => "1",
                    Some(2) => "2",
                    Some(3) => "3",
                    _ => "all",
                };
                let this = this.clone();
                SegmentedControl::new("doc-nav-depth", picked)
                    .size(ControlSize::Sm)
                    .segment("all", text("doc.nav.all_levels"), None)
                    .segment("1", "H1", None)
                    .segment("2", "H1–2", None)
                    .segment("3", "H1–3", None)
                    .on_change(move |value, _, cx| {
                        this.update(cx, |navigator, cx| {
                            navigator.max_level = match value.as_ref() {
                                "1" => Some(1),
                                "2" => Some(2),
                                "3" => Some(3),
                                _ => None,
                            };
                            cx.notify();
                        })
                    })
            });
        let note = |key: &str| {
            div()
                .px_2()
                .py_3()
                .text_xs()
                .text_color(cx.theme().colors.fg_muted)
                .child(Docs::text(cx, key, &[]))
                .into_any_element()
        };
        let body = match self.pane {
            Pane::Outline => {
                let shown = filter_outline(&self.outline, &query, self.max_level);
                if self.outline.is_empty() {
                    self.empty_note()
                        .map_or_else(|| div().into_any_element(), note)
                } else if shown.is_empty() {
                    note("doc.nav.no_matches")
                } else {
                    let mut outline = Outline::new("doc-nav-outline");
                    for &at in &shown {
                        let heading = &self.outline[at];
                        let level = usize::try_from(heading.level).expect("a level") + 1;
                        outline = outline.item(at.to_string(), heading.text.clone(), level);
                    }
                    if let Some(&at) = shown.iter().find(|&&at| self.outline[at].current) {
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
            }
            Pane::Pages => {
                let pages = self
                    .shown
                    .as_ref()
                    .map(|shown| shown.view.read(cx).pages().to_vec())
                    .unwrap_or_default();
                let shown = filter_pages(pages.len(), &query, |n| {
                    Docs::text(cx, "doc.nav.page", &[("n", &n.to_string())]).to_string()
                });
                if !pages.is_empty() && shown.is_empty() {
                    note("doc.nav.no_matches")
                } else {
                    // The page the status bar names.
                    let current = self
                        .shown
                        .as_ref()
                        .and_then(|shown| shown.view.read(cx).active_page());
                    let rows = shown.into_iter().map(|at| {
                        let docs = docs.clone();
                        let label: SharedString =
                            Docs::text(cx, "doc.nav.page", &[("n", &(at + 1).to_string())]);
                        ListItem::new(("doc-nav-page", at), label)
                            .selected(current == Some(at))
                            .on_click(move |_, _, cx| Navigator::show_page(&docs, at, cx))
                    });
                    List::new().children(rows).into_any_element()
                }
            }
            Pane::Marks => {
                let shown = filter_marks(&self.marks, &query);
                if self.marks.is_empty() {
                    self.empty_note()
                        .map_or_else(|| div().into_any_element(), note)
                } else if shown.is_empty() {
                    note("doc.nav.no_matches")
                } else {
                    let rows = shown.into_iter().map(|at| {
                        let mark = &self.marks[at];
                        let docs = docs.clone();
                        let to = mark.rect.expect("listed marks are placed");
                        let delete = Navigator::delete_button(&docs, at, &mark.name, cx);
                        let name = format!("delete {}", mark.name);
                        let delete = div().debug_selector(move || name).child(delete);
                        ListItem::new(("doc-nav-mark", at), mark.name.clone())
                            .trailing(delete)
                            .on_click(move |_, _, cx| Navigator::jump(&docs, to, cx))
                    });
                    List::new().children(rows).into_any_element()
                }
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
            .child(filter_row)
            .children(depth)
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
