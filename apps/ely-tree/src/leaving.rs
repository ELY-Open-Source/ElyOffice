//! Leaving while Git runs: it is stopped, and told if not.

use std::{cell::RefCell, rc::Rc, time::Duration};

use futures::{
    FutureExt as _,
    channel::oneshot,
    future::{Shared, select},
};
use gpui::{App, Context, Entity, Global, Window};

use crate::{running::Asked, tree::Tree};

/// Longer than the ten seconds a stop gives Git.
const LONGEST: Duration = Duration::from_secs(12);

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

/// A quit waits for a run asked to stop, no longer than `LONGEST`.
pub fn wait_for(asked: Asked, gone: &Gone, cx: &mut App) {
    if asked == Asked::No {
        return;
    }
    let (gone, longest) = (gone.clone(), cx.background_executor().timer(LONGEST));
    let run = ely_ui::draining::write(cx.background_executor().spawn(async move {
        select(gone, longest).await;
    }));
    let stopped = &cx.default_global::<Stopped>().0;
    let mut stopped = stopped.borrow_mut();
    stopped.retain(running);
    stopped.push(run);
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
    let closing = tree.downgrade();
    ely_gpui_component::shell::guard_close(window, cx, move |_, cx| {
        closing
            .update(cx, |tree, cx| tree.leave(cx))
            .unwrap_or(true)
    });
    let quitting = tree.downgrade();
    ely_ui::commands::route_quit(cx, move |cx| {
        if quitting
            .update(cx, |tree, cx| tree.leave(cx))
            .unwrap_or(true)
        {
            ely_ui::draining::quit(cx);
        }
    });
}

impl Tree {
    /// Stops all that runs.
    pub fn stop_all(&mut self, cx: &mut Context<Self>) {
        self.stop_clone(cx);
        let running: Vec<u64> = self
            .repos
            .iter()
            .filter(|opened| opened.net.is_some())
            .map(|opened| opened.id)
            .collect();
        for id in running {
            self.stop_remote(id, cx);
        }
    }

    /// Whether a run may go on though stopped; its repository.
    fn unsure(&self) -> Option<Option<u64>> {
        let cloning = self.cloning.as_ref().map(|cloning| (None, cloning.asked));
        let nets = self
            .repos
            .iter()
            .filter_map(|opened| Some((Some(opened.id), opened.net.as_ref()?.asked)));
        cloning
            .into_iter()
            .chain(nets)
            .find(|(_, asked)| *asked == Asked::Unsure)
            .map(|(repo, _)| repo)
    }

    /// Stops all; stays once to show what may run on.
    pub fn leave(&mut self, cx: &mut Context<Self>) -> bool {
        let shown = self.unsure().is_some();
        self.stop_all(cx);
        match self.unsure() {
            Some(repo) if !shown => {
                log::warn!("tree: the window stays to show that Git may run on");
                if repo.is_some() {
                    self.activate(repo, cx);
                }
                false
            }
            _ => true,
        }
    }
}
