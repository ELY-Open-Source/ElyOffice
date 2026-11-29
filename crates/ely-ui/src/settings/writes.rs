//! Settings writes, one after another; quitting waits for them.

use std::{cell::RefCell, rc::Rc};

use futures::channel::oneshot;
use gpui::{App, AppContext as _, Global, Task};

use crate::draining::{self, Write};

/// The last write asked; each new one follows it.
#[derive(Default)]
struct Writes(Rc<RefCell<Option<Write>>>);

impl Global for Writes {}

/// The quit waits for the settings' last write.
pub(super) fn install(cx: &mut App) {
    let last = Rc::clone(&cx.default_global::<Writes>().0);
    draining::hold(move || last.borrow().clone(), cx);
}

/// Runs `work` off the window after the writes before it.
pub(super) fn in_turn<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static, cx: &mut App) -> Task<Option<T>> {
    let (sent, got) = oneshot::channel();
    let last = Rc::clone(&cx.default_global::<Writes>().0);
    let before = last.borrow().clone();
    let write = cx.background_spawn(async move {
        if let Some(before) = before {
            before.await;
        }
        // Nobody waits once the app has gone.
        if sent.send(work()).is_err() {
            log::info!("settings: a write ended after its app");
        }
    });
    *last.borrow_mut() = Some(draining::write(write));
    cx.background_spawn(async move { got.await.ok() })
}

#[cfg(test)]
mod tests;
