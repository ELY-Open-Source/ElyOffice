//! Writes that must reach the disk before the app quits.

use futures::future::{FutureExt as _, Shared};
use gpui::{App, Global, Task};

/// A write others may await; it stays in its queue.
pub type Write = Shared<Task<()>>;

/// Each gives its unfinished write, if any.
type Pending = Box<dyn Fn() -> Option<Write>>;

/// Whether new work keeps the app.
type Busy = Box<dyn FnOnce(&mut App) -> bool>;

#[derive(Default)]
struct Drains {
    pending: Vec<Pending>,
    waiting: Option<Asks>,
    /// The app was told to quit.
    quit: bool,
}

/// The quits asked while the writes end.
#[derive(Default)]
struct Asks {
    /// A plain quit was asked.
    plain: bool,
    /// Asked quits' conditions.
    asked: Vec<Busy>,
    /// The last window closed.
    last: bool,
}

impl Asks {
    /// Plain beats asked; asked beats the last window's.
    fn quits(self, cx: &mut App) -> bool {
        if self.plain {
            return true;
        }
        if !self.asked.is_empty() {
            return !self.asked.into_iter().any(|busy| busy(cx));
        }
        !(self.last && crate::tray::holds(cx))
    }
}

impl Global for Drains {}

/// A write `task`, kept so a quit can await it.
pub fn write(task: Task<()>) -> Write {
    task.shared()
}

/// A quit through `quit` first awaits what `pending` gives.
pub fn hold(pending: impl Fn() -> Option<Write> + 'static, cx: &mut App) {
    cx.default_global::<Drains>()
        .pending
        .push(Box::new(pending));
}

/// The writes not yet ended.
fn unfinished(cx: &App) -> Vec<Write> {
    let Some(drains) = cx.try_global::<Drains>() else {
        return Vec::new();
    };
    drains
        .pending
        .iter()
        .filter_map(|pending| pending())
        .filter(|write| write.peek().is_none())
        .collect()
}

/// Quits once every held write has ended, later ones too.
pub fn quit(cx: &mut App) {
    ask(cx, |asks| asks.plain = true);
}

/// As `quit`, unless `busy` finds work come in meanwhile.
pub fn quit_unless(cx: &mut App, busy: impl FnOnce(&mut App) -> bool + 'static) {
    ask(cx, |asks| asks.asked.push(Box::new(busy)));
}

/// The last window closed: quits unless one is held.
pub(crate) fn quit_after_last(cx: &mut App) {
    ask(cx, |asks| asks.last = true);
}

/// Quits now; once per run, whoever asks.
pub(crate) fn quit_now(cx: &mut App) {
    if std::mem::replace(&mut cx.default_global::<Drains>().quit, true) {
        return log::info!("ui: the app is quitting already");
    }
    cx.quit();
}

/// Joins `add` to the wait, started if none.
fn ask(cx: &mut App, add: impl FnOnce(&mut Asks)) {
    if unfinished(cx).is_empty() {
        return quit_now(cx);
    }
    let drains = cx.default_global::<Drains>();
    let started = drains.waiting.is_some();
    add(drains.waiting.get_or_insert_default());
    // One wait serves every ask to quit.
    if started {
        return log::info!("ui: already quitting once the writes end");
    }
    cx.spawn(async move |cx| {
        loop {
            let writes = cx.update(|cx| unfinished(cx));
            if writes.is_empty() {
                break;
            }
            log::info!("ui: {} writes finish before quitting", writes.len());
            futures::future::join_all(writes).await;
        }
        cx.update(|cx| {
            let asks = cx.default_global::<Drains>().waiting.take();
            // A document may have come while the writes ran.
            match asks.is_some_and(|asks| asks.quits(cx)) {
                false => log::info!("ui: the writes ended, but work came in; not quitting yet"),
                true => {
                    log::info!("ui: the writes ended; quitting");
                    quit_now(cx);
                }
            }
        });
    })
    .detach();
}

/// Closing the last document window quits from now on.
struct Listening;

impl Global for Listening {}

/// Whether the last document window's end quits the app.
pub(crate) fn listening(cx: &App) -> bool {
    cx.has_global::<Listening>()
}

/// Closing the last document window quits, after the writes.
pub(crate) fn quit_with_last_window(cx: &mut App) {
    // gpui would otherwise quit before the writes end.
    cx.set_quit_mode(gpui::QuitMode::Explicit);
    cx.set_global(Listening);
    cx.on_window_closed(move |cx, closed| {
        log::info!("ui: a window closed, {} open", cx.windows().len());
        if crate::tray::closed(closed, cx) {
            quit_after_last(cx);
        }
    })
    .detach();
}

#[cfg(test)]
mod tests;
