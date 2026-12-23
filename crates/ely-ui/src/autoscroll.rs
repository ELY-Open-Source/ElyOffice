//! A middle click scrolls by the pointer's distance (#267).

use std::time::{Duration, Instant};

use ely_gpui_component::{
    primitives::{Icon, IconName},
    theme::{ActiveTheme as _, IconSize},
};
use gpui::{
    AnyElement, Context, CursorStyle, DispatchPhase, InteractiveElement as _, IntoElement as _,
    MouseMoveEvent, ParentElement as _, Pixels, Point, Styled as _, Subscription, Window, canvas,
    div, px,
};

/// Only Windows; Linux pastes with the middle button.
pub const ON: bool = cfg!(windows);

/// Pixels around the mark where nothing moves.
const REST: f32 = 12.0;

/// The mark's side.
const MARK: f32 = 28.0;

/// The longest time one step makes up for.
const LONGEST: Duration = Duration::from_millis(50);

/// Where a view keeps its scroll.
pub type Slot<V> = fn(&mut V) -> &mut Option<Autoscroll>;

/// A scroll under way, from its click to the next.
pub struct Autoscroll {
    from: Point<Pixels>,
    at: Point<Pixels>,
    pace: Pace,
    /// A write from and to, not yet painted.
    wrote: Option<(f32, f32)>,
    /// The click that ends it is down.
    pressed: bool,
    _ends: [Subscription; 2],
}

/// Where a view stands and its own reckoned end.
pub type Place = (f64, f64);

/// Steps over time, resting where they move nothing.
#[derive(Default)]
struct Pace {
    /// The last step; None while at rest.
    last: Option<Instant>,
    /// Part of a pixel not yet moved.
    rest: f32,
    /// Where the last whole step began, and if down.
    tried: Option<(Place, bool)>,
}

impl Pace {
    fn step(&mut self, speed: f32, now: Instant, place: Place) -> Option<f32> {
        let here = Some((place, speed > 0.0));
        // The last step moved nothing: an end.
        if speed == 0.0 || self.tried == here {
            (self.last, self.rest) = (None, 0.0);
            return None;
        }
        let since = self
            .last
            .map_or(Duration::ZERO, |last| now.saturating_duration_since(last));
        self.last = Some(now);
        self.rest += speed * since.min(LONGEST).as_secs_f32();
        let whole = self.rest.trunc();
        self.rest -= whole;
        self.tried = here.filter(|_| whole != 0.0);
        Some(whole)
    }

    fn keep(&mut self, by: f32) {
        self.rest += by;
        self.tried = None;
    }
}

/// Pixels a second, `away` pixels below the mark.
fn speed(away: f32) -> f32 {
    let past = away.abs() - REST;
    // f32 leaves a hair over at the edge.
    if past < 0.5 {
        return 0.0;
    }
    away.signum() * past * (2.0 + past / 40.0)
}

fn end<V: 'static>(view: &mut V, slot: Slot<V>, cx: &mut Context<V>) {
    if slot(view).take().is_some() {
        log::info!("autoscroll: ended");
        cx.notify();
    }
}

impl Autoscroll {
    /// Starts at `from`; keys and window switches end it.
    pub fn start<V: 'static>(
        from: Point<Pixels>,
        slot: Slot<V>,
        window: &mut Window,
        cx: &mut Context<V>,
    ) -> Self {
        log::info!("autoscroll: started");
        let view = cx.weak_entity();
        let keys = cx.intercept_keystrokes(move |_, _, cx| {
            if let Err(error) = view.update(cx, |view, cx| end(view, slot, cx)) {
                log::debug!("autoscroll: its view closed: {error}");
            }
        });
        let switched = cx.observe_window_activation(window, move |view, window, cx| {
            if !window.is_window_active() {
                end(view, slot, cx);
            }
        });
        Self {
            from,
            at: from,
            pace: Pace::default(),
            wrote: None,
            pressed: false,
            _ends: [keys, switched],
        }
    }

    /// Where the click that started it was.
    pub fn from(&self) -> Point<Pixels> {
        self.from
    }

    /// Whole pixels down by `now`; None at rest.
    pub fn step(&mut self, now: Instant, place: Place) -> Option<f32> {
        let speed = match self.pressed {
            true => 0.0,
            false => speed(f32::from(self.at.y - self.from.y)),
        };
        self.pace.step(speed, now, place)
    }

    /// Takes back a step too small for the view's scroll.
    pub fn keep(&mut self, by: f32) {
        self.pace.keep(by);
    }

    /// Notes a write that the paint may cut short.
    pub fn wrote(&mut self, from: f32, to: f32) {
        self.wrote = Some((from, to));
    }

    /// The last write was painted within `end`.
    pub fn painted(&mut self, end: f32) {
        if let Some((from, to)) = self.wrote.take()
            && to.clamp(0.0, end) != from
        {
            self.moved();
        }
    }

    /// The view moved, so its last step met no end.
    pub fn moved(&mut self) {
        self.pace.tried = None;
    }

    /// The mark, over a view that hears no mouse.
    pub fn layer<V: 'static>(
        &self,
        origin: Point<Pixels>,
        slot: Slot<V>,
        cx: &mut Context<V>,
    ) -> AnyElement {
        let at = self.from - origin;
        let view = cx.entity();
        // The pointer counts anywhere in the window.
        let moves = canvas(
            |_, _, _| {},
            move |_, _, window, _| {
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                    if phase == DispatchPhase::Capture {
                        view.update(cx, |view, cx| {
                            let Some(scroll) = slot(view) else { return };
                            // The ending click came up elsewhere.
                            if scroll.pressed && event.pressed_button.is_none() {
                                return end(view, slot, cx);
                            }
                            scroll.at = event.position;
                            cx.notify();
                        });
                    }
                });
            },
        );
        let theme = cx.theme();
        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .occlude()
            .cursor(CursorStyle::ResizeUpDown)
            .on_any_mouse_down(cx.listener(move |view, _, _, cx| {
                if let Some(scroll) = slot(view) {
                    scroll.pressed = true;
                }
                cx.stop_propagation();
            }))
            .capture_any_mouse_up(cx.listener(move |view, _, _, cx| {
                // The click that started it comes up here too.
                if slot(view).as_ref().is_some_and(|scroll| scroll.pressed) {
                    end(view, slot, cx);
                }
            }))
            .on_mouse_down_out(cx.listener(move |view, _, _, cx| end(view, slot, cx)))
            .child(moves)
            .child(
                div()
                    .absolute()
                    .left(at.x - px(MARK / 2.0))
                    .top(at.y - px(MARK / 2.0))
                    .size(px(MARK))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .border_1()
                    .border_color(theme.colors.border)
                    .bg(theme.colors.bg)
                    .child(
                        Icon::new(IconName::ChevronsUpDown)
                            .size(IconSize::Sm)
                            .color(theme.colors.fg),
                    ),
            )
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::{Pace, REST, speed};

    /// Steps 10 ms on at 1000 pixels a second.
    fn on(pace: &mut Pace, now: &mut Instant, down: bool, place: (f64, f64)) -> Option<f32> {
        *now += Duration::from_millis(10);
        pace.step(if down { 1000.0 } else { -1000.0 }, *now, place)
    }

    #[test]
    fn a_step_that_moved_nothing_rests_until_something_changes() {
        let (mut pace, mut now) = (Pace::default(), Instant::now());
        assert_eq!(on(&mut pace, &mut now, true, (90.0, 100.0)), Some(0.0));
        assert_eq!(on(&mut pace, &mut now, true, (90.0, 100.0)), Some(10.0));
        assert_eq!(on(&mut pace, &mut now, true, (99.0, 100.0)), Some(10.0));
        for _ in 0..4 {
            assert_eq!(on(&mut pace, &mut now, true, (99.0, 100.0)), None);
        }
        // Each starts afresh, then moves again.
        for (down, place) in [
            (true, (98.0, 100.0)),
            (true, (98.0, 200.0)),
            (false, (98.0, 200.0)),
        ] {
            assert_eq!(on(&mut pace, &mut now, down, place), Some(0.0));
            let by = if down { 10.0 } else { -10.0 };
            assert_eq!(on(&mut pace, &mut now, down, place), Some(by));
            assert_eq!(on(&mut pace, &mut now, down, place), None);
        }
    }

    #[test]
    fn a_step_gathered_or_kept_is_no_end() {
        let (mut pace, mut now) = (Pace::default(), Instant::now());
        let place = (5.0, 100.0);
        let mut slow = |pace: &mut Pace| {
            now += Duration::from_millis(10);
            pace.step(40.0, now, place)
        };
        let steps = [(); 4].map(|()| slow(&mut pace));
        assert_eq!(steps, [Some(0.0), Some(0.0), Some(0.0), Some(1.0)]);
        pace.keep(1.0);
        let steps = [(); 3].map(|()| slow(&mut pace));
        assert_eq!(steps, [Some(1.0), None, None], "kept, then an end");
    }

    #[test]
    fn farther_is_faster_both_ways_and_the_mark_rests() {
        assert_eq!(speed(0.0), 0.0);
        assert_eq!(speed(REST), 0.0);
        assert_eq!(speed(-REST), 0.0);
        let down = [20.0, 60.0, 200.0, 500.0].map(speed);
        assert!(down[0] > 0.0 && down.is_sorted_by(|a, b| a < b), "{down:?}");
        assert_eq!(speed(-200.0), -speed(200.0));
        // 12 pixels at 125%, a hair more in f32.
        let edge = 324.0_f32 / 1.25 - 309.0_f32 / 1.25;
        assert!(edge > REST);
        assert_eq!((speed(edge), speed(-edge)), (0.0, 0.0));
        assert!(speed(REST + 0.5) >= 1.0, "a pixel within a second");
    }
}
