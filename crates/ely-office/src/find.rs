//! Find and replace over the active document (DOC-12, TABLE-08).

use std::collections::VecDeque;

use ely_gpui_component::{
    editor::{FindOptions, FindWidget},
    forms::{InputEvent, TextInput},
    primitives::{Severity, raise},
    secondary,
};
use ely_lok::{Found, LokView, Rect};
use ely_ui::commands;
use gpui::{
    AnyElement, App, AppContext as _, Context, Div, Entity, Focusable as _,
    InteractiveElement as _, IntoElement, KeyBinding, ParentElement as _, Styled as _,
    Subscription, Window, actions, div,
};

use crate::{Commands as _, Host, Tabs as _, text};
use ely_ui::i18n::counted;

actions!(office, [FindReplace, OpenReplace, FindNext, FindPrevious]);

/// Replace's chord; Cmd+H hides the app on macOS.
pub const REPLACE_KEYS: &str = if cfg!(target_os = "macos") {
    "alt-cmd-f"
} else {
    "ctrl-h"
};

/// Binds Find, Replace, and F3 / Shift+F3 step keys.
pub fn bind_find_keys(cx: &mut App) {
    let at = Some(commands::CONTEXT);
    cx.bind_keys([
        KeyBinding::new(secondary!("f"), FindReplace, at),
        KeyBinding::new("f3", FindNext, at),
        KeyBinding::new("shift-f3", FindPrevious, at),
        KeyBinding::new(REPLACE_KEYS, OpenReplace, at),
    ]);
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Asked {
    All,
    Step,
}

/// Where Back returns: a cursor spot, or a view.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Place {
    Cursor(Rect),
    View(ely_lok::ViewPlace),
}

/// A place and the tab it is in.
pub type Spot = (u64, Place);

/// A request, whether it still counts, and a step's start.
pub type Request = (Asked, bool, Option<Spot>);

/// The open find box and what the kernel last found.
pub struct Finder {
    /// The tab it searches.
    tab: u64,
    /// The tab's own view, or the one in front.
    view: Entity<LokView>,
    pub query: Entity<TextInput>,
    pub replace: Option<Entity<TextInput>>,
    pub options: FindOptions,
    /// Every match from the last count, in order.
    pub all: Vec<Found>,
    /// The reached match, while the selection is on it.
    pub current: Option<usize>,
    /// The match the last step reached.
    reached: Option<usize>,
    /// The view's search count already taken.
    seen: u64,
    /// Requests still to answer; a newer query voids older ones.
    pub pending: VecDeque<Request>,
    /// Steps waiting for a count to land.
    pub queued: VecDeque<bool>,
    /// The first hit marked its place for Back.
    left: bool,
    /// The view's edit count and undo history last seen.
    edited: u64,
    history: Option<String>,
    /// The edit count of the newest history check applied.
    checked: u64,
    /// The document changed since the count.
    pub stale: bool,
    /// Replace All's report bump when it was sent.
    replacing: Option<u64>,
    _query: Subscription,
    _replace: Option<Subscription>,
}

pub trait Finding: Host<Engine = crate::Lok> {
    /// Binds Find, Replace, and step actions on the root.
    fn bind_find(root: Div, cx: &mut Context<Self>) -> Div {
        root.on_action(cx.listener(Self::on_find))
            .on_action(cx.listener(Self::on_replace))
            .on_action(cx.listener(Self::on_find_next))
            .on_action(cx.listener(Self::on_find_previous))
    }

    fn on_find(&mut self, _: &FindReplace, window: &mut Window, cx: &mut Context<Self>) {
        self.open_find(false, window, cx);
    }

    fn on_replace(&mut self, _: &OpenReplace, window: &mut Window, cx: &mut Context<Self>) {
        self.open_find(true, window, cx);
    }

    fn on_find_next(&mut self, _: &FindNext, window: &mut Window, cx: &mut Context<Self>) {
        self.step_or_open(true, window, cx);
    }

    fn on_find_previous(&mut self, _: &FindPrevious, window: &mut Window, cx: &mut Context<Self>) {
        self.step_or_open(false, window, cx);
    }

    /// Goes to a match; asks for words when none.
    fn step_or_open(&mut self, forward: bool, window: &mut Window, cx: &mut Context<Self>) {
        let ready = (self.here()).is_some_and(|finder| !finder.query.read(cx).text().is_empty());
        if !ready || self.asking(cx) {
            return self.open_find(false, window, cx);
        }
        self.step(forward, cx);
    }

    /// Creates a Replace field whose Enter replaces one match.
    fn make_replace(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Entity<TextInput>, Subscription) {
        let field = cx.new(|cx| TextInput::new(window, cx));
        let subscription = cx.subscribe(&field, |host, _, event, cx| {
            if matches!(event, InputEvent::Submit) {
                host.replace(false, cx);
            }
        });
        (field, subscription)
    }

    /// Opens Find, optionally expanding Replace and pre-filling the selection.
    fn open_find(&mut self, replace: bool, window: &mut Window, cx: &mut Context<Self>) {
        // It would open under the dialog and take its keys.
        if self.asking(cx) {
            return log::info!("{}: no find under a dialog", Self::KIND.app.slug());
        }
        if replace && self.refuses(cx) {
            return;
        }
        let Some(tab) = self.active_tab() else {
            let text = text(cx, "command.blocked.no_document", &[]);
            return self.toast(text, Severity::Warning, cx);
        };
        let id = tab.id;
        if self
            .core()
            .finder
            .as_ref()
            .is_some_and(|finder| finder.tab == id)
        {
            if replace {
                let needs = self
                    .core()
                    .finder
                    .as_ref()
                    .is_some_and(|finder| finder.replace.is_none());
                if needs {
                    let (field, sub) = self.make_replace(window, cx);
                    if let Some(finder) = self.core_mut().finder.as_mut() {
                        finder.replace = Some(field);
                        finder._replace = Some(sub);
                    }
                }
                if let Some(finder) = self.core().finder.as_ref() {
                    let target = if finder.query.read(cx).text().is_empty() {
                        &finder.query
                    } else {
                        finder.replace.as_ref().unwrap_or(&finder.query)
                    };
                    window.focus(&target.focus_handle(cx), cx);
                }
                cx.notify();
                return;
            }
            if let Some(finder) = self.core().finder.as_ref() {
                let query = finder.query.clone();
                let len = query.read(cx).text().len();
                query.update(cx, |field, cx| field.select(0..len, cx));
                window.focus(&query.focus_handle(cx), cx);
            }
            return;
        }
        let view = (self.front_view(id, cx)).unwrap_or_else(|| tab.view.clone());
        let edited = view.read(cx).edited();
        let has_selection = !view.read(cx).selection().is_empty();
        self.mark_found(Vec::new(), cx);
        self.set_aside();
        let (seen, pending) = self.take_up(&view, cx);
        let query = cx.new(|cx| TextInput::new(window, cx));
        let subscription = cx.subscribe(&query, |host, _, event, cx| match event {
            InputEvent::Changed => host.count_matches(cx),
            InputEvent::Submit => host.step(true, cx),
            _ => {}
        });
        let (replace_field, replace_sub) = if replace {
            let (field, sub) = self.make_replace(window, cx);
            (Some(field), Some(sub))
        } else {
            (None, None)
        };
        window.focus(&query.focus_handle(cx), cx);
        self.core_mut().finder = Some(Finder {
            tab: id,
            view,
            query,
            replace: replace_field,
            options: FindOptions::default(),
            all: Vec::new(),
            current: None,
            reached: None,
            seen,
            pending,
            queued: VecDeque::new(),
            left: false,
            edited,
            history: None,
            checked: edited,
            stale: false,
            replacing: None,
            _query: subscription,
            _replace: replace_sub,
        });
        self.check_history(id, edited, false, cx);
        if has_selection {
            self.prefill_selection(id, replace, cx);
        }
        cx.notify();
    }

    /// The view's count, and asks a closed find left there.
    fn take_up(&mut self, view: &Entity<LokView>, cx: &App) -> (u64, VecDeque<Request>) {
        let seen = view.read(cx).search().0;
        let left = &mut self.core_mut().find_left;
        let dead = left
            .iter()
            .position(|(of, ..)| *of == view.entity_id())
            .map_or(0, |at| {
                let (_, then, asks) = left.remove(at);
                asks.saturating_sub(seen - then)
            });
        let pending = (0..dead).map(|_| (Asked::Step, false, None)).collect();
        (seen, pending)
    }

    /// Counts anew once another view fronts the tab.
    fn follow_front(&mut self, cx: &mut Context<Self>) {
        let Some(finder) = self.here() else {
            return;
        };
        let id = finder.tab;
        let own = self.tab(id).map(|tab| tab.view.clone());
        let Some(view) = self.front_view(id, cx).or(own) else {
            return;
        };
        if finder.view == view {
            return;
        }
        self.mark_found(Vec::new(), cx);
        self.leave_asks();
        let (seen, pending) = self.take_up(&view, cx);
        let edited = view.read(cx).edited();
        let Some(finder) = self.core_mut().finder.as_mut() else {
            return;
        };
        finder.all.clear();
        finder.queued.clear();
        (finder.view, finder.seen, finder.pending) = (view, seen, pending);
        (finder.current, finder.reached, finder.replacing) = (None, None, None);
        (finder.edited, finder.checked, finder.history) = (edited, edited, None);
        self.check_history(id, edited, false, cx);
        self.count_matches(cx);
    }

    /// Reads the active selection off-thread to pre-fill an empty query.
    fn prefill_selection(&mut self, id: u64, replace: bool, cx: &mut Context<Self>) {
        // A find closed and opened again asks for itself.
        let Some(asked) = (self.core().finder.as_ref()).map(|finder| finder.query.entity_id())
        else {
            return;
        };
        let front = (self.front_view(id, cx)).map(|view| view.read(cx).read_at());
        self.read_in(
            id,
            move |worker, doc| front.as_ref().unwrap_or(doc).selection_text(worker),
            move |host, read, window, cx| {
                let selected = match read {
                    Ok(selected) => selected,
                    Err(error) => {
                        return log::warn!("{}: no words to find: {error}", Self::KIND.app.slug());
                    }
                };
                let Some(words) = single_line_selection(&selected) else {
                    return;
                };
                let Some((query, focus)) = host
                    .core()
                    .finder
                    .as_ref()
                    .filter(|finder| finder.query.entity_id() == asked)
                    .map(|finder| {
                        let next = replace
                            .then(|| finder.replace.clone())
                            .flatten()
                            .unwrap_or_else(|| finder.query.clone());
                        (finder.query.clone(), next)
                    })
                else {
                    return;
                };
                if !query.read(cx).text().is_empty() {
                    return;
                }
                query.update(cx, |field, cx| {
                    field.set_text(words, cx);
                    field.select(0..words.len(), cx);
                });
                // The user may have moved on while it was read.
                if query.focus_handle(cx).is_focused(window) {
                    window.focus(&focus.focus_handle(cx), cx);
                }
            },
            cx,
        );
    }

    /// Checks the undo history in the background; moves mark stale.
    fn check_history(&mut self, id: u64, edited: u64, counted: bool, cx: &mut Context<Self>) {
        let Some(view) = (self.core().finder.as_ref()).map(|finder| finder.view.entity_id()) else {
            return;
        };
        let front = (self.front_view(id, cx)).map(|view| view.read(cx).read_at());
        self.read_in(
            id,
            move |worker, doc| worker.values(front.as_ref().unwrap_or(doc), ".uno:Undo"),
            move |host, read, _, cx| {
                let history = match read {
                    Ok(history) => history,
                    Err(error) => return host.find_failed(&error, cx),
                };
                let slug = Self::KIND.app.slug();
                let open = host.core_mut().finder.as_mut();
                let Some(finder) = open.filter(|finder| finder.view.entity_id() == view) else {
                    return;
                };
                // A check for older edits never overrides a newer one.
                if edited < finder.checked {
                    return;
                }
                let moved = finder.history.as_ref().is_some_and(|old| *old != history);
                if counted {
                    finder.stale = false;
                } else if moved && edited > finder.checked {
                    log::info!("{slug}: the text changed under the finder");
                    finder.stale = true;
                }
                (finder.checked, finder.history) = (edited, Some(history));
                cx.notify();
            },
            cx,
        );
    }

    /// The query and its options as `find.run` values.
    fn search_values(&self, cx: &Context<Self>, command: &str, back: bool) -> Option<Vec<String>> {
        let finder = self.here()?;
        let query = finder.query.read(cx).text().to_string();
        if query.is_empty() {
            return None;
        }
        let options = finder.options;
        let flag = |on: bool, yes: &str, no: &str| if on { yes } else { no }.to_string();
        Some(vec![
            query,
            back.to_string(),
            command.to_string(),
            flag(options.case, "0", "256"),
            flag(options.word, "16", "0"),
            flag(options.regex, "2", "1"),
        ])
    }

    fn run_search(
        &mut self,
        id: &str,
        values: Vec<String>,
        asked: Option<(Asked, Option<Spot>)>,
        cx: &mut Context<Self>,
    ) {
        if let Some((finder, (asked, from))) = self.core_mut().finder.as_mut().zip(asked) {
            finder.pending.push_back((asked, true, from));
        }
        let values: Vec<&str> = values.iter().map(String::as_str).collect();
        let active = self.core().active();
        let Some(front) = active.and_then(|tab| self.front_view(tab, cx)) else {
            return self.run_active(id, &values, cx);
        };
        if let Err(error) = front.update(cx, |view, _| view.run(id, &values)) {
            self.find_failed(&error, cx);
        }
    }

    fn find_failed(&self, error: &std::io::Error, cx: &mut Context<Self>) {
        let text = text(cx, "office.error.engine", &[("error", &error.to_string())]);
        self.toast(text, Severity::Danger, cx);
    }

    /// Counts every match; the kernel highlights them.
    fn count_matches(&mut self, cx: &mut Context<Self>) {
        // A count is no step: its old match goes plain.
        self.mark_found(Vec::new(), cx);
        if let Some(finder) = self.core_mut().finder.as_mut() {
            finder
                .pending
                .iter_mut()
                .for_each(|(_, live, _)| *live = false);
            finder.queued.clear();
        }
        let Some(values) = self.search_values(cx, "1", false) else {
            if let Some(finder) = self.core_mut().finder.as_mut() {
                finder.all.clear();
                (finder.reached, finder.current) = (None, None);
            }
            return cx.notify();
        };
        self.run_search("find.run", values, Some((Asked::All, None)), cx);
    }

    fn step(&mut self, forward: bool, cx: &mut Context<Self>) {
        let Some(finder) = self.here() else {
            return;
        };
        if finder.stale {
            return self.count_matches(cx);
        }
        if counting(finder) {
            let finder = self.core_mut().finder.as_mut().expect("the finder is open");
            finder.queued.push_back(forward);
            return;
        }
        if let Some(values) = self.search_values(cx, "0", !forward) {
            let from = self.search_from(cx);
            self.run_search("find.run", values, Some((Asked::Step, from)), cx);
        }
    }

    /// Replaces the chosen match, or every one; then counts again.
    fn replace(&mut self, every: bool, cx: &mut Context<Self>) {
        if self.refuses(cx) {
            return;
        }
        let Some(finder) = self.here() else {
            return;
        };
        let Some(field) = &finder.replace else {
            return;
        };
        if finder.stale {
            return self.count_matches(cx);
        }
        if !every && finder.current.is_none() {
            return self.step(true, cx);
        }
        let with = field.read(cx).text().to_string();
        let Some(mut values) = self.search_values(cx, if every { "3" } else { "2" }, false) else {
            return;
        };
        values.push(with);
        if every {
            let mark = self.active_tab().map(|tab| tab.view.read(cx).replaced().0);
            if let Some(finder) = self.core_mut().finder.as_mut() {
                finder.replacing = mark;
            }
        }
        // A replace reports only when nothing is left.
        self.run_search("find.replace", values, None, cx);
        self.count_matches(cx);
    }

    /// Takes a search outcome or an edit.
    fn found(&mut self, id: u64, view: &Entity<LokView>, cx: &mut Context<Self>) {
        let Some(finder) = self
            .core()
            .finder
            .as_ref()
            .filter(|finder| finder.view == *view)
        else {
            return;
        };
        let edited = view.read(cx).edited();
        let (count, found) = {
            let (count, found) = view.read(cx).search();
            (count, found.to_vec())
        };
        let outcomes = usize::try_from(count - finder.seen).expect("a count of outcomes");
        let answered = (0..outcomes)
            .fold(None, |last, _| {
                let finder = self.core_mut().finder.as_mut().expect("the finder is open");
                let next = finder.pending.pop_front();
                next.map(|(asked, live, from)| live.then_some((asked, from)))
                    .or(last)
            })
            .flatten();
        let (asked, from) = answered.unzip();
        let finder = self.core().finder.as_ref().expect("the finder is open");
        let counted = asked == Some(Asked::All);
        if edited != finder.edited || counted {
            let finder = self.core_mut().finder.as_mut().expect("the finder is open");
            finder.edited = edited;
            // A fresh count is current now; older checks drop.
            if counted {
                (finder.stale, finder.checked) = (false, edited);
            }
            self.check_history(id, edited, counted, cx);
        }
        // Only a hit moved the cursor, so only it marks.
        if asked == Some(Asked::Step)
            && !found.is_empty()
            && let Some(from) = from.flatten()
            && let Some(finder) = self.core_mut().finder.as_mut()
            && !std::mem::replace(&mut finder.left, true)
        {
            self.search_left(from, cx);
        }
        let finder = self.core_mut().finder.as_mut().expect("the finder is open");
        if count != finder.seen {
            finder.seen = count;
            match (asked, found.first()) {
                (Some(Asked::All), _) => {
                    finder.all = found.clone();
                    finder.reached = None;
                }
                (Some(Asked::Step), None) => {
                    finder.all = found.clone();
                    finder.reached = None;
                    view.update(cx, |view, cx| view.mark_found(Vec::new(), cx));
                }
                (Some(Asked::Step), Some(first)) => {
                    finder.reached = finder.all.iter().position(|at| at == first);
                    let first = first.1;
                    let rects = found.iter().map(|(_, rect)| *rect).collect();
                    view.update(cx, |view, cx| {
                        view.mark_found(rects, cx);
                        view.show_found(first, cx);
                    });
                }
                (None, _) => log::info!(
                    "{}: a search outcome nobody asked for",
                    Self::KIND.app.slug()
                ),
            }
            log::info!(
                "{}: {} matches, at {:?}",
                Self::KIND.app.slug(),
                finder.all.len(),
                finder.reached
            );
        }
        let replaced = view.read(cx).replaced();
        let finder = self.core_mut().finder.as_mut().expect("the finder is open");
        let report = replace_report(finder, replaced);
        let queued = if counting(finder) {
            Default::default()
        } else {
            std::mem::take(&mut finder.queued)
        };
        self.place_match(view, cx);
        for forward in queued {
            self.step(forward, cx);
        }
        if let Some(count) = report {
            self.report_replaced(count, cx);
        }
    }

    /// Numbers the reached match while the selection is on it.
    fn place_match(&mut self, view: &Entity<LokView>, cx: &App) {
        let Some(finder) = (self.core_mut().finder.as_mut()).filter(|finder| finder.view == *view)
        else {
            return;
        };
        let read = view.read(cx);
        let selected = (read.selection().first()).map(|rect| (read.part(), *rect));
        finder.current = (finder.reached).filter(|at| selected == Some(finder.all[*at]));
    }

    /// Says what Replace All replaced.
    fn report_replaced(&mut self, count: u64, cx: &mut Context<Self>) {
        log::info!("{}: replace all changed {count}", Self::KIND.app.slug());
        let (text, severity) = match count {
            0 => (text(cx, "office.find.replaced_none", &[]), Severity::Info),
            n => (
                counted(cx, "office.find.replaced", n, &[("n", &n.to_string())]),
                Severity::Success,
            ),
        };
        self.toast(text, severity, cx);
    }

    /// Marks the searched view's step match; empty clears it.
    fn mark_found(&self, found: Vec<Rect>, cx: &mut Context<Self>) {
        let Some(view) = self
            .core()
            .finder
            .as_ref()
            .map(|finder| finder.view.clone())
        else {
            return;
        };
        view.update(cx, |view, cx| view.mark_found(found, cx));
    }

    fn close_find(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.mark_found(Vec::new(), cx);
        self.set_aside();
        if let Some(tab) = self.active_tab() {
            let view = (self.front_view(tab.id, cx)).unwrap_or_else(|| tab.view.clone());
            window.focus(&view.read(cx).focus_handle().clone(), cx);
        }
        cx.notify();
    }

    /// Drops the finder; its unanswered asks stay counted.
    fn set_aside(&mut self) {
        self.leave_asks();
        self.core_mut().finder = None;
    }

    /// Keeps the count of asks its view has not answered.
    fn leave_asks(&mut self) {
        let Some(finder) = &self.core().finder else {
            return;
        };
        // Counted from the last answer it took.
        if !finder.pending.is_empty() {
            let left = (
                finder.view.entity_id(),
                finder.seen,
                finder.pending.len() as u64,
            );
            self.core_mut().find_left.push(left);
        }
    }

    /// The finder, when it searches the active tab.
    fn here(&self) -> Option<&Finder> {
        self.core()
            .finder
            .as_ref()
            .filter(|finder| Some(finder.tab) == self.core().active())
    }

    /// The find box over the page, while open.
    fn find_box(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let finder = self.here()?;
        let this = cx.entity();
        let mut widget = FindWidget::new(
            "office-find",
            &finder.query,
            finder.current,
            finder.all.len(),
        )
        .options(finder.options)
        .on_options({
            let this = this.clone();
            move |options, _, cx| {
                this.update(cx, |host, cx| {
                    if let Some(finder) = host.core_mut().finder.as_mut() {
                        finder.options = options;
                    }
                    host.count_matches(cx);
                })
            }
        })
        .on_step({
            let this = this.clone();
            move |forward, _, cx| this.update(cx, |host, cx| host.step(forward, cx))
        })
        .on_replace({
            let this = this.clone();
            move |every, _, cx| this.update(cx, |host, cx| host.replace(every, cx))
        })
        .on_toggle_replace({
            let this = this.clone();
            move |show, window, cx| {
                this.update(cx, |host, cx| {
                    let built = show.then(|| host.make_replace(window, cx));
                    if let Some(finder) = host.core_mut().finder.as_mut() {
                        match built {
                            Some((field, sub)) => {
                                finder.replace = Some(field);
                                finder._replace = Some(sub);
                            }
                            None => {
                                finder.replace = None;
                                finder._replace = None;
                            }
                        }
                    }
                    cx.notify();
                })
            }
        })
        .on_close(move |window, cx| this.update(cx, |host, cx| host.close_find(window, cx)));
        if let Some(field) = &finder.replace {
            widget = widget.replace(field);
        }
        if finder.stale {
            widget = widget.error(text(cx, "office.find.stale", &[]));
        }
        let place = div()
            .absolute()
            .top_2()
            .right_4()
            .block_mouse_except_scroll()
            .child(widget);
        Some(raise("office-find-layer", place).into_any_element())
    }
}

impl<H: Host<Engine = crate::Lok>> Finding for H {}

/// Whether a live count is still on its way.
fn counting(finder: &Finder) -> bool {
    finder
        .pending
        .iter()
        .any(|(asked, live, _)| *live && *asked == Asked::All)
}

/// Replace All's count once its report lands.
fn replace_report(finder: &mut Finder, (bump, count): (u64, u64)) -> Option<u64> {
    let mark = finder.replacing?;
    if mark == bump {
        return None;
    }
    finder.replacing = None;
    Some(count)
}

/// Short single-line selection text eligible to pre-fill Find.
fn single_line_selection(text: &str) -> Option<&str> {
    if text.trim().is_empty()
        || text.contains('\n')
        || text.contains(['\r', '\t'])
        || text.chars().count() > 200
    {
        return None;
    }
    Some(text)
}

#[cfg(test)]
mod tests {
    use super::single_line_selection;

    #[test]
    fn selection_prefill_accepts_short_single_line_text_only() {
        assert_eq!(single_line_selection("alpha"), Some("alpha"));
        assert_eq!(single_line_selection("two words"), Some("two words"));
        assert_eq!(single_line_selection(""), None);
        assert_eq!(single_line_selection("   \t "), None);
        assert_eq!(single_line_selection("line 1\nline 2"), None);
        assert_eq!(single_line_selection("line 1\rline 2"), None);
        assert_eq!(single_line_selection("cell 1\tcell 2"), None);
        let long = "a".repeat(201);
        assert_eq!(single_line_selection(&long), None);
        let max = "a".repeat(200);
        assert_eq!(single_line_selection(&max), Some(max.as_str()));
    }
}
