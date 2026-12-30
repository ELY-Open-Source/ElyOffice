//! A cell drag past the view's edge scrolls it (#15).

use std::time::Duration;

use gpui::{Context, Modifiers, Pixels, Point, point, px};

use super::LokView;

/// How often a drag held past the edge scrolls.
const TICK: Duration = Duration::from_millis(40);
/// The most one tick scrolls, in pixels.
const FASTEST: f32 = 120.0;

/// The drag's last pointer, and whether the ticks run.
#[derive(Default)]
pub(super) struct Edge {
    at: Option<(Point<Pixels>, Modifiers)>,
    ticking: bool,
    /// A press the worker may keep, until it answers.
    unsure: Option<u64>,
    /// This press opened a formula: the page stays.
    still: bool,
    /// The kernel holds a left press whose release was lost.
    stale: bool,
}

impl LokView {
    /// The drag follows the pointer, in the view or out.
    pub(super) fn drag_to(
        &mut self,
        at: Point<Pixels>,
        modifiers: Modifiers,
        cx: &mut Context<Self>,
    ) {
        if self.carry_to(at, modifiers) {
            return cx.notify();
        }
        self.edge.at = Some((at, modifiers));
        let inside = self.inside(at);
        self.mouse(2, inside, 1, 1, &modifiers);
        if inside != at && !self.edge.ticking && !self.edge.still {
            log::info!("lok: a drag past the edge scrolls");
            self.edge.ticking = true;
            cx.spawn(async move |this, cx| {
                loop {
                    cx.background_executor().timer(TICK).await;
                    match this.update(cx, |view, cx| view.edge_tick(cx)) {
                        Ok(true) => {}
                        _ => break,
                    }
                }
            })
            .detach();
        }
    }

    /// One scroll toward the pointer; false ends the ticks.
    pub(super) fn edge_tick(&mut self, cx: &mut Context<Self>) -> bool {
        let held = self.edge.at.filter(|_| self.dragging);
        let Some((at, modifiers)) = held.filter(|(at, _)| self.inside(*at) != *at) else {
            self.edge.ticking = false;
            return false;
        };
        // A press on a formula opens it; the page stays.
        if self.edge.unsure.is_some_and(|press| !self.reported(press)) {
            return true;
        }
        self.edge.still |= self.edge.unsure.is_some() && self.press_held();
        if self.edge.still {
            self.edge.ticking = false;
            return false;
        }
        let inside = self.inside(at);
        // Farther out, faster.
        let step = |by: Pixels| f32::from(by).clamp(-FASTEST, FASTEST);
        self.scroll_by(step(inside.x - at.x), step(inside.y - at.y), cx);
        self.mouse(2, inside, 1, 1, &modifiers);
        true
    }

    /// Whether a left press still holds something.
    pub(super) fn holds(&self) -> bool {
        self.dragging || self.holds_own()
    }

    /// Whether it holds what the kernel knows nothing of.
    pub(super) fn holds_own(&self) -> bool {
        self.grip.is_some() || self.carry.is_some() || self.holds_border()
    }

    /// Forgets a left press that was never let go.
    pub(super) fn forget_press(&mut self, cx: &mut Context<Self>) {
        (self.edge.unsure, self.edge.still) = (None, false);
        if !self.holds() {
            return;
        }
        log::info!("lok: a press whose release never came is let go");
        // A release made up here could click a link.
        self.edge.stale |= self.dragging && self.carry.is_none();
        self.end_drag();
        (self.grip, self.carry) = (None, None);
        self.let_border_go();
        cx.notify();
    }

    /// The left press sent, the `count`th; a formula's perhaps.
    pub(super) fn pressed(&mut self, count: usize) {
        let text = !self.doc.is_sheet() && !self.doc.is_deck();
        self.edge.unsure = (text && count > 1).then_some(self.sent);
    }

    /// A new left press ends a stale one.
    pub(super) fn mend(&mut self) {
        self.edge.stale = false;
    }

    /// Whether the kernel waits for a release that was lost.
    pub(super) fn stale(&self) -> bool {
        self.edge.stale
    }

    /// The held press, if any, began an in-place edit.
    pub(super) fn began_in_place(&mut self) {
        self.edge.still = self.dragging && self.edge.unsure.is_some();
    }

    #[cfg(test)]
    pub(super) fn edge_runs(&self) -> bool {
        self.edge.ticking
    }

    /// `at` pulled a pixel inside the view.
    fn inside(&self, at: Point<Pixels>) -> Point<Pixels> {
        let (origin, (width, height)) = (self.origin, self.viewport);
        let right = origin.x + px(width - 1.0).max(px(0.));
        let bottom = origin.y + px(height - 1.0).max(px(0.));
        point(at.x.clamp(origin.x, right), at.y.clamp(origin.y, bottom))
    }

    /// The drag is over: no more ticks.
    pub(super) fn end_drag(&mut self) {
        self.dragging = false;
        self.edge.at = None;
    }

    /// A left press starts a drag, and repaints.
    pub(super) fn press(&mut self, cx: &mut Context<Self>) {
        self.dragging = true;
        cx.notify();
    }

    /// A release ends the drag; an ended drag repaints.
    pub(super) fn release(&mut self, cx: &mut Context<Self>) {
        if self.dragging {
            cx.notify();
        }
        self.end_drag();
    }
}
