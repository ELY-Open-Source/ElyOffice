//! Leaving while Git runs: it is stopped first.

use std::{cell::RefCell, rc::Rc, time::Duration};

use futures::{
    FutureExt as _,
    channel::{mpsc::UnboundedReceiver, oneshot},
    future::{Shared, select},
};
use gpui::{AnyWindowHandle, App, Context, Entity, Global, SharedString, Window};

use crate::{
    running::{Asked, Left, News, Running, Stop},
    tree::Tree,
};

/// A stop's own wait, and a little more.
const LONGEST: Duration = crate::running::LONGEST.saturating_add(Duration::from_secs(1));

/// Stopped runs a quit waits for.
#[derive(Default)]
struct Stopped(Rc<RefCell<Vec<ely_ui::draining::Write>>>);

impl Global for Stopped {}

/// Polled: a peek alone never sees the end.
fn running(run: &ely_ui::draining::Write) -> bool {
    run.clone().now_or_never().is_none()
}

/// A run under way, as the window shows it.
pub struct Live {
    /// Git's last line.
    pub said: SharedString,
    pub stop: Stop,
    asked: bool,
    unsure: bool,
    /// The window stayed once to show its doubt.
    warned: bool,
    /// Ends with the run.
    gone: Shared<oneshot::Receiver<()>>,
}

impl Live {
    /// Reads `running` apart; `left` looks at what a failure left.
    pub fn new(
        running: Running,
        left: impl FnOnce(&std::io::Error) -> Left + Send + 'static,
    ) -> (Live, UnboundedReceiver<News>) {
        let (stop, (here, gone)) = (running.stop(), oneshot::channel());
        let heard = running.report(left, here);
        let live = Live {
            said: SharedString::default(),
            stop,
            asked: false,
            unsure: false,
            warned: false,
            gone: gone.shared(),
        };
        (live, heard)
    }

    /// Asked to stop; the button rests unless in doubt.
    pub fn asked(&self) -> bool {
        self.asked
    }

    /// Some of it may run on, later stops or not.
    pub fn unsure(&self) -> bool {
        self.unsure
    }

    pub fn doubt(&mut self) {
        self.unsure = true;
    }

    /// Asks once, or again in doubt; a quit then waits.
    pub fn ask(&mut self, cx: &mut App) {
        if self.asked && !self.unsure {
            return;
        }
        self.asked = true;
        self.unsure |= self.stop.ask() == Asked::Unsure;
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
    /// Every run under way; None: the clone.
    fn runs(&mut self) -> Vec<(Option<u64>, &mut Live)> {
        let clone = self.cloning.iter_mut().map(|one| (None, &mut one.run));
        let nets = self
            .repos
            .iter_mut()
            .filter_map(|one| Some((Some(one.id), &mut one.net.as_mut()?.run)));
        clone.chain(nets).collect()
    }

    /// Stops all that runs.
    pub fn stop_all(&mut self, cx: &mut Context<Self>) {
        for (_, run) in self.runs() {
            run.ask(cx);
        }
        cx.notify();
    }

    /// Stops all; true once the window may go.
    pub fn leave(&mut self, how: Leave, cx: &mut Context<Self>) -> bool {
        // Asked again meanwhile: no more waiting here.
        let again = self.leaving.take().is_some();
        self.released = false;
        self.stop_all(cx);
        for opened in &mut self.repos {
            // What waits behind a stopped or remote command goes.
            let kept = match opened.net {
                Some(_) => 0,
                None => opened.writes.iter().take_while(|one| !one.remote()).count(),
            };
            opened.writes.truncate(kept);
        }
        if !self.later.is_empty() {
            // Each close shows one more; none goes unseen.
            self.ask = None;
            cx.notify();
            return false;
        }
        if self.warn(cx) {
            return false;
        }
        self.released = again || !self.busy();
        if !self.released {
            self.leaving = Some(how);
        }
        self.released
    }

    /// Whether anything is waited for, a shown doubt aside.
    fn busy(&self) -> bool {
        let cloning = self.cloning.iter().any(|one| !one.run.warned);
        cloning
            || self.repos.iter().any(|one| match &one.net {
                Some(net) => !net.run.warned,
                None => one.writing || !one.writes.is_empty(),
            })
    }

    /// Whether a command may start: none once the window goes.
    pub(crate) fn starts(&self, remote: bool) -> bool {
        let starts = !self.released && !(remote && self.leaving.is_some());
        if !starts {
            log::info!("tree: leaving; no new command starts");
        }
        starts
    }

    /// News while leaving keeps the window: it is asked again.
    pub(crate) fn stays(&mut self) {
        if self.leaving.take().is_some() {
            log::info!("tree: the window stays to show what went wrong");
        }
    }

    /// Shows one doubt not shown before, if there is one.
    fn warn(&mut self, cx: &mut Context<Self>) -> bool {
        let mut runs = self.runs();
        let Some((repo, run)) = runs.iter_mut().find(|(_, run)| run.unsure && !run.warned) else {
            return false;
        };
        run.warned = true;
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
            return self.stays();
        }
        if self.busy() {
            return;
        }
        self.leaving = None;
        self.released = true;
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
