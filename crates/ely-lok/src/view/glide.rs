//! A wheel notch glides to its place, as Office does.

use std::time::{Duration, Instant};

use ely_gpui_component::{motion, theme::ActiveTheme as _};
use gpui::Context;

use super::{Geom, LokView};

/// Main scroll across, down, then first panes', in twips.
pub(super) type Offsets = [i32; 4];

/// Offsets, split, zoom, freeze and part a glide must find.
type Standing = (Offsets, bool, Geom, (i32, i32), usize);

/// The farthest offset a view can hold.
const FAR: i64 = i32::MAX as i64;

/// A notch's glide from the view's place to its target.
#[derive(Clone, Copy)]
pub(super) struct Glide {
    from: Offsets,
    to: Offsets,
    since: Instant,
    takes: Duration,
    /// What the glide last left; any other change ends it.
    left: Standing,
}

impl LokView {
    /// Where the view stands, as a glide sees it.
    fn standing(&self) -> Standing {
        let first = self.split.map_or((0, 0), |split| split.first);
        let offsets = [self.scroll.0, self.scroll.1, first.0, first.1];
        let split = self.split.is_some();
        (offsets, split, self.geom, self.frozen, self.part)
    }

    fn set_offsets(&mut self, at: Offsets) {
        self.scroll = (at[0], at[1]);
        if let Some(split) = self.split.as_mut() {
            split.first = (at[2], at[3]);
        }
    }

    /// `from` less `by`, within the scrollable range, as jumps are.
    fn aimed(&mut self, from: Offsets, by: Offsets) -> Offsets {
        let raw: Offsets = std::array::from_fn(|at| {
            let to = i64::from(from[at]) - i64::from(by[at]);
            to.clamp(0, FAR) as i32
        });
        // A sheet's extent grows with where the view goes.
        let was = self.standing().0;
        self.set_offsets(raw);
        let ((mx, my), (ox, oy)) = self.scroll_limits();
        self.set_offsets(was);
        let most = [mx, my, ox, oy];
        std::array::from_fn(|at| match by[at] {
            0 => from[at],
            _ => raw[at].clamp(0, most[at]),
        })
    }

    /// Takes twips off the main scroll and the first panes.
    pub(super) fn move_by(&mut self, by: Offsets, cx: &mut Context<Self>) {
        self.stop_glide();
        let to = self.aimed(self.standing().0, by);
        self.set_offsets(to);
        self.clamp_scroll();
        cx.notify();
    }

    /// A notch: glides as `move_by` jumps, unless motion is reduced.
    pub(super) fn glide_by(&mut self, by: Offsets, cx: &mut Context<Self>) {
        if cx.theme().reduced_motion {
            return self.move_by(by, cx);
        }
        let here = self.standing();
        // A glide under way carries its rest on.
        let aim = match self.glide.filter(|glide| glide.left == here) {
            Some(glide) => glide.to,
            None => here.0,
        };
        self.glide = Some(Glide {
            from: here.0,
            to: self.aimed(aim, by),
            since: self.now(),
            takes: motion::duration(motion::BASE, cx),
            left: here,
        });
        cx.notify();
    }

    /// Ends any glide; another scroll takes over.
    pub(super) fn stop_glide(&mut self) {
        self.glide = None;
    }

    /// Ends every scroll under way: another sheet or none shows.
    pub(super) fn stop_moving(&mut self) {
        self.stop_glide();
        self.autoscroll = None;
    }

    /// Moves a glide on; true while more remains.
    pub(super) fn glide_on(&mut self) -> bool {
        let Some(mut glide) = self.glide.take() else {
            return false;
        };
        if glide.left != self.standing() {
            return false;
        }
        let elapsed = self.now().saturating_duration_since(glide.since);
        let t = (elapsed.as_secs_f32() / glide.takes.as_secs_f32().max(1e-3)).min(1.0);
        let eased = f64::from(motion::ease_out_cubic(t));
        let want: Offsets = std::array::from_fn(|at| {
            let (from, to) = (i64::from(glide.from[at]), i64::from(glide.to[at]));
            (from + ((to - from) as f64 * eased).round() as i64) as i32
        });
        self.set_offsets(want);
        self.clamp_scroll();
        glide.left = self.standing();
        // An axis at an edge stops; the others glide on.
        for at in 0..want.len() {
            if glide.left.0[at] != want[at] {
                (glide.from[at], glide.to[at]) = (glide.left.0[at], glide.left.0[at]);
            }
        }
        if t < 1.0 && glide.from != glide.to {
            self.glide = Some(glide);
        }
        self.glide.is_some()
    }
}
