//! Wheel notches glide the pages instead of jumping (#253).

use std::time::{Duration, Instant};

use ely_gpui_component::motion::{BASE, duration, ease_out_cubic, lerp};
use ely_gpui_component::theme::ActiveTheme as _;
use gpui::{App, Context, Pixels, ScrollDelta, ScrollEvent, Window, point, px};

use crate::layout::{Mode, Zoom};
use crate::view::PdfView;

/// What gives a scroll offset its meaning.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Basis {
    pub mode: Mode,
    pub zoom: Zoom,
    pub rotate: i32,
    pub pages: usize,
    pub measured: usize,
    pub room: (f32, f32),
}

/// A glide from one scroll spot toward another.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glide {
    pub from: (f32, f32),
    pub to: (f32, f32),
    pub start: Instant,
    pub span: Duration,
    /// The offset the glide last wrote, and under what.
    pub wrote: (f32, f32),
    pub basis: Basis,
}

impl Glide {
    /// Where the glide stands at `now`, and whether it ended.
    pub fn at(&self, now: Instant) -> ((f32, f32), bool) {
        let gone = now.saturating_duration_since(self.start);
        if gone >= self.span {
            return (self.to, true);
        }
        let t = ease_out_cubic(gone.as_secs_f32() / self.span.as_secs_f32());
        let (from, to) = (self.from, self.to);
        ((lerp(from.0, to.0, t), lerp(from.1, to.1, t)), false)
    }
}

/// A whole notch: whole lines on its axis.
pub fn whole_notch(event: &ScrollEvent) -> bool {
    match event.delta {
        ScrollDelta::Lines(lines) => {
            let main = if lines.x.abs() > lines.y.abs() {
                lines.x
            } else {
                lines.y
            };
            main != 0.0 && main.fract() == 0.0
        }
        ScrollDelta::Pixels(_) => false,
    }
}

/// A notch's pixels, larger axis only, one view at most.
fn notch_move(event: &ScrollEvent, line: Pixels, room: (f32, f32)) -> (f32, f32) {
    let delta = event.delta.pixel_delta(line);
    // Page-sized wheel settings multiply the lines.
    let tame = |d: f32, most: f32| {
        if d.is_nan() {
            0.0
        } else {
            d.clamp(-most, most)
        }
    };
    let (dx, dy) = (f32::from(delta.x), f32::from(delta.y));
    // The axis comes from the raw move, as gpui's.
    match dx.abs() > dy.abs() {
        true => (tame(dx, room.0.max(0.0)), 0.0),
        false => (0.0, tame(dy, room.1.max(0.0))),
    }
}

impl PdfView {
    /// A wheel notch glides the pages; true if taken.
    pub fn wheel_glide(
        &mut self,
        event: &ScrollEvent,
        line: Pixels,
        cx: &mut Context<Self>,
    ) -> bool {
        if !whole_notch(event) {
            // Pixels and part lines move at once.
            self.glide = None;
            return false;
        }
        let room = (
            f32::from(self.room.size.width),
            f32::from(self.room.size.height),
        );
        let (dx, dy) = notch_move(event, line, room);
        let now = cx.background_executor().now();
        // The scroll's own end, unless a jump changed the layout.
        let max = self.scroll.max_offset();
        let mut end = (f32::from(max.x), f32::from(max.y));
        // A jump not yet drawn is where the glide starts.
        if let Some((x, y)) = self.go_to.take() {
            self.scroll.set_offset(point(px(-x), px(-y)));
            end = self.spot().1;
        }
        let offset = self.scroll.offset();
        let still = (-f32::from(offset.x), -f32::from(offset.y));
        let (from, aim) = match self.live_glide() {
            Some(glide) => (glide.at(now).0, glide.to),
            None => (still, still),
        };
        let to = (
            (aim.0 - dx).clamp(0.0, end.0.max(0.0)),
            (aim.1 - dy).clamp(0.0, end.1.max(0.0)),
        );
        if to == aim {
            // Past the end: a glide runs on, else gpui.
            return self.live_glide().is_some();
        }
        self.forget_place();
        if cx.theme().reduced_motion {
            // The same capped move, at once.
            self.scroll.set_offset(point(px(-to.0), px(-to.1)));
            cx.notify();
            return true;
        }
        self.glide = Some(Glide {
            from,
            to,
            start: now,
            span: duration(BASE, cx),
            wrote: still,
            basis: self.basis(),
        });
        cx.notify();
        true
    }

    /// What the scroll offset means now.
    pub(crate) fn basis(&self) -> Basis {
        Basis {
            mode: self.mode,
            zoom: self.zoom,
            rotate: self.rotate,
            pages: self.sizes.len(),
            measured: self.measured,
            room: (
                f32::from(self.room.size.width),
                f32::from(self.room.size.height),
            ),
        }
    }

    /// The glide, unless another scroll or layout moved under it.
    pub(crate) fn live_glide(&self) -> Option<Glide> {
        let glide = self.glide?;
        let offset = self.scroll.offset();
        let (x, y) = (-f32::from(offset.x), -f32::from(offset.y));
        let kept = (x - glide.wrote.0).abs() < 0.01 && (y - glide.wrote.1).abs() < 0.01;
        (kept && glide.basis == self.basis()).then_some(glide)
    }

    /// Ends a glide where it stands now.
    pub(crate) fn stop_glide(&mut self, cx: &App) {
        if let Some(glide) = self.live_glide() {
            let ((x, y), _) = glide.at(cx.background_executor().now());
            self.scroll.set_offset(point(px(-x), px(-y)));
        }
        self.glide = None;
    }

    /// Moves a running glide to now; asks the next frame.
    pub(crate) fn glide_frame(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(mut glide) = self.live_glide() else {
            if self.glide.take().is_some() {
                log::debug!("pdf: another scroll moved; the glide gives way");
            }
            return;
        };
        let ((x, y), done) = glide.at(cx.background_executor().now());
        self.scroll.set_offset(point(px(-x), px(-y)));
        let offset = self.scroll.offset();
        glide.wrote = (-f32::from(offset.x), -f32::from(offset.y));
        self.glide = (!done).then_some(glide);
        if !done {
            cx.on_next_frame(window, |_, _, cx| cx.notify());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn glide(start: Instant) -> Glide {
        let basis = Basis {
            mode: Mode::Continuous,
            zoom: Zoom::Width,
            rotate: 0,
            pages: 1,
            measured: 1,
            room: (800.0, 600.0),
        };
        Glide {
            from: (0.0, 0.0),
            to: (0.0, 120.0),
            start,
            span: BASE,
            wrote: (0.0, 0.0),
            basis,
        }
    }

    #[test]
    fn a_glide_eases_out_and_lands_on_its_mark() {
        let start = Instant::now();
        let glide = glide(start);
        assert_eq!(glide.at(start), ((0.0, 0.0), false), "it starts still");
        let ((_, half), done) = glide.at(start + BASE / 2);
        assert!(!done);
        assert!((half - 105.0).abs() < 0.01, "fast first: {half}");
        let ((_, late), _) = glide.at(start + BASE * 9 / 10);
        assert!(late > half && late < 120.0, "gentle at the end: {late}");
        assert_eq!(glide.at(start + BASE), ((0.0, 120.0), true));
        assert_eq!(glide.at(start + BASE * 3), ((0.0, 120.0), true));
    }

    #[test]
    fn a_glide_never_runs_backward_in_time() {
        let start = Instant::now() + Duration::from_secs(1);
        assert_eq!(glide(start).at(start - BASE).0, (0.0, 0.0));
    }

    #[test]
    fn a_notch_moves_along_its_larger_axis_a_view_at_most() {
        let notch = |x, y| ScrollEvent {
            delta: ScrollDelta::Lines(point(x, y)),
            ..Default::default()
        };
        let room = (800.0, 600.0);
        let moved = |x, y| notch_move(&notch(x, y), px(40.0), room);
        assert_eq!(moved(0.0, -3.0), (0.0, -120.0));
        assert_eq!(moved(-2.0, 1.0), (-80.0, 0.0));
        assert_eq!(moved(1.0, 1.0), (0.0, 40.0));
        // A page-sized setting times the notches.
        assert_eq!(moved(0.0, -4.3e9), (0.0, -600.0), "one view down");
        assert_eq!(moved(-4.3e9, 0.0), (-800.0, 0.0), "one view across");
        assert_eq!(moved(0.0, f32::NAN), (0.0, 0.0));
        assert_eq!(moved(f32::NEG_INFINITY, 0.0), (-800.0, 0.0));
        // The axis comes before the cap.
        assert_eq!(moved(-16.0, -17.0), (0.0, -600.0), "down, not across");
    }

    #[test]
    fn only_a_whole_line_is_a_notch() {
        let lines = |x, y| ScrollEvent {
            delta: ScrollDelta::Lines(point(x, y)),
            ..Default::default()
        };
        assert!(whole_notch(&lines(0.0, -1.0)));
        assert!(whole_notch(&lines(-3.0, 0.5)));
        assert!(!whole_notch(&lines(0.0, 0.5)), "a high-res wheel step");
        assert!(!whole_notch(&lines(0.5, -0.9)));
        assert!(!whole_notch(&lines(0.0, f32::NAN)));
        assert!(!whole_notch(&lines(0.0, -1.5)), "half a Windows notch");
        let pixels = ScrollEvent {
            delta: ScrollDelta::Pixels(point(px(0.0), px(-300.0))),
            ..Default::default()
        };
        assert!(!whole_notch(&pixels), "trackpad pixels");
    }

    #[test]
    fn the_glide_takes_the_shared_motion_time() {
        assert_eq!(BASE, Duration::from_millis(200));
        assert!(BASE <= Duration::from_millis(220), "motion stays short");
    }
}
