//! A deleted slide's countdown waits; undo brings it back running.

use std::collections::HashSet;

use gpui::Context;

use super::Clocks;

impl Clocks {
    /// Pauses the countdowns in `gone`; resumes those back.
    pub fn hold(&mut self, gone: &HashSet<u64>, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        let mut stilled = Vec::new();
        let mut resumed = 0;
        for (id, run) in &mut self.runs {
            match (gone.contains(id), run.since) {
                (true, Some(since)) => {
                    run.spent += now.saturating_duration_since(since);
                    run.since = None;
                    self.held.insert(*id);
                    stilled.push(*id);
                }
                (false, None) if self.held.remove(id) => {
                    run.since = Some(now);
                    resumed += 1;
                }
                _ => {}
            }
        }
        // A read that changes no countdown redraws nothing.
        if stilled.is_empty() && resumed == 0 {
            return;
        }
        for id in &stilled {
            self.hush(*id);
        }
        log::info!(
            "show: {} countdowns wait for their slides, {resumed} resume; {} held",
            stilled.len(),
            self.held.len()
        );
        self.keep_ticking(cx);
        cx.notify();
    }
}
