//! A deleted slide's countdown waits; undo brings it back running.

use std::collections::HashSet;

use gpui::Context;

use super::Clocks;

impl Clocks {
    /// Pauses the countdowns in `gone`; resumes those back.
    pub fn hold(&mut self, gone: &HashSet<u64>, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        let mut stilled = Vec::new();
        for (id, run) in &mut self.runs {
            match (gone.contains(id), run.since) {
                (true, Some(since)) => {
                    run.spent += now.saturating_duration_since(since);
                    run.since = None;
                    self.held.insert(*id);
                    stilled.push(*id);
                }
                (false, None) if self.held.remove(id) => run.since = Some(now),
                _ => {}
            }
        }
        for id in &stilled {
            self.hush(*id);
        }
        log::info!(
            "show: {} countdowns wait for their slides; {} held",
            stilled.len(),
            self.held.len()
        );
        self.keep_ticking(cx);
        cx.notify();
    }
}
