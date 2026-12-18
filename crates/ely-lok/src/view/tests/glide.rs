//! Wheel notches glide; every other scroll ends a glide (#253).

use std::time::Duration;

use ely_gpui_component::{layout::ScrollModel as _, theme::Theme};
use gpui::{ScrollDelta, ScrollEvent, TestAppContext};

use super::reveal::long_view;
use super::*;

/// A notch's whole glide, as `motion::BASE` sets it.
const GLIDE: Duration = Duration::from_millis(200);

/// A wheel event at view pixels `at`.
fn wheel(origin: Point<Pixels>, at: (f32, f32), delta: ScrollDelta) -> ScrollEvent {
    ScrollEvent {
        position: origin + point(px(at.0), px(at.1)),
        delta,
        ..Default::default()
    }
}

/// `lines` of one notch down; negative scrolls down.
fn lines(y: f32) -> ScrollDelta {
    ScrollDelta::Lines(point(0.0, y))
}

/// A long document, its theme loaded, motion on.
fn moving(cx: &mut TestAppContext, install: &std::path::Path) -> Entity<LokView> {
    cx.update(ely_gpui_component::init_for_tests);
    cx.update(|app| Theme::update(app, |theme| theme.reduced_motion = false));
    long_view(cx, install).0
}

/// Notches at the view's middle.
fn notch(cx: &TestAppContext, view: &Entity<LokView>, y: f32) {
    cx.update(|app| {
        view.update(app, |view, cx| {
            view.wheel_scroll(&wheel(view.origin, (400.0, 300.0), lines(y)), cx)
        })
    });
}

/// Lets `by` pass, then moves the glide on.
fn step(cx: &TestAppContext, view: &Entity<LokView>, by: Duration) -> bool {
    cx.executor().advance_clock(by);
    cx.update(|app| view.update(app, |view, _| view.glide_on()))
}

fn scroll(cx: &TestAppContext, view: &Entity<LokView>) -> (i32, i32) {
    cx.update(|app| view.read(app).scroll)
}

/// Where one notch down jumps to from `from`, motion reduced.
fn jumped(cx: &TestAppContext, view: &Entity<LokView>, from: (i32, i32), y: f32) -> (i32, i32) {
    cx.update(|app| Theme::update(app, |theme| theme.reduced_motion = true));
    notch(cx, view, y);
    let to = scroll(cx, view);
    cx.update(|app| {
        Theme::update(app, |theme| theme.reduced_motion = false);
        view.update(app, |view, _| view.scroll = from);
    });
    to
}

#[test]
fn a_notch_glides_and_lands_where_the_jump_would() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let mut cx = TestAppContext::single();
    let view = moving(&mut cx, &install);
    let start = scroll(&cx, &view);
    let jump = jumped(&cx, &view, start, -3.0);
    assert!(jump.1 > start.1, "reduced motion jumps at once");
    assert!(cx.update(|app| view.read(app).glide.is_none()));
    notch(&cx, &view, -3.0);
    assert_eq!(scroll(&cx, &view), start, "a notch starts where it is");
    assert!(step(&cx, &view, GLIDE / 2), "half way, still going");
    let mid = scroll(&cx, &view).1;
    assert!(
        mid > (start.1 + jump.1) / 2 && mid < jump.1,
        "eased out: past half way by half time: {mid}"
    );
    assert!(!step(&cx, &view, GLIDE / 2), "done in its time");
    assert_eq!(scroll(&cx, &view), jump, "where the jump lands");
    assert!(!step(&cx, &view, GLIDE), "idle: nothing more");
    // The top stops a glide up at once, without bouncing.
    cx.update(|app| view.update(app, |view, _| view.scroll = (0, 0)));
    notch(&cx, &view, 3.0);
    assert!(!step(&cx, &view, GLIDE / 4), "the top stops it");
    assert_eq!(scroll(&cx, &view), (0, 0));
}

#[test]
fn quick_notches_add_up_and_a_reverse_takes_back() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let mut cx = TestAppContext::single();
    let view = moving(&mut cx, &install);
    let start = scroll(&cx, &view);
    let one = jumped(&cx, &view, start, -3.0).1 - start.1;
    notch(&cx, &view, -3.0);
    step(&cx, &view, GLIDE / 4);
    notch(&cx, &view, -3.0);
    assert!(step(&cx, &view, GLIDE / 2), "the second notch restarts it");
    assert!(!step(&cx, &view, GLIDE / 2));
    assert_eq!(scroll(&cx, &view).1, start.1 + 2 * one, "two notches");
    let here = scroll(&cx, &view);
    notch(&cx, &view, -3.0);
    step(&cx, &view, GLIDE / 4);
    notch(&cx, &view, 3.0);
    let turned = scroll(&cx, &view).1;
    assert!(turned > here.1, "it had moved on");
    step(&cx, &view, GLIDE / 2);
    assert!(scroll(&cx, &view).1 <= turned, "it heads back");
    assert!(!step(&cx, &view, GLIDE));
    assert_eq!(scroll(&cx, &view), here, "the reverse takes it back");
}

#[test]
fn a_touchpad_scrolls_at_once_and_ends_a_glide() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let mut cx = TestAppContext::single();
    let view = moving(&mut cx, &install);
    notch(&cx, &view, -3.0);
    step(&cx, &view, GLIDE / 4);
    let before = scroll(&cx, &view);
    let pixels = ScrollDelta::Pixels(point(px(0.0), px(-30.0)));
    let moved = cx.update(|app| {
        view.update(app, |view, cx| {
            view.wheel_scroll(&wheel(view.origin, (400.0, 300.0), pixels), cx);
            (view.scroll, view.geom.twips_of(30.0), view.glide.is_none())
        })
    });
    assert_eq!(moved.0.1, before.1 + moved.1, "the pixels scroll at once");
    assert!(moved.2, "and end the glide");
    assert!(!step(&cx, &view, GLIDE));
    assert_eq!(scroll(&cx, &view), moved.0, "nothing glides on");
}

#[test]
fn the_scrollbar_show_and_zoom_end_a_glide() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let mut cx = TestAppContext::single();
    let view = moving(&mut cx, &install);
    notch(&cx, &view, -3.0);
    step(&cx, &view, GLIDE / 4);
    cx.update(|app| crate::view::scroll::Kept(view.clone()).set(gpui::Axis::Vertical, 0.5, app));
    let dragged = scroll(&cx, &view);
    assert!(!step(&cx, &view, GLIDE), "the bar ends it");
    assert_eq!(scroll(&cx, &view), dragged, "the thumb's place holds");
    notch(&cx, &view, -3.0);
    step(&cx, &view, GLIDE / 4);
    let shown = cx.update(|app| {
        view.update(app, |view, cx| {
            let (_, y) = view.print_of(view.scroll);
            view.show((0, y + 1000, 100, 100), cx);
            view.scroll
        })
    });
    assert!(!step(&cx, &view, GLIDE), "a cursor shown ends it");
    assert_eq!(scroll(&cx, &view), shown);
    notch(&cx, &view, -3.0);
    step(&cx, &view, GLIDE / 4);
    let ctrl = gpui::ScrollEvent {
        modifiers: cx.update(|app| gpui::Modifiers::secondary_key(app)),
        ..wheel(Point::default(), (400.0, 300.0), lines(3.0))
    };
    let zoomed = cx.update(|app| {
        view.update(app, |view, cx| {
            let zoom = view.zoom();
            assert!(view.wheel_zoom(&ctrl, cx), "a Ctrl notch zooms");
            assert!(view.zoom() > zoom, "a step in, at once");
            view.scroll
        })
    });
    assert!(!step(&cx, &view, GLIDE), "a zoom ends it");
    assert_eq!(scroll(&cx, &view), zoomed);
    notch(&cx, &view, -3.0);
    cx.update(|app| view.update(app, |view, _| view.hide()));
    assert!(!step(&cx, &view, GLIDE), "hiding ends it");
}

/// A sheet split down the middle, its cursor reported.
fn split_sheet(cx: &TestAppContext, install: &std::path::Path) -> Entity<LokView> {
    cx.update(ely_gpui_component::init_for_tests);
    cx.update(|app| Theme::update(app, |theme| theme.reduced_motion = false));
    let (view, _) =
        cx.update(|app| live_view_of(app, install, "book.fods", crate::client::tests::input::FODS));
    // The kernel's own cell cursor, so no report moves it.
    let reported = || cx.update(|app| view.read(app).cell.cursor.is_some());
    assert!(until(cx, reported), "the cell cursor is reported");
    cx.update(|app| {
        view.update(app, |view, cx| {
            let sizes = r#"{"columns":{"sizes":"1280:999","hidden":"0:999"},"rows":{"sizes":"256:1999","hidden":"0:1999"}}"#;
            let geometry = crate::sheet::geometry(sizes).expect("the sizes parse");
            view.set_geometry(geometry, cx);
            view.viewport = (800.0, 600.0);
            view.toggle_split(cx);
        })
    });
    view
}

#[test]
fn a_split_pane_glides_alone_and_its_edge_stops_one_axis() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let cx = TestAppContext::single();
    let view = split_sheet(&cx, &install);
    let (start, top) = cx.update(|app| {
        view.update(app, |view, cx| {
            // Left is past the first pane's edge; down is not.
            let diagonal = ScrollDelta::Lines(point(1.0, -3.0));
            view.wheel_scroll(&wheel(view.origin, (10.0, 10.0), diagonal), cx);
            (view.scroll, view.split.expect("split").first)
        })
    });
    assert_eq!(top.0, 0, "the top pane starts at its left edge");
    let first = |cx: &TestAppContext| cx.update(|app| view.read(app).split.expect("split").first);
    assert!(step(&cx, &view, GLIDE / 2));
    assert!(first(&cx).1 > top.1, "the top pane moves");
    assert_eq!(scroll(&cx, &view), start, "the lower stays");
    assert!(!step(&cx, &view, GLIDE / 2));
    let notched = cx.update(|app| view.read(app).geom.twips_of(120.0));
    assert_eq!(first(&cx), (0, top.1 + notched), "a whole notch down");
    assert_eq!(scroll(&cx, &view), start);
}

#[test]
fn a_part_switch_ends_a_glide() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let cx = TestAppContext::single();
    let view = split_sheet(&cx, &install);
    let before = cx.update(|app| {
        view.update(app, |view, cx| {
            view.wheel_scroll(&wheel(view.origin, (400.0, 400.0), lines(-3.0)), cx);
            assert!(view.glide.is_some(), "the notch glides");
            view.show_part(0);
            view.scroll
        })
    });
    assert!(!step(&cx, &view, GLIDE / 2), "the switch ended it");
    assert_eq!(scroll(&cx, &view), before, "the sheet stays put");
}

/// The view at 800 by 600.
struct Framed(Entity<LokView>);

impl gpui::Render for Framed {
    fn render(
        &mut self,
        _: &mut gpui::Window,
        _: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        use gpui::{ParentElement, Styled};
        gpui::div().w(px(800.0)).h(px(600.0)).child(self.0.clone())
    }
}

#[test]
fn frames_come_while_gliding_and_stop_when_idle() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let mut cx = TestAppContext::single();
    let view = moving(&mut cx, &install);
    let start = scroll(&cx, &view);
    let jump = jumped(&cx, &view, start, -3.0);
    let (_, vcx) = cx.add_window_view(|_, _| Framed(view.clone()));
    vcx.run_until_parked();
    let next = |vcx: &mut gpui::VisualTestContext| {
        vcx.update(|window, app| window.simulate_next_frame(app))
    };
    assert_eq!(next(vcx), 0, "an idle view asks no frame");
    vcx.update(|_, app| {
        view.update(app, |view, cx| {
            view.wheel_scroll(&wheel(view.origin, (400.0, 300.0), lines(-3.0)), cx)
        })
    });
    let mut frames = 0;
    while frames < 100 {
        vcx.executor().advance_clock(Duration::from_millis(16));
        if next(vcx) == 0 {
            break;
        }
        frames += 1;
    }
    assert!((5..=20).contains(&frames), "a frame a step: {frames}");
    assert_eq!(vcx.update(|_, app| view.read(app).scroll), jump);
    assert_eq!(next(vcx), 0, "landed, it asks no more");
}

#[test]
fn a_glide_draws_each_step_with_its_tiles() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let cx = TestAppContext::single();
    cx.update(ely_gpui_component::init_for_tests);
    cx.update(|app| Theme::update(app, |theme| theme.reduced_motion = false));
    let (view, bounds) = long_view(&cx, &install);
    // The scroll each frame drew, and its tiles.
    let drawn = |cx: &TestAppContext| {
        cx.update(|app| {
            view.update(app, |view, _| {
                let tiles = view.prepare(bounds).tiles.len();
                (view.drawn().0.1, view.scroll.1, tiles)
            })
        })
    };
    let (before, ..) = drawn(&cx);
    notch(&cx, &view, -3.0);
    let mut seen = Vec::new();
    while step(&cx, &view, Duration::from_millis(40)) {
        seen.push(drawn(&cx));
    }
    seen.push(drawn(&cx));
    let shown: Vec<_> = seen
        .iter()
        .map(|&(drawn, scroll, _)| (drawn, scroll))
        .collect();
    assert!(
        shown.iter().all(|(drawn, scroll)| drawn == scroll),
        "each step shows: {shown:?}"
    );
    assert!(
        shown.windows(2).all(|pair| pair[1].0 >= pair[0].0),
        "{shown:?}"
    );
    assert!(
        shown[0].0 > before,
        "the first step already moves: {shown:?}"
    );
    assert!(
        seen.iter().all(|&(.., tiles)| tiles > 0),
        "tiles show all along"
    );
}

#[test]
fn a_reverse_before_the_top_lands_where_jumps_would() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let mut cx = TestAppContext::single();
    let view = moving(&mut cx, &install);
    let from = cx.update(|app| (0, view.read(app).geom.twips_of(100.0)));
    cx.update(|app| {
        Theme::update(app, |theme| theme.reduced_motion = true);
        view.update(app, |view, _| view.scroll = from);
    });
    notch(&cx, &view, 3.0);
    notch(&cx, &view, -3.0);
    let jumps = scroll(&cx, &view);
    cx.update(|app| {
        Theme::update(app, |theme| theme.reduced_motion = false);
        view.update(app, |view, _| view.scroll = from);
    });
    notch(&cx, &view, 3.0);
    assert!(step(&cx, &view, GLIDE / 4), "not yet at the top");
    notch(&cx, &view, -3.0);
    while step(&cx, &view, GLIDE / 4) {}
    assert_eq!(scroll(&cx, &view), jumps, "from the top, a notch down");
}

#[test]
fn a_notch_past_one_edge_still_glides_the_other_way() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let mut cx = TestAppContext::single();
    let view = moving(&mut cx, &install);
    let start = scroll(&cx, &view);
    assert_eq!(start.0, 0, "at the left edge");
    let diagonal = ScrollDelta::Lines(point(1.0, -3.0));
    let event = |cx: &TestAppContext| {
        cx.update(|app| {
            view.update(app, |view, cx| {
                view.wheel_scroll(&wheel(view.origin, (400.0, 300.0), diagonal), cx)
            })
        })
    };
    cx.update(|app| Theme::update(app, |theme| theme.reduced_motion = true));
    event(&cx);
    let jump = scroll(&cx, &view);
    cx.update(|app| {
        Theme::update(app, |theme| theme.reduced_motion = false);
        view.update(app, |view, _| view.scroll = start);
    });
    event(&cx);
    assert!(step(&cx, &view, GLIDE / 2), "down goes on");
    assert!(!step(&cx, &view, GLIDE / 2));
    assert_eq!(scroll(&cx, &view), jump, "the whole notch down");
}

#[test]
fn going_to_the_same_page_ends_a_glide() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let mut cx = TestAppContext::single();
    let view = moving(&mut cx, &install);
    let page = |cx: &TestAppContext| {
        cx.update(|app| {
            view.update(app, |view, cx| {
                view.show_page(1, cx);
                view.scroll
            })
        })
    };
    let top = page(&cx);
    notch(&cx, &view, -3.0);
    assert!(cx.update(|app| view.read(app).glide.is_some()), "it glides");
    assert_eq!(page(&cx), top, "the same place");
    assert!(!step(&cx, &view, GLIDE / 2), "going there ended it");
    assert_eq!(scroll(&cx, &view), top, "it stays at the page top");
    notch(&cx, &view, -3.0);
    step(&cx, &view, GLIDE / 4);
    let back = cx.update(|app| view.read(app).view_place());
    cx.update(|app| view.update(app, |view, cx| view.return_to(back, cx)));
    let held = scroll(&cx, &view);
    assert!(!step(&cx, &view, GLIDE), "Back ended it too");
    assert_eq!(scroll(&cx, &view), held);
}

#[test]
fn a_huge_notch_moves_one_screen_without_overflow() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let mut cx = TestAppContext::single();
    let view = moving(&mut cx, &install);
    let (most, screen) = cx.update(|app| {
        let view = view.read(app);
        (view.scroll_limits().0.1, view.geom.twips_of(600.0))
    });
    assert!(most > screen, "the document is longer than a screen");
    // Typing left the view at the end: restart at top.
    cx.update(|app| view.update(app, |view, _| view.scroll = (0, 0)));
    for reduced in [true, false] {
        cx.update(|app| Theme::update(app, |theme| theme.reduced_motion = reduced));
        for (y, end) in [(-f32::MAX, screen), (f32::MAX, 0), (-1e9, screen), (1e9, 0)] {
            notch(&cx, &view, y);
            while step(&cx, &view, GLIDE / 4) {}
            assert_eq!(scroll(&cx, &view).1, end, "{y} lines, reduced {reduced}");
        }
    }
    let pixels = ScrollDelta::Pixels(point(px(0.0), px(-f32::MAX)));
    cx.update(|app| {
        view.update(app, |view, cx| {
            view.wheel_scroll(&wheel(view.origin, (400.0, 300.0), pixels), cx)
        })
    });
    assert_eq!(scroll(&cx, &view).1, most, "huge pixels clamp to the end");
}

#[test]
fn fractional_lines_move_at_once() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let mut cx = TestAppContext::single();
    let view = moving(&mut cx, &install);
    notch(&cx, &view, -3.0);
    step(&cx, &view, GLIDE / 4);
    let (before, fine) = cx.update(|app| {
        let view = view.read(app);
        (view.scroll, view.geom.twips_of(20.0))
    });
    notch(&cx, &view, -0.5);
    assert_eq!(
        scroll(&cx, &view).1,
        before.1 + fine,
        "half a line, at once"
    );
    assert!(
        cx.update(|app| view.read(app).glide.is_none()),
        "ends the glide"
    );
    assert!(!step(&cx, &view, GLIDE));
    assert_eq!(scroll(&cx, &view).1, before.1 + fine, "nothing glides on");
    notch(&cx, &view, -1.0);
    assert!(step(&cx, &view, GLIDE / 4), "a whole line glides");
    // A line and a half is still a fraction.
    let before = scroll(&cx, &view).1;
    notch(&cx, &view, -1.5);
    let moved = scroll(&cx, &view).1 - before;
    let sixty = cx.update(|app| view.read(app).geom.twips_of(60.0));
    assert_eq!(moved, sixty, "a line and a half, at once");
    assert!(cx.update(|app| view.read(app).glide.is_none()));
}

#[test]
fn a_notch_far_down_a_tall_sheet_moves_a_notch() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let cx = TestAppContext::single();
    cx.update(ely_gpui_component::init_for_tests);
    let (view, _) = cx.update(|app| {
        live_view_of(
            app,
            &install,
            "book.fods",
            crate::client::tests::input::FODS,
        )
    });
    // The kernel's own cell cursor, so no report moves it.
    let reported = || cx.update(|app| view.read(app).cell.cursor.is_some());
    assert!(until(&cx, reported), "the cell cursor is reported");
    // A million 60-point rows: past half of i32's range.
    let far = 1_200_000_000;
    let (notched, pixels) = cx.update(|app| {
        view.update(app, |view, cx| {
            let sizes = r#"{"columns":{"sizes":"1280:999","hidden":"0:999"},"rows":{"sizes":"1200:1048575","hidden":"0:1048575"}}"#;
            let geometry = crate::sheet::geometry(sizes).expect("the sizes parse");
            view.set_geometry(geometry, cx);
            view.viewport = (800.0, 600.0);
            view.scroll = (0, far);
            view.clamp_scroll();
            assert_eq!(view.scroll.1, far, "a row near the millionth");
            (view.geom.twips_of(120.0), view.geom.twips_of(30.0))
        })
    });
    for reduced in [true, false] {
        cx.update(|app| Theme::update(app, |theme| theme.reduced_motion = reduced));
        let before = scroll(&cx, &view).1;
        notch(&cx, &view, -3.0);
        while step(&cx, &view, GLIDE / 4) {}
        let moved = scroll(&cx, &view).1 - before;
        assert_eq!(moved, notched, "one notch down, reduced {reduced}");
    }
    let before = scroll(&cx, &view).1;
    let down = ScrollDelta::Pixels(point(px(0.0), px(-30.0)));
    cx.update(|app| {
        view.update(app, |view, cx| {
            view.wheel_scroll(&wheel(view.origin, (400.0, 300.0), down), cx)
        })
    });
    assert_eq!(scroll(&cx, &view).1 - before, pixels, "pixels move as far");
    // Huge notches move a screen; huge pixels reach the end.
    let (before, screen) = cx.update(|app| {
        let view = view.read(app);
        (view.scroll.1, view.geom.twips_of(600.0))
    });
    notch(&cx, &view, -f32::MAX);
    while step(&cx, &view, GLIDE / 4) {}
    assert_eq!(scroll(&cx, &view).1 - before, screen, "one screen");
    let huge = |cx: &TestAppContext, y: f32| {
        let delta = ScrollDelta::Pixels(point(px(0.0), px(y)));
        cx.update(|app| {
            view.update(app, |view, cx| {
                view.wheel_scroll(&wheel(view.origin, (400.0, 300.0), delta), cx)
            })
        });
        scroll(cx, &view).1
    };
    let bottom = huge(&cx, -f32::MAX);
    assert!(
        bottom > far && bottom <= 1_048_576 * 1200,
        "the end: {bottom}"
    );
    assert_eq!(huge(&cx, f32::MAX), 0, "and back at the top");
}

/// A sheet frozen at `frozen` print twips, without a split.
fn frozen_sheet(cx: &TestAppContext, install: &std::path::Path) -> Entity<LokView> {
    cx.update(ely_gpui_component::init_for_tests);
    cx.update(|app| Theme::update(app, |theme| theme.reduced_motion = false));
    let (view, _) =
        cx.update(|app| live_view_of(app, install, "book.fods", crate::client::tests::input::FODS));
    let reported = || cx.update(|app| view.read(app).cell.cursor.is_some());
    assert!(until(cx, reported), "the cell cursor is reported");
    cx.update(|app| {
        view.update(app, |view, cx| {
            let sizes = r#"{"columns":{"sizes":"1280:999","hidden":"0:999"},"rows":{"sizes":"256:1999","hidden":"0:1999"}}"#;
            let geometry = crate::sheet::geometry(sizes).expect("the sizes parse");
            view.set_geometry(geometry, cx);
            view.viewport = (800.0, 600.0);
            view.set_frozen((2560, 2560), cx);
        })
    });
    view
}

#[test]
fn a_notch_over_frozen_panes_glides_the_rest() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let cx = TestAppContext::single();
    let view = frozen_sheet(&cx, &install);
    let (before, frozen, rest) = cx.update(|app| {
        view.update(app, |view, cx| {
            // Over the frozen corner, as Excel scrolls the rest.
            view.wheel_scroll(&wheel(view.origin, (10.0, 10.0), lines(-3.0)), cx);
            let rest = view.geom.twips_of(600.0) - view.frozen_tiles().1;
            (view.scroll, view.frozen, rest)
        })
    });
    assert!(step(&cx, &view, GLIDE / 2), "it glides");
    assert!(!step(&cx, &view, GLIDE / 2));
    let notched = cx.update(|app| view.read(app).geom.twips_of(120.0));
    assert_eq!(scroll(&cx, &view), (before.0, before.1 + notched));
    assert_eq!(
        cx.update(|app| view.read(app).frozen),
        frozen,
        "frozen stays"
    );
    // A huge notch moves what shows below the frozen rows.
    let here = scroll(&cx, &view);
    notch(&cx, &view, -f32::MAX);
    while step(&cx, &view, GLIDE / 4) {}
    assert_eq!(scroll(&cx, &view).1 - here.1, rest, "one unfrozen screen");
}

#[test]
fn the_first_pane_at_its_edge_leaves_the_main_pane_gliding() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let cx = TestAppContext::single();
    let view = split_sheet(&cx, &install);
    let (start, first) = cx.update(|app| {
        view.update(app, |view, cx| {
            // Bottom left: across is the first pane's, down the main's.
            let diagonal = ScrollDelta::Lines(point(1.0, -3.0));
            view.wheel_scroll(&wheel(view.origin, (10.0, 400.0), diagonal), cx);
            (view.scroll, view.split.expect("split").first)
        })
    });
    assert_eq!(first.0, 0, "the first pane is at its left edge");
    assert!(step(&cx, &view, GLIDE / 2), "down goes on");
    assert!(!step(&cx, &view, GLIDE / 2));
    let notched = cx.update(|app| view.read(app).geom.twips_of(120.0));
    assert_eq!(scroll(&cx, &view), (start.0, start.1 + notched));
    let now = cx.update(|app| view.read(app).split.expect("split").first);
    assert_eq!(now, first, "the first panes stay");
}
