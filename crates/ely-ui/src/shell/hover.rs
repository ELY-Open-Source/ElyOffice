//! Right panel toggle bar and right-edge hover reveal.

use std::time::{Duration, Instant};

use ely_gpui_component::{
    buttons::{ButtonVariant, IconButton},
    motion,
    primitives::IconName,
    primitives::FocusRing as _,
    theme::{ActiveTheme as _, ControlSize},
};
use gpui::{
    AnyElement, AnyView, App, Bounds, DispatchPhase, Entity, FocusHandle, InteractiveElement as _,
    IntoElement, MouseButton, MouseExitEvent, ParentElement as _, Pixels, Point, Role,
    StatefulInteractiveElement as _, Styled as _, Window, canvas, div, px,
};

use super::panel::Slide;

/// Delay before a hovered right panel folds away.
const LEAVE_DELAY: Duration = Duration::from_millis(260);
/// Width of the right-edge hover trigger strip.
const HOTSPOT: f32 = 12.0;

/// Hover-peek state for a hidden right tools panel.
pub(super) struct Peek {
    active: bool,
    open: bool,
    hovered: bool,
    /// Where the pointer left; moves replayed there are stale.
    outside: Option<Point<Pixels>>,
    left_at: Option<Instant>,
    generation: u64,
    width: Pixels,
    bounds: Bounds<Pixels>,
    slide: Slide,
    focus: FocusHandle,
}

impl Peek {
    fn new(cx: &mut App) -> Self {
        Self {
            active: false,
            open: false,
            hovered: false,
            outside: None,
            left_at: None,
            generation: 0,
            width: px(320.0),
            bounds: Bounds::default(),
            slide: Slide::new(false, Instant::now()),
            focus: cx.focus_handle(),
        }
    }

    fn contains(&self, pos: Point<Pixels>) -> bool {
        if self.outside.is_some() || self.bounds.size.height <= px(0.0) {
            return false;
        }
        let span = if self.open { self.width } else { px(HOTSPOT) };
        let left = self.bounds.right() - span;
        pos.x >= left && pos.x <= self.bounds.right() && pos.y >= self.bounds.top() && pos.y <= self.bounds.bottom()
    }
}

/// Right panel header bar with hide or pin button.
pub(super) fn bar(pinned: bool, cx: &App) -> AnyElement {
    let colors = &cx.theme().colors;
    let (id, icon, tip) = match pinned {
        true => ("right-panel-hide", IconName::PinOff, crate::i18n::text(cx, "panel.right.hide", &[])),
        false => ("right-panel-pin", IconName::Pin, crate::i18n::text(cx, "panel.right.pin", &[])),
    };
    let toggle = IconButton::new(id, icon)
        .size(ControlSize::Sm)
        .variant(ButtonVariant::Ghost)
        .tooltip(tip)
        .on_click(move |_, window, cx| {
            crate::settings::panels::show(false, !pinned, cx);
            window.refresh();
        });
    div()
        .h(px(28.0))
        .px_2()
        .flex_none()
        .flex()
        .items_center()
        .border_b_1()
        .border_color(colors.border)
        .child(div().debug_selector(move || id.into()).child(toggle))
        .into_any_element()
}

/// Aims the slide; reduced motion lands at once.
fn aim(peek: &mut Peek, open: bool, cx: &App) {
    let now = Instant::now();
    match cx.theme().reduced_motion {
        true if peek.slide.to != f32::from(u8::from(open)) => peek.slide = Slide::new(open, now),
        true => {}
        false => peek.slide.aim(open, now, motion::duration(motion::BASE, cx)),
    }
}

/// Tracks pointer position across the content row.
pub(super) fn track(state: &Entity<Peek>, pos: Point<Pixels>, window: &mut Window, cx: &mut App) {
    match state.read(cx).outside {
        Some(left) if left == pos => return,
        Some(_) => state.update(cx, |peek, _| peek.outside = None),
        None => {}
    }
    let inside = state.read(cx).active && state.read(cx).contains(pos);
    if inside {
        let changed = state.update(cx, |peek, cx| {
            let need = !peek.open || !peek.hovered;
            peek.hovered = true;
            peek.left_at = None;
            if need {
                peek.open = true;
                peek.generation += 1;
                aim(peek, true, cx);
            }
            need
        });
        if changed {
            window.refresh();
        }
    } else if state.read(cx).hovered {
        schedule_leave(state, window, cx);
    }
}

fn schedule_leave(state: &Entity<Peek>, window: &mut Window, cx: &mut App) {
    let turn = state.update(cx, |peek, _| {
        peek.hovered = false;
        peek.left_at = Some(Instant::now());
        peek.generation += 1;
        peek.generation
    });
    let delayed = state.clone();
    window
        .spawn(cx, async move |cx| {
            cx.background_executor().timer(LEAVE_DELAY).await;
            let _ = cx.update(|window, cx| {
                let mouse = window.mouse_position();
                let hide = delayed.update(cx, |peek, cx| {
                    if peek.generation != turn || peek.hovered || peek.contains(mouse) || peek.focus.contains_focused(window, cx) {
                        return false;
                    }
                    peek.open = false;
                    aim(peek, false, cx);
                    true
                });
                if hide {
                    window.refresh();
                }
            });
        })
        .detach();
}

/// Right-edge hover trigger and floating drawer when hidden.
pub(super) fn right_layer(
    view: Option<AnyView>,
    (width, pinned): (Pixels, bool),
    window: &mut Window,
    cx: &mut App,
) -> (Entity<Peek>, Option<AnyElement>) {
    let state = window.use_keyed_state("right-panel-hover", cx, |_, cx| Peek::new(cx));
    let Some(view) = view else {
        state.update(cx, |peek, _| {
            peek.active = false;
            if peek.open || peek.hovered {
                peek.open = false;
                peek.hovered = false;
                peek.left_at = None;
                peek.generation += 1;
                peek.slide = Slide::new(false, Instant::now());
            }
        });
        return (state, None);
    };
    let now = Instant::now();
    let length = motion::duration(motion::BASE, cx);
    let (open, share, running, focus) = state.update(cx, |peek, cx| {
        peek.active = true;
        peek.width = width;
        if peek.open
            && !peek.hovered
            && !peek.focus.contains_focused(window, cx)
            && peek.slide.to > 0.0
            && !peek.slide.running(now, length)
            && peek.left_at.is_some_and(|at| now.saturating_duration_since(at) >= LEAVE_DELAY)
        {
            peek.open = false;
        }
        aim(peek, peek.open, cx);
        (peek.open, peek.slide.share(now, length), peek.slide.running(now, length), peek.focus.clone())
    });
    if running {
        window.request_animation_frame();
    }
    let showing = open || share > 0.0;
    let shown = (width * share).max(px(HOTSPOT));
    let colors = &cx.theme().colors;
    let (measure, exits) = (state.clone(), state.clone());
    let (click_state, key_state) = (state.clone(), state.clone());
    let bounds_probe = canvas(
        move |bounds, _, cx| {
            measure.update(cx, |peek, _| peek.bounds = bounds);
        },
        move |_, _, window, _| {
            window.on_mouse_event(move |_: &MouseExitEvent, phase, window, cx| {
                if phase == DispatchPhase::Bubble {
                    left_window(&exits, window, cx);
                }
            });
        },
    )
    .absolute()
    .size_full();
    // Its own column, so the scrollbar stays reachable.
    let mut zone = div()
        .id("right-panel-hover-zone")
        .relative()
        .flex_none()
        .w(px(HOTSPOT))
        .h_full()
        .child(bounds_probe)
        .on_hover(hovered(&state));
    if !showing {
        let pin = crate::i18n::text(cx, "panel.right.pin", &[]);
        zone = zone
            .debug_selector(|| "right-panel-hotspot".into())
            .role(Role::Button)
            .aria_label(pin)
            .tab_index(0)
            .focus_ring(cx)
            .group("right-hotspot")
            .flex()
            .items_center()
            .justify_end()
            .pr(px(3.0))
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                click_state.update(cx, |peek, cx| {
                    peek.open = true;
                    peek.hovered = true;
                    peek.left_at = None;
                    peek.generation += 1;
                    aim(peek, true, cx);
                });
                window.refresh();
            })
            // Keys pin it; a drawer needs a pointer to stay.
            .on_click(move |event, window, cx| {
                if event.is_keyboard() && key_state.read(cx).active {
                    crate::settings::panels::show(false, true, cx);
                    window.refresh();
                }
            })
            .child(
                div()
                    .w(px(3.0))
                    .h(px(48.0))
                    .rounded_full()
                    .bg(colors.border)
                    .group_hover("right-hotspot", |style| style.bg(colors.accent)),
            );
    } else {
        let drawer = div()
            .id("right-panel-drawer")
            .debug_selector(|| "right-panel-peek".into())
            .absolute()
            .top_0()
            .bottom_0()
            .right_0()
            .w(shown)
            .overflow_hidden()
            .occlude()
            .block_mouse_except_scroll()
            .track_focus(&focus)
            .on_hover(hovered(&state))
            .bg(colors.bg)
            .shadow_lg()
            .child(
                div()
                    .w(width)
                    .h_full()
                    .flex()
                    .flex_col()
                    .border_l_1()
                    .border_color(colors.border)
                    .child(bar(pinned, cx))
                    .child(div().flex_1().min_h_0().child(view)),
            );
        zone = zone.child(drawer);
    }
    (state, Some(zone.into_any_element()))
}

/// The pointer left the window: an open drawer folds.
fn left_window(state: &Entity<Peek>, window: &mut Window, cx: &mut App) {
    let at = window.mouse_position();
    let open = state.update(cx, |peek, _| {
        peek.outside = Some(at);
        peek.open
    });
    if open {
        schedule_leave(state, window, cx);
    }
}

/// Opens on entry; leaves once the pointer is out.
fn hovered(state: &Entity<Peek>) -> impl Fn(&bool, &mut Window, &mut App) + 'static {
    let state = state.clone();
    move |&entered, window, cx| {
        if entered {
            track(&state, window.mouse_position(), window, cx);
        } else if !state.read(cx).contains(window.mouse_position()) {
            schedule_leave(&state, window, cx);
        }
    }
}
