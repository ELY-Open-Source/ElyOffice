//! Writes that must reach the disk before the app quits.

use futures::future::{FutureExt as _, Shared};
use gpui::{App, Global, Task};

/// A write others may await; it stays in its queue.
pub type Write = Shared<Task<()>>;

/// Each gives its unfinished write, if any.
type Pending = Box<dyn Fn() -> Option<Write>>;

#[derive(Default)]
struct Drains {
    pending: Vec<Pending>,
    quitting: bool,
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
    quit_unless(cx, |_| false);
}

/// As `quit`, unless `busy` finds work come in meanwhile.
pub fn quit_unless(cx: &mut App, busy: impl FnOnce(&mut App) -> bool + 'static) {
    if unfinished(cx).is_empty() {
        return cx.quit();
    }
    let drains = cx.default_global::<Drains>();
    // One wait serves every ask to quit.
    if std::mem::replace(&mut drains.quitting, true) {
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
            cx.default_global::<Drains>().quitting = false;
            // A document may have come while the writes ran.
            match busy(cx) {
                true => log::info!("ui: the writes ended, but work came in; not quitting yet"),
                false => {
                    log::info!("ui: the writes ended; quitting");
                    cx.quit();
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
            quit_unless(cx, crate::tray::has_documents);
        }
    })
    .detach();
}

#[cfg(test)]
mod tests;
