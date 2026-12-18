//! Wheel notches glide the pages, as Office scrolls (#253).

use std::time::Duration;

use gpui::{
    Entity, Modifiers, MouseButton, ScrollDelta, ScrollEvent, TestAppContext, VisualTestContext,
    point, px,
};

use ely_office::Chrome as _;

use super::flip::{current, near, offset, opened, set};
use super::{file, frames, shown, windowed};
use crate::layout::{Mode, Zoom};
use crate::view::PdfView;

/// A notch's 120 pixels: three lines of 40.
const NOTCH: f32 = 120.0;

fn wheel(cx: &mut VisualTestContext, view: &Entity<PdfView>, delta: ScrollDelta) {
    let at = cx.update(|_, app| view.read(app).room.center());
    cx.simulate_event(ScrollEvent {
        position: at,
        delta,
        ..Default::default()
    });
}

/// Down is a negative line, as the wheel reports.
fn notch(cx: &mut VisualTestContext, view: &Entity<PdfView>, down: bool) {
    let lines = if down { -3.0 } else { 3.0 };
    wheel(cx, view, ScrollDelta::Lines(point(0.0, lines)));
}

/// Moves the clock `ms` on and draws there.
fn after(cx: &mut VisualTestContext, ms: u64) {
    cx.executor().advance_clock(Duration::from_millis(ms));
    frames(cx);
}

fn gliding(cx: &mut VisualTestContext, view: &Entity<PdfView>) -> bool {
    cx.update(|_, app| view.read(app).glide.is_some())
}

/// Frames the glide's step alone asks for.
fn glide_asks(cx: &mut VisualTestContext, view: &Entity<PdfView>) -> usize {
    cx.update(|window, app| {
        // Other parts' frames go first.
        window.simulate_next_frame(app);
        view.update(app, |view, cx| view.glide_frame(window, cx));
        window.simulate_next_frame(app)
    })
}

fn column<'a>(
    cx: &'a mut TestAppContext,
    dir: &std::path::Path,
) -> (Entity<PdfView>, &'a mut VisualTestContext) {
    let (view, cx) = opened(cx, dir);
    set(cx, &view, Mode::Continuous, Zoom::Width);
    // From the very top.
    cx.update(|_, app| view.update(app, |view, _| view.go_to = Some((0.0, 0.0))));
    frames(cx);
    assert!(near(offset(cx, &view).1, 0.0));
    (view, cx)
}

#[test]
fn a_notch_glides_over_its_time_and_lands_where_it_jumped() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = crate::tests::Quitting::single();
    let (view, cx) = column(&mut cx, dir.path());
    notch(cx, &view, true);
    frames(cx);
    assert!(near(offset(cx, &view).1, 0.0), "no jump at the notch");
    assert_eq!(glide_asks(cx, &view), 1, "a glide asks for a frame");
    after(cx, 100);
    let half = offset(cx, &view).1;
    assert!(
        half > NOTCH / 2.0 && half < NOTCH,
        "eased out, fast first: {half}"
    );
    after(cx, 100);
    assert!(near(offset(cx, &view).1, NOTCH), "lands a notch down");
    assert!(!gliding(cx, &view), "the glide ended");
    assert_eq!(glide_asks(cx, &view), 0, "no redraws when still");
    after(cx, 500);
    assert!(near(offset(cx, &view).1, NOTCH), "it stays");
}

#[test]
fn quick_notches_add_up_and_a_reverse_takes_back() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = crate::tests::Quitting::single();
    let (view, cx) = column(&mut cx, dir.path());
    notch(cx, &view, true);
    after(cx, 50);
    let first = offset(cx, &view).1;
    notch(cx, &view, true);
    frames(cx);
    assert!(near(offset(cx, &view).1, first), "it glides on from there");
    let aim = cx.update(|_, app| view.read(app).glide.map(|glide| glide.to.1));
    assert_eq!(aim, Some(NOTCH * 2.0), "the second notch adds");
    after(cx, 100);
    let mid = offset(cx, &view).1;
    assert!(mid > first && mid < NOTCH * 2.0, "on the way: {mid}");
    after(cx, 200);
    assert!(near(offset(cx, &view).1, NOTCH * 2.0), "two notches down");
    // Down then up before it lands: back where it was.
    notch(cx, &view, true);
    after(cx, 50);
    let down = offset(cx, &view).1;
    assert!(down > NOTCH * 2.0, "it went down: {down}");
    notch(cx, &view, false);
    after(cx, 50);
    assert!(offset(cx, &view).1 < down, "it turns back");
    after(cx, 250);
    assert!(
        near(offset(cx, &view).1, NOTCH * 2.0),
        "the reverse cancels"
    );
}

#[test]
fn a_glide_stops_at_either_end() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = crate::tests::Quitting::single();
    let (view, cx) = column(&mut cx, dir.path());
    notch(cx, &view, false);
    frames(cx);
    assert!(!gliding(cx, &view), "nothing above the top");
    assert!(near(offset(cx, &view).1, 0.0));
    let bottom = f32::from(cx.update(|_, app| view.read(app).scroll.max_offset()).y);
    for _ in 0..1000 {
        notch(cx, &view, true);
    }
    let aim = cx.update(|_, app| view.read(app).glide.map(|glide| glide.to.1));
    assert!(aim.is_some_and(|aim| near(aim, bottom)), "aimed at the end");
    after(cx, 250);
    assert!(near(offset(cx, &view).1, bottom), "lands at the end");
    notch(cx, &view, true);
    frames(cx);
    assert!(!gliding(cx, &view), "nothing past the end");
    assert!(near(offset(cx, &view).1, bottom));
}

#[test]
fn reduced_motion_moves_a_notch_at_once() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = crate::tests::Quitting::single();
    let (view, cx) = column(&mut cx, dir.path());
    cx.update(|_, app| {
        ely_gpui_component::theme::Theme::update(app, |theme| theme.reduced_motion = true)
    });
    notch(cx, &view, true);
    frames(cx);
    assert!(!gliding(cx, &view), "no glide");
    assert!(near(offset(cx, &view).1, NOTCH), "a jump at once");
}

#[test]
fn trackpad_pixels_move_at_once_and_end_a_glide() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = crate::tests::Quitting::single();
    let (view, cx) = column(&mut cx, dir.path());
    let pixels = |y: f32| ScrollDelta::Pixels(point(px(0.0), px(y)));
    wheel(cx, &view, pixels(-30.0));
    frames(cx);
    assert!(!gliding(cx, &view));
    assert!(near(offset(cx, &view).1, 30.0), "pixels move at once");
    notch(cx, &view, true);
    after(cx, 50);
    let there = offset(cx, &view).1;
    assert!(there > 30.0 && there < 30.0 + NOTCH, "mid glide: {there}");
    wheel(cx, &view, pixels(-30.0));
    frames(cx);
    assert!(!gliding(cx, &view), "pixels end the glide");
    assert!(
        near(offset(cx, &view).1, there + 30.0),
        "from where it stood"
    );
    after(cx, 250);
    assert!(near(offset(cx, &view).1, there + 30.0), "and it stays");
}

#[test]
fn a_jump_a_key_a_drag_or_a_zoom_ends_a_glide() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = crate::tests::Quitting::single();
    let (view, cx) = column(&mut cx, dir.path());
    let started = |cx: &mut VisualTestContext| {
        notch(cx, &view, true);
        after(cx, 50);
        assert!(gliding(cx, &view));
    };
    // Go to a page.
    started(cx);
    cx.update(|_, app| view.update(app, |view, cx| view.show(3, 0.0, cx)));
    frames(cx);
    assert!(!gliding(cx, &view), "a jump ends it");
    let landed = offset(cx, &view).1;
    after(cx, 250);
    assert!(near(offset(cx, &view).1, landed), "the jump stands");
    assert_eq!(current(cx, &view), 3);
    // A key steps from where the glide stands.
    let focus = cx.update(|_, app| view.read(app).focus.clone());
    cx.update(|window, app| window.focus(&focus, app));
    for (key, step) in [("up", -40.0), ("down", 40.0)] {
        started(cx);
        let before = offset(cx, &view).1;
        cx.simulate_keystrokes(key);
        assert!(!gliding(cx, &view), "a key ends it");
        after(cx, 250);
        let got = offset(cx, &view).1;
        assert!(near(got, before + step), "{key}: {before} to {got}");
    }
    // The bar, dragged.
    started(cx);
    let grip = cx
        .debug_bounds("scrollbar-thumb")
        .expect("the bar")
        .center();
    let none = Modifiers::none();
    cx.simulate_mouse_move(grip, None, none);
    cx.simulate_mouse_down(grip, MouseButton::Left, none);
    for step in [10.0, 20.0, 40.0] {
        let to = grip + point(px(0.0), px(step));
        cx.simulate_mouse_move(to, MouseButton::Left, none);
    }
    cx.simulate_mouse_up(grip + point(px(0.0), px(40.0)), MouseButton::Left, none);
    assert!(!gliding(cx, &view), "a drag ends it");
    let dragged = offset(cx, &view);
    after(cx, 250);
    assert_eq!(offset(cx, &view), dragged, "the drag stands");
    // A zoom or a fit.
    started(cx);
    set(cx, &view, Mode::Continuous, Zoom::Page);
    assert!(!gliding(cx, &view), "a fit ends it");
    let fitted = offset(cx, &view);
    after(cx, 250);
    assert_eq!(offset(cx, &view), fitted, "the fit stands");
}

#[test]
fn a_zoom_wheel_zooms_and_never_glides() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = crate::tests::Quitting::single();
    let (view, cx) = column(&mut cx, dir.path());
    let before = cx.update(|_, app| view.read(app).percent());
    let at = cx.update(|_, app| view.read(app).room.center());
    let modifiers = cx.update(|_, app| Modifiers::secondary_key(app));
    cx.simulate_event(ScrollEvent {
        position: at,
        delta: ScrollDelta::Lines(point(0.0, 3.0)),
        modifiers,
        ..Default::default()
    });
    frames(cx);
    assert!(!gliding(cx, &view), "no glide");
    assert!(
        cx.update(|_, app| view.read(app).percent()) > before,
        "it zooms in"
    );
}

#[test]
fn a_notch_past_a_single_page_still_turns_it() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = crate::tests::Quitting::single();
    let (view, cx) = opened(&mut cx, dir.path());
    set(cx, &view, Mode::Single, Zoom::Page);
    notch(cx, &view, true);
    frames(cx);
    assert_eq!(current(cx, &view), 1, "a notch turns the page");
    assert!(!gliding(cx, &view), "no glide");
    // A taller page glides first, then turns.
    set(cx, &view, Mode::Single, Zoom::Width);
    notch(cx, &view, true);
    frames(cx);
    assert!(gliding(cx, &view), "the tall page glides");
    assert_eq!(current(cx, &view), 1);
    let mut notches = 1;
    while current(cx, &view) == 1 && notches < 100 {
        notch(cx, &view, true);
        frames(cx);
        notches += 1;
    }
    assert!(notches > 2, "it glided to the end first");
    assert_eq!(current(cx, &view), 2, "past its end it turns");
    assert!(!gliding(cx, &view), "the turn ends the glide");
    assert!(near(offset(cx, &view).1, 0.0), "the next page from its top");
}

#[test]
fn trackpad_pixels_near_a_single_page_end_count_from_where_it_stands() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = crate::tests::Quitting::single();
    let (view, cx) = opened(&mut cx, dir.path());
    set(cx, &view, Mode::Single, Zoom::Width);
    let end = f32::from(cx.update(|_, app| view.read(app).scroll.max_offset()).y);
    assert!(end > 200.0, "the page outgrows the view: {end}");
    cx.update(|_, app| view.update(app, |view, _| view.go_to = Some((0.0, end - 100.0))));
    frames(cx);
    notch(cx, &view, true);
    after(cx, 50);
    let there = offset(cx, &view).1;
    assert!(there < end - 20.0, "short of the end: {there}");
    let pixels = |y: f32| ScrollDelta::Pixels(point(px(0.0), px(y)));
    wheel(cx, &view, pixels(-20.0));
    frames(cx);
    assert!(!gliding(cx, &view), "pixels end the glide");
    assert!(near(offset(cx, &view).1, there + 20.0), "the swipe moves");
    wheel(cx, &view, pixels(-120.0));
    frames(cx);
    assert_eq!(current(cx, &view), 0, "no early turn");
    assert!(near(offset(cx, &view).1, end), "it reaches the end");
}

#[test]
fn a_hidden_tab_keeps_where_its_glide_stood() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = crate::tests::Quitting::single();
    let page: (f32, f32, &[&str]) = (612.0, 792.0, &["page"]);
    let files = [
        file(dir.path(), "a.pdf", &[page; 6]),
        file(dir.path(), "b.pdf", &[page; 6]),
    ];
    let (viewer, cx) = windowed(&mut cx, dir.path(), &files, true);
    cx.simulate_resize(gpui::size(px(1000.0), px(800.0)));
    let view = shown(cx, &viewer);
    super::settle(cx, |app| view.read(app).room.size.width > px(100.0));
    set(cx, &view, Mode::Continuous, Zoom::Width);
    cx.update(|_, app| view.update(app, |view, _| view.go_to = Some((0.0, 0.0))));
    frames(cx);
    let ids = cx.update(|_, app| {
        let tabs = &viewer.read(app).core.tabs;
        (tabs[0].id, tabs[1].id)
    });
    notch(cx, &view, true);
    after(cx, 50);
    let there = offset(cx, &view).1;
    assert!(there > 0.0 && there < NOTCH, "mid glide: {there}");
    let pick = |cx: &mut VisualTestContext, id| {
        cx.update(|window, app| viewer.update(app, |viewer, cx| viewer.show_tab(id, window, cx)));
        frames(cx);
    };
    pick(cx, ids.0);
    assert!(!gliding(cx, &view), "hiding ends it");
    after(cx, 200);
    pick(cx, ids.1);
    assert!(near(offset(cx, &view).1, there), "back where it stood");
}

#[test]
fn a_part_line_near_the_top_counts_from_where_the_glide_stands() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = crate::tests::Quitting::single();
    let (view, cx) = opened(&mut cx, dir.path());
    set(cx, &view, Mode::Single, Zoom::Width);
    cx.update(|_, app| view.update(app, |view, cx| view.show(1, 0.0, cx)));
    frames(cx);
    cx.update(|_, app| view.update(app, |view, _| view.go_to = Some((0.0, 10.0))));
    frames(cx);
    wheel(cx, &view, ScrollDelta::Lines(point(0.0, 1.0)));
    after(cx, 50);
    let there = offset(cx, &view).1;
    assert!(there > 0.0 && there < 10.0, "mid glide: {there}");
    // Half a line: no turn, it moves at once.
    wheel(cx, &view, ScrollDelta::Lines(point(0.0, 0.5)));
    frames(cx);
    assert!(!gliding(cx, &view), "a part line ends the glide");
    assert!(near(offset(cx, &view).1, 0.0), "at the top at once");
    after(cx, 250);
    assert_eq!(current(cx, &view), 1, "no turn yet");
    assert!(near(offset(cx, &view).1, 0.0), "it stays at the top");
}

#[test]
fn part_lines_move_at_once_and_end_a_glide() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = crate::tests::Quitting::single();
    let (view, cx) = column(&mut cx, dir.path());
    let half_down = ScrollDelta::Lines(point(0.0, -0.5));
    wheel(cx, &view, half_down);
    frames(cx);
    assert!(!gliding(cx, &view), "a high-res wheel step does not glide");
    assert!(near(offset(cx, &view).1, 20.0), "half a line at once");
    notch(cx, &view, true);
    after(cx, 50);
    let there = offset(cx, &view).1;
    assert!(there > 20.0 && there < 20.0 + NOTCH, "mid glide: {there}");
    wheel(cx, &view, half_down);
    frames(cx);
    assert!(!gliding(cx, &view), "a part line ends the glide");
    assert!(
        near(offset(cx, &view).1, there + 20.0),
        "from where it stood"
    );
    after(cx, 250);
    assert!(near(offset(cx, &view).1, there + 20.0), "and it stays");
    // A line and a half is still a part.
    let before = offset(cx, &view).1;
    notch(cx, &view, true);
    after(cx, 50);
    let there = offset(cx, &view).1;
    assert!(gliding(cx, &view) && there > before, "mid glide: {there}");
    wheel(cx, &view, ScrollDelta::Lines(point(0.0, -1.5)));
    frames(cx);
    assert!(!gliding(cx, &view), "a line and a half ends it");
    assert!(near(offset(cx, &view).1, there + 60.0), "60 px at once");
}

#[test]
fn another_scroll_or_layout_under_a_glide_wins() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = crate::tests::Quitting::single();
    let (view, cx) = column(&mut cx, dir.path());
    // The handle moved by something that never stops the glide.
    notch(cx, &view, true);
    after(cx, 50);
    assert!(gliding(cx, &view));
    cx.update(|_, app| {
        view.update(app, |view, cx| {
            view.scroll.set_offset(point(px(0.0), px(-300.0)));
            cx.notify();
        })
    });
    frames(cx);
    assert!(!gliding(cx, &view), "the other scroll wins");
    assert!(near(offset(cx, &view).1, 300.0));
    after(cx, 250);
    assert!(near(offset(cx, &view).1, 300.0), "never overwritten");
    // The layout changed under it.
    notch(cx, &view, true);
    after(cx, 50);
    let there = offset(cx, &view).1;
    assert!(gliding(cx, &view) && there > 300.0, "mid glide: {there}");
    cx.update(|_, app| {
        view.update(app, |view, cx| {
            view.mode = Mode::Two;
            cx.notify();
        })
    });
    frames(cx);
    assert!(!gliding(cx, &view), "a new layout ends it");
    let kept = offset(cx, &view).1;
    assert!(near(kept, there), "the scroll stays: {kept}, not {there}");
    after(cx, 250);
    assert!(near(offset(cx, &view).1, kept), "never overwritten");
}

#[test]
fn a_huge_notch_moves_one_view_at_most() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = crate::tests::Quitting::single();
    let (view, cx) = column(&mut cx, dir.path());
    let (high, end) = cx.update(|_, app| {
        let view = view.read(app);
        (
            f32::from(view.room.size.height),
            f32::from(view.scroll.max_offset().y),
        )
    });
    assert!(end > high * 2.0, "room to scroll: {end}");
    // Page-sized wheel settings times the notch.
    wheel(cx, &view, ScrollDelta::Lines(point(0.0, -4.3e9)));
    after(cx, 250);
    let got = offset(cx, &view).1;
    assert!(near(got, high), "one view down: {got}, not {high}");
    // Reduced motion takes the same capped move.
    cx.update(|_, app| {
        ely_gpui_component::theme::Theme::update(app, |theme| theme.reduced_motion = true)
    });
    wheel(cx, &view, ScrollDelta::Lines(point(0.0, -4.3e9)));
    frames(cx);
    assert!(!gliding(cx, &view), "no glide");
    let got = offset(cx, &view).1;
    assert!(near(got, high * 2.0), "one more view: {got}");
}
