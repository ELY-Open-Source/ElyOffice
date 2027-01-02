//! Leaving while Git runs: it is stopped first.

use std::{cell::RefCell, rc::Rc, time::Duration};

use futures::{
    FutureExt as _,
    channel::oneshot,
    future::{Shared, select},
};
use gpui::{AnyWindowHandle, App, Context, Entity, Global, Window};

use crate::{
    running::{Asked, Stop},
    tree::Tree,
};

/// A stop's own wait, and a little more.
const LONGEST: Duration = crate::running::LONGEST.saturating_add(Duration::from_secs(1));

/// Ends with its run.
pub type Gone = Shared<oneshot::Receiver<()>>;

/// The run drops the first once it ended.
pub fn gone() -> (oneshot::Sender<()>, Gone) {
    let (here, gone) = oneshot::channel();
    (here, gone.shared())
}

/// Stopped runs a quit waits for.
#[derive(Default)]
struct Stopped(Rc<RefCell<Vec<ely_ui::draining::Write>>>);

impl Global for Stopped {}

/// Polled: a peek alone never sees the end.
fn running(run: &ely_ui::draining::Write) -> bool {
    run.clone().now_or_never().is_none()
}

/// A run's stop, as the window shows it.
pub struct Halt {
    pub stop: Stop,
    pub asked: Asked,
    /// The window stayed once to show this doubt.
    warned: bool,
    gone: Gone,
}

impl Halt {
    pub fn new(stop: Stop, gone: Gone) -> Halt {
        Halt {
            stop,
            asked: Asked::No,
            warned: false,
            gone,
        }
    }

    /// Asks, unless all were told; a quit then waits.
    pub fn ask(&mut self, cx: &mut App) {
        if self.asked == Asked::Told {
            return;
        }
        self.asked = self.stop.ask();
        let (gone, longest) = (self.gone.clone(), cx.background_executor().timer(LONGEST));
        let run = ely_ui::draining::write(cx.background_executor().spawn(async move {
            select(gone, longest).await;
        }));
        let stopped = &cx.default_global::<Stopped>().0;
        let mut stopped = stopped.borrow_mut();
        stopped.retain(running);
        stopped.push(run);
    }
}

/// Shows it once a watch of `stop` doubts.
pub fn doubt(stop: Stop, doubts: Option<oneshot::Receiver<()>>, cx: &mut Context<Tree>) {
    let Some(doubts) = doubts else { return };
    cx.spawn(async move |this, cx| {
        // An error: the run is gone, and no doubt came.
        if doubts.await.is_err() {
            return;
        }
        this.update(cx, |tree, cx| {
            let mut halts = tree.halts();
            // By the run itself: another may have taken its place.
            if let Some((_, halt)) = halts.iter_mut().find(|(_, halt)| halt.stop.is(&stop)) {
                halt.asked = Asked::Unsure;
                tree.go_on(cx);
                cx.notify();
            }
        })
        .ok();
    })
    .detach();
}

/// What is left to do once Git stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leave {
    Close(AnyWindowHandle),
    Quit,
}

/// Whether a quit would wait.
#[cfg(test)]
pub fn waits(cx: &App) -> bool {
    cx.try_global::<Stopped>()
        .is_some_and(|stopped| stopped.0.borrow().iter().any(running))
}

/// Closing the window, or Quit, stops Git first.
pub fn guard(tree: &Entity<Tree>, window: &mut Window, cx: &mut App) {
    let stopped = Rc::clone(&cx.default_global::<Stopped>().0);
    ely_ui::draining::hold(
        move || {
            let stopped = stopped.borrow();
            stopped.iter().find(|run| running(run)).cloned()
        },
        cx,
    );
    let (closing, here) = (tree.downgrade(), window.window_handle());
    ely_gpui_component::shell::guard_close(window, cx, move |_, cx| {
        closing
            .update(cx, |tree, cx| tree.leave(Leave::Close(here), cx))
            .unwrap_or(true)
    });
    let quitting = tree.downgrade();
    ely_ui::commands::route_quit(cx, move |cx| {
        if quitting
            .update(cx, |tree, cx| tree.leave(Leave::Quit, cx))
            .unwrap_or(true)
        {
            ely_ui::draining::quit(cx);
        }
    });
}

impl Tree {
    /// Every run's stop; None: the clone's.
    fn halts(&mut self) -> Vec<(Option<u64>, &mut Halt)> {
        let clone = self.cloning.iter_mut().map(|one| (None, &mut one.halt));
        let nets = self
            .repos
            .iter_mut()
            .filter_map(|one| Some((Some(one.id), &mut one.net.as_mut()?.halt)));
        clone.chain(nets).collect()
    }

    /// Stops all that runs.
    pub fn stop_all(&mut self, cx: &mut Context<Self>) {
        for (_, halt) in self.halts() {
            halt.ask(cx);
        }
        cx.notify();
    }

    /// Stops all; true once the window may go.
    pub fn leave(&mut self, how: Leave, cx: &mut Context<Self>) -> bool {
        // Asked again meanwhile: no more waiting here.
        if self.leaving.take().is_some() {
            return true;
        }
        self.stop_all(cx);
        if self.warn(cx) {
            return false;
        }
        let ended = self.halts().iter().all(|(_, halt)| halt.warned);
        if !ended {
            self.leaving = Some(how);
        }
        ended
    }

    /// Shows one doubt not shown before, if there is one.
    fn warn(&mut self, cx: &mut Context<Self>) -> bool {
        let mut halts = self.halts();
        let Some((repo, halt)) = halts
            .iter_mut()
            .find(|(_, halt)| halt.asked == Asked::Unsure && !halt.warned)
        else {
            return false;
        };
        halt.warned = true;
        let repo = *repo;
        log::warn!("tree: the window stays to show that git may run on");
        if repo.is_some() {
            self.activate(repo, cx);
        }
        true
    }

    /// Leaves once all ended; a new doubt stays instead.
    pub(crate) fn go_on(&mut self, cx: &mut Context<Self>) {
        let Some(how) = self.leaving else { return };
        if self.warn(cx) {
            self.leaving = None;
            return;
        }
        if !self.halts().iter().all(|(_, halt)| halt.warned) {
            return;
        }
        self.leaving = None;
        // Later: this runs inside an update of the window's view.
        cx.defer(move |cx| match how {
            Leave::Quit => ely_ui::draining::quit(cx),
            Leave::Close(window) => {
                let closed = window.update(cx, |_, window, _| window.remove_window());
                if let Err(error) = closed {
                    log::info!("tree: the window had closed: {error}");
                }
            }
        });
    }
}
