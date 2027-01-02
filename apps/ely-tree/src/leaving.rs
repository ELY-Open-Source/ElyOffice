//! Leaving while Git runs: it is stopped first.

use std::{cell::RefCell, rc::Rc, time::Duration};

use futures::{
    FutureExt as _,
    channel::oneshot,
    future::{Shared, select},
};
use gpui::{App, Context, Entity, Global, Window};

use crate::{running::Asked, tree::Tree};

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

/// A quit waits for a stopped run, `LONGEST` at most.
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

/// Marks the run `of` finds once a stop doubts.
pub fn doubt(
    doubts: Option<oneshot::Receiver<()>>,
    cx: &mut Context<Tree>,
    of: impl Fn(&mut Tree) -> Option<&mut Asked> + 'static,
) {
    let Some(doubts) = doubts else { return };
    cx.spawn(async move |this, cx| {
        // An error: the run is gone, and no doubt came.
        if doubts.await.is_err() {
            return;
        }
        this.update(cx, |tree, cx| {
            if let Some(asked) = of(tree) {
                *asked = Asked::Unsure;
                cx.notify();
            }
        })
        .ok();
    })
    .detach();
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

    /// Runs that may go on though stopped; None: the clone.
    fn unsure(&self) -> Vec<Option<u64>> {
        let cloning = self.cloning.as_ref().map(|cloning| (None, cloning.asked));
        let nets = self
            .repos
            .iter()
            .filter_map(|opened| Some((Some(opened.id), opened.net.as_ref()?.asked)));
        cloning
            .into_iter()
            .chain(nets)
            .filter(|(_, asked)| *asked == Asked::Unsure)
            .map(|(repo, _)| repo)
            .collect()
    }

    /// Stops all; stays once to show what may run on.
    pub fn leave(&mut self, cx: &mut Context<Self>) -> bool {
        let shown = self.unsure();
        self.stop_all(cx);
        // One shown before does not speak for another.
        match self.unsure().into_iter().find(|repo| !shown.contains(repo)) {
            Some(repo) => {
                log::warn!("tree: the window stays to show that Git may run on");
                if repo.is_some() {
                    self.activate(repo, cx);
                }
                false
            }
            None => true,
        }
    }
}
