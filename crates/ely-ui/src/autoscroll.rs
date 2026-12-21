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
    /// The last step; None while at rest.
    last: Option<Instant>,
    /// Part of a pixel not yet moved.
    rest: f32,
    /// The click that ends it is down.
    pressed: bool,
    _ends: [Subscription; 2],
}

/// Pixels a second, `away` pixels below the mark.
fn speed(away: f32) -> f32 {
    let past = (away.abs() - REST).max(0.0);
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
            last: None,
            rest: 0.0,
            pressed: false,
            _ends: [keys, switched],
        }
    }

    /// Whole pixels to go down by `now`; None at rest.
    pub fn step(&mut self, now: Instant) -> Option<f32> {
        let speed = speed(f32::from(self.at.y - self.from.y));
        if speed == 0.0 || self.pressed {
            self.stand();
            return None;
        }
        let since = self
            .last
            .map_or(Duration::ZERO, |last| now.saturating_duration_since(last));
        self.last = Some(now);
        self.rest += speed * since.min(LONGEST).as_secs_f32();
        let whole = self.rest.trunc();
        self.rest -= whole;
        Some(whole)
    }

    /// Nothing moves: the next step starts afresh.
    pub fn stand(&mut self) {
        (self.last, self.rest) = (None, 0.0);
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
    use super::{REST, speed};

    #[test]
    fn farther_is_faster_both_ways_and_the_mark_rests() {
        assert_eq!(speed(0.0), 0.0);
        assert_eq!(speed(REST), 0.0);
        assert_eq!(speed(-REST), 0.0);
        let down = [20.0, 60.0, 200.0, 500.0].map(speed);
        assert!(down[0] > 0.0 && down.is_sorted_by(|a, b| a < b), "{down:?}");
        assert_eq!(speed(-200.0), -speed(200.0));
    }
}
