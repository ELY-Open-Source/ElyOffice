use std::time::{Duration, Instant};

use std::{cell::Cell, ops::Not as _, rc::Rc};

use ely_gpui_component::{layout::resize_edge, motion, theme::ActiveTheme};
use gpui::{
    AnyView, App, AppContext as _, Axis, DragMoveEvent, ElementId, EmptyView,
    InteractiveElement as _, IntoElement, ParentElement, Pixels, RenderOnce,
    StatefulInteractiveElement as _, Styled, Window, div, px, rems,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Side {
    Left,
    Right,
}

/// Openness of a panel; mid-flight flips never jump.
#[derive(Clone, Copy, Debug)]
struct Slide {
    from: f32,
    to: f32,
    since: Instant,
}

impl Slide {
    fn new(open: bool, now: Instant) -> Self {
        let share = if open { 1.0 } else { 0.0 };
        Self {
            from: share,
            to: share,
            since: now,
        }
    }

    fn share(&self, now: Instant, length: Duration) -> f32 {
        let elapsed = now.saturating_duration_since(self.since).as_secs_f32();
        let t = (elapsed / length.as_secs_f32().max(f32::EPSILON)).min(1.0);
        self.from + (self.to - self.from) * motion::ease_in_out_cubic(t)
    }

    fn aim(&mut self, open: bool, now: Instant, length: Duration) {
        let to = if open { 1.0 } else { 0.0 };
        if to != self.to {
            *self = Self {
                from: self.share(now, length),
                to,
                since: now,
            };
        }
    }

    fn running(&self, now: Instant, length: Duration) -> bool {
        self.from != self.to && now.saturating_duration_since(self.since) < length
    }
}

/// The slide, kept view, last width, user's choice.
struct Slot {
    slide: Slide,
    view: Option<AnyView>,
    full: Pixels,
    chosen: bool,
}

/// A panel this frame: its view, width and open share.
pub(super) struct Drawn {
    view: AnyView,
    full: Pixels,
    share: f32,
    running: bool,
    open: bool,
}

impl Drawn {
    /// The room it takes now, closing or not.
    fn taken(&self) -> Pixels {
        self.full * self.share
    }
}

fn panel_id(side: Side) -> ElementId {
    match side {
        Side::Left => "left-panel".into(),
        Side::Right => "right-panel".into(),
    }
}

/// Moves `side` toward `view`; only a `chosen` flip slides.
pub(super) fn slide(
    side: Side,
    view: Option<AnyView>,
    width: Pixels,
    squeezed: bool,
    chosen: bool,
    window: &mut Window,
    cx: &mut App,
) -> Option<Drawn> {
    let open = view.is_some();
    let length = motion::duration(motion::BASE, cx);
    let now = Instant::now();
    let slot = window.use_keyed_state(panel_id(side), cx, |_, _| Slot {
        slide: Slide::new(open, now),
        view: None,
        full: width,
        chosen,
    });
    slot.update(cx, |slot, _| {
        // Its room went: it may not slide over the content.
        if squeezed {
            *slot = Slot {
                slide: Slide::new(false, now),
                view: None,
                full: width,
                chosen,
            };
        }
        if slot.chosen != chosen {
            slot.slide.aim(open, now, length);
        } else if slot.slide.to != f32::from(u8::from(open)) {
            // Content came or went: no user asked, no motion.
            slot.slide = Slide::new(open, now);
        }
        slot.chosen = chosen;
        if open {
            (slot.view, slot.full) = (view, width);
        }
        let (share, running) = (
            slot.slide.share(now, length),
            slot.slide.running(now, length),
        );
        if !open && !running {
            slot.view = None;
        }
        slot.view.clone().map(|view| Drawn {
            view,
            full: slot.full,
            share,
            running,
            open,
        })
    })
}

/// What `side` needs beside the content now.
fn need(side: Side, drawn: &Option<Drawn>, rem: Pixels) -> Pixels {
    drawn.as_ref().map_or(px(0.0), |drawn| match drawn.open {
        true => least(side, rem).min(drawn.full),
        false => drawn.taken(),
    })
}

/// Closes `side` at once, its slide dropped.
fn shut(side: Side, drawn: &mut Option<Drawn>, window: &mut Window, cx: &mut App) {
    let slot = window.use_keyed_state(panel_id(side), cx, |_, _| Slot {
        slide: Slide::new(false, Instant::now()),
        view: None,
        full: px(0.0),
        chosen: false,
    });
    slot.update(cx, |slot, _| {
        (slot.slide, slot.view) = (Slide::new(false, Instant::now()), None)
    });
    *drawn = None;
}

/// An open panel grows into what a closing one frees.
fn wait(open: &mut Option<Drawn>, other: &Option<Drawn>, spare: Pixels) {
    let closing = other.as_ref().filter(|other| !other.open);
    if let (Some(open), Some(closing)) = (open.as_mut().filter(|open| open.open), closing) {
        open.full = open.full.min((spare - closing.taken()).max(px(0.0)));
    }
}

/// Fits this frame's panels beside the content; keeps drawn widths.
pub(super) fn budget(
    left: &mut Option<Drawn>,
    right: &mut Option<Drawn>,
    window: &mut Window,
    cx: &mut App,
) {
    let rem = window.rem_size();
    let spare = window.viewport_size().width - px(CONTENT_LEAST);
    // A closing panel that no longer fits goes, right first.
    if right.as_ref().is_some_and(|drawn| !drawn.open)
        && need(Side::Right, right, rem) + need(Side::Left, left, rem) > spare
    {
        shut(Side::Right, right, window, cx);
    }
    if left.as_ref().is_some_and(|drawn| !drawn.open)
        && need(Side::Left, left, rem) + need(Side::Right, right, rem) > spare
    {
        shut(Side::Left, left, window, cx);
    }
    wait(left, right, spare);
    wait(right, left, spare);
    for (side, drawn) in [(Side::Left, &*left), (Side::Right, &*right)] {
        if let Some(full) = drawn
            .as_ref()
            .filter(|drawn| drawn.open)
            .map(|drawn| drawn.full)
        {
            // A fold starts from the width drawn.
            let slot = window.use_keyed_state(panel_id(side), cx, |_, _| Slot {
                slide: Slide::new(true, Instant::now()),
                view: None,
                full,
                chosen: true,
            });
            slot.update(cx, |slot, _| slot.full = full);
        }
    }
}

/// A sliding side column; nothing drawn, no room.
#[derive(IntoElement)]
pub(super) struct SidePanel {
    side: Side,
    drawn: Option<Drawn>,
}

impl SidePanel {
    pub(super) fn new(side: Side, drawn: Option<Drawn>) -> Self {
        Self { side, drawn }
    }
}

impl RenderOnce for SidePanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Some(Drawn {
            view,
            full,
            share,
            running,
            ..
        }) = self.drawn
        else {
            return div().into_any_element();
        };
        if running {
            window.request_animation_frame();
        }
        let id = panel_id(self.side);
        let shown = full * share;
        let theme = cx.theme();
        let inner = div()
            .w(full)
            .h_full()
            .flex_none()
            .border_color(theme.colors.border);
        // A left panel's bars keep clear of the grip.
        let inner = match self.side {
            Side::Left => inner
                .border_r_1()
                .pr(theme.handle_hit().to_pixels(window.rem_size()))
                .ml(shown - full)
                .child(view),
            Side::Right => inner
                .border_l_1()
                .flex()
                .flex_col()
                .child(super::edge::bar(cx))
                .child(div().flex_1().min_h_0().child(view)),
        };
        let side = self.side;
        // The inner edge drags the width.
        let grip = resize_edge((id.clone(), "edge"), Axis::Horizontal, cx)
            .debug_selector(move || match side {
                Side::Left => "left-panel-edge".into(),
                Side::Right => "right-panel-edge".into(),
            })
            .absolute()
            .top_0()
            .bottom_0()
            .on_drag(
                Grab {
                    side: self.side,
                    start: full,
                    anchor: Rc::new(Cell::new(None)),
                },
                |_, _, _, cx| cx.new(|_| EmptyView),
            );
        let grip = match self.side {
            Side::Left => grip.right_0().justify_end(),
            Side::Right => grip.left_0().justify_start(),
        };
        div()
            .id(id)
            .relative()
            .flex_none()
            .h_full()
            .w(shown)
            .overflow_hidden()
            .bg(theme.colors.bg)
            .on_drag_move(move |event: &DragMoveEvent<Grab>, window, cx| {
                let grab = event.drag(cx);
                if grab.side != side {
                    return;
                }
                let at = event.event.position.x;
                let anchor = grab.anchor.get().unwrap_or_else(|| {
                    grab.anchor.set(Some(at));
                    at
                });
                let moved = if side == Side::Left {
                    at - anchor
                } else {
                    anchor - at
                };
                let wanted = clamp(side, grab.start + moved, window);
                crate::settings::panels::set_width(side == Side::Left, wanted, cx);
                window.refresh();
            })
            .child(inner)
            .children(running.not().then_some(grip))
            .into_any_element()
    }
}

/// A drag on a panel's edge, from the pressed width.
struct Grab {
    side: Side,
    start: Pixels,
    anchor: Rc<Cell<Option<Pixels>>>,
}

/// Defaults leave the page most of the window.
fn default_width(side: Side, rem: Pixels) -> Pixels {
    match side {
        Side::Left => rems(220.0 / 16.0).to_pixels(rem),
        // A name column and an editor beside it.
        Side::Right => rems(320.0 / 16.0).to_pixels(rem),
    }
}

/// The user's width, else the default, within bounds.
pub(super) fn fitted(side: Side, window: &Window, cx: &App) -> Pixels {
    let chosen = crate::settings::panels::width(side == Side::Left, cx);
    clamp(
        side,
        chosen.unwrap_or(default_width(side, window.rem_size())),
        window,
    )
}

/// The narrowest a panel works: a list, or properties.
fn least(side: Side, rem: Pixels) -> Pixels {
    match side {
        Side::Left => rems(160.0 / 16.0).to_pixels(rem),
        Side::Right => rems(280.0 / 16.0).to_pixels(rem),
    }
}

/// At least its least, under half the window.
fn clamp(side: Side, wanted: Pixels, window: &Window) -> Pixels {
    let floor = least(side, window.rem_size());
    let most = (window.viewport_size().width * 0.45).max(floor);
    wanted.clamp(floor, most)
}

/// The content keeps this much; panels give way first.
const CONTENT_LEAST: f32 = 360.0;

/// Shown widths: shrink both, then hide right, then left.
pub(super) fn room(
    window: Pixels,
    rem: Pixels,
    left: Option<Pixels>,
    right: Option<Pixels>,
) -> (Option<Pixels>, Option<Pixels>) {
    let spare = window - px(CONTENT_LEAST);
    if let (Some(l), Some(r)) = (left, right) {
        let r = r.min((spare - l).max(least(Side::Right, rem)));
        let l = l.min((spare - r).max(least(Side::Left, rem)));
        if l + r <= spare {
            return (Some(l), Some(r));
        }
        return (
            alone(Side::Left, l.max(left.unwrap_or(l)), spare, rem),
            None,
        );
    }
    (
        left.and_then(|l| alone(Side::Left, l, spare, rem)),
        right.and_then(|r| alone(Side::Right, r, spare, rem)),
    )
}

/// One panel in `spare`, if its least fits.
fn alone(side: Side, wanted: Pixels, spare: Pixels, rem: Pixels) -> Option<Pixels> {
    let shown = wanted.min(spare);
    (shown >= least(side, rem)).then_some(shown)
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use gpui::px;

    use super::{Slide, room};

    const LENGTH: Duration = Duration::from_millis(200);

    fn after(start: Instant, millis: u64) -> Instant {
        start + Duration::from_millis(millis)
    }

    #[test]
    fn a_panel_starts_where_it_is_aimed_and_stays() {
        let t0 = Instant::now();

        assert_eq!(Slide::new(true, t0).share(after(t0, 5000), LENGTH), 1.0);
        assert_eq!(Slide::new(false, t0).share(after(t0, 5000), LENGTH), 0.0);
        assert!(!Slide::new(true, t0).running(t0, LENGTH));
    }

    #[test]
    fn opening_rises_without_stepping_back_and_ends_at_one() {
        let t0 = Instant::now();
        let mut slide = Slide::new(false, t0);
        slide.aim(true, t0, LENGTH);

        let shares: Vec<f32> = (0..=20)
            .map(|i| slide.share(after(t0, i * 10), LENGTH))
            .collect();
        assert_eq!(shares[0], 0.0);
        assert_eq!(shares[20], 1.0);
        assert!(
            shares.windows(2).all(|pair| pair[1] >= pair[0]),
            "{shares:?}"
        );
        assert!(slide.running(after(t0, 100), LENGTH));
        assert!(!slide.running(after(t0, 200), LENGTH));
        assert_eq!(slide.share(after(t0, 900), LENGTH), 1.0);
    }

    #[test]
    fn flipping_the_aim_mid_flight_continues_from_where_it_was() {
        let t0 = Instant::now();
        let mut slide = Slide::new(false, t0);
        slide.aim(true, t0, LENGTH);
        let mid = after(t0, 80);
        let before = slide.share(mid, LENGTH);
        assert!(before > 0.0 && before < 1.0);

        slide.aim(false, mid, LENGTH);

        assert_eq!(slide.share(mid, LENGTH), before);
        assert!(slide.share(after(mid, 40), LENGTH) < before);
        assert_eq!(slide.share(after(mid, 400), LENGTH), 0.0);
    }

    #[test]
    fn aiming_again_at_the_same_target_does_not_restart() {
        let t0 = Instant::now();
        let mut slide = Slide::new(false, t0);
        slide.aim(true, t0, LENGTH);
        let at = after(t0, 120);
        let share = slide.share(at, LENGTH);

        slide.aim(true, at, LENGTH);

        assert_eq!(slide.share(at, LENGTH), share);
        assert_eq!(slide.share(after(t0, 200), LENGTH), 1.0);
    }

    #[test]
    fn reduced_motion_settles_in_a_millisecond() {
        let t0 = Instant::now();
        let mut slide = Slide::new(false, t0);
        slide.aim(true, t0, Duration::from_millis(1));

        assert_eq!(slide.share(after(t0, 1), Duration::from_millis(1)), 1.0);
        assert!(!slide.running(after(t0, 1), Duration::from_millis(1)));
    }

    #[test]
    fn panels_give_way_so_the_content_keeps_its_room() {
        let (left, right) = (Some(px(220.0)), Some(px(320.0)));
        let rem = px(16.0);
        assert_eq!(
            room(px(1100.0), rem, left, right),
            (left, right),
            "wide: as chosen"
        );
        // 800 leaves 440: both shrink to their least.
        assert_eq!(
            room(px(800.0), rem, left, right),
            (Some(px(160.0)), Some(px(280.0)))
        );
        // 640 leaves 280: the right goes, the left stays.
        assert_eq!(room(px(640.0), rem, left, right), (left, None));
        // A wider left alone shrinks to the spare room.
        assert_eq!(
            room(px(640.0), rem, Some(px(400.0)), None),
            (Some(px(280.0)), None)
        );
        // Too narrow for even the least: hidden.
        assert_eq!(room(px(500.0), rem, left, None), (None, None));
        assert_eq!(room(px(640.0), rem, None, right), (None, Some(px(280.0))));
        // Scaled text widens panel defaults and floors together.
        let scaled = px(24.0);
        assert_eq!(super::default_width(super::Side::Left, scaled), px(330.0));
        assert_eq!(super::default_width(super::Side::Right, scaled), px(480.0));
        assert_eq!(
            room(px(1400.0), scaled, Some(px(330.0)), Some(px(480.0))),
            (Some(px(330.0)), Some(px(480.0)))
        );
    }
}
