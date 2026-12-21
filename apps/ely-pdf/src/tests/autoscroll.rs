//! A middle click scrolls across the pages (#267).

use std::time::Duration;

use gpui::{Entity, Modifiers, MouseButton, Pixels, Point, VisualTestContext, point, px};

use super::flip::{current, near, offset, opened, set};
use super::input::over;
use super::notes::{kinds, marking, notes};
use super::{file, frames, settle, shown, windowed};
use crate::content::Tool;
use crate::layout::{Mode, Zoom};
use crate::view::PdfView;

fn click(cx: &mut VisualTestContext, at: Point<Pixels>) {
    cx.simulate_mouse_down(at, MouseButton::Middle, Modifiers::none());
    cx.simulate_mouse_up(at, MouseButton::Middle, Modifiers::none());
}

/// Moves the pointer and draws over `ms`.
fn hover(cx: &mut VisualTestContext, at: Point<Pixels>, ms: u64) {
    cx.simulate_mouse_move(at, None, Modifiers::none());
    for _ in 0..ms / 40 {
        cx.executor().advance_clock(Duration::from_millis(40));
        frames(cx);
    }
}

fn on(cx: &mut VisualTestContext, view: &Entity<PdfView>) -> bool {
    cx.update(|_, app| view.read(app).autoscroll.is_some())
}

/// Frames two steps of the scroll alone ask for.
fn asks(cx: &mut VisualTestContext, view: &Entity<PdfView>) -> usize {
    cx.executor().advance_clock(Duration::from_millis(40));
    cx.update(|window, app| {
        // Other parts' frames go first.
        window.simulate_next_frame(app);
        // A false stop asks at one of the two.
        view.update(app, |view, cx| {
            view.autoscroll_frame(window, cx);
            view.autoscroll_frame(window, cx);
        });
        window.simulate_next_frame(app)
    })
}

fn tool(cx: &mut VisualTestContext, view: &Entity<PdfView>, tool: Tool) {
    cx.update(|_, app| view.update(app, |view, cx| view.set_tool(tool, cx)));
    frames(cx);
}

/// A page full of lines, its top scrolled off.
fn lines<'a>(
    cx: &'a mut gpui::TestAppContext,
    dir: &std::path::Path,
) -> (Entity<PdfView>, &'a mut VisualTestContext) {
    let page: (f32, f32, &[&str]) = (612.0, 792.0, &["A line of text"; 40]);
    let (viewer, cx) = windowed(cx, dir, &[file(dir, "lines.pdf", &[page; 2])], true);
    cx.simulate_resize(gpui::size(px(1000.0), px(600.0)));
    let view = shown(cx, &viewer);
    settle(cx, |app| view.read(app).room.size.width > px(100.0));
    set(cx, &view, Mode::Continuous, Zoom::Scale(1.0));
    cx.update(|_, app| view.update(app, |view, _| view.go_to = Some((0.0, 250.0))));
    frames(cx);
    settle(cx, |app| view.read(app).notes.contains_key(&0));
    (view, cx)
}

#[test]
fn a_pick_let_go_off_the_pages_marks_what_it_showed() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = crate::tests::Quitting::single();
    let (view, cx) = lines(&mut cx, dir.path());
    tool(cx, &view, Tool::Highlight);
    let (from, to) = (
        over(cx, &view, 0, (150.0, 420.0)),
        over(cx, &view, 0, (75.0, 380.0)),
    );
    let off = cx.update(|_, app| point(to.x, view.read(app).room.origin.y - px(20.0)));
    // A flick off the pages picks nothing.
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(off, MouseButton::Left, Modifiers::none());
    assert!(
        notes(cx, &view).annots.is_empty(),
        "nothing was shown picked"
    );
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(off, MouseButton::Left, Modifiers::none());
    let marks = notes(cx, &view);
    assert_eq!(kinds(&marks), ["Highlight"]);
    let top = marks.annots[0].rect[1];
    assert!((340.0..400.0).contains(&top), "no hidden line: {top}");
}

#[test]
fn a_pick_under_the_mark_ends_as_shown_and_never_clicks() {
    if !ely_ui::autoscroll::ON {
        return eprintln!("SKIP: only Windows scrolls by the middle button");
    }
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = crate::tests::Quitting::single();
    let (view, cx) = lines(&mut cx, dir.path());
    tool(cx, &view, Tool::Highlight);
    let (from, to) = (
        over(cx, &view, 0, (75.0, 380.0)),
        over(cx, &view, 0, (150.0, 420.0)),
    );
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
    let before = offset(cx, &view).1;
    click(cx, to);
    let far = to + point(px(0.0), px(100.0));
    hover(cx, far, 400);
    assert!(offset(cx, &view).1 > before);
    cx.simulate_mouse_up(far, MouseButton::Left, Modifiers::none());
    let bottom = notes(cx, &view).annots[0].rect[3];
    assert!((400.0..450.0).contains(&bottom), "as shown: {bottom}");
}

#[test]
fn a_press_let_go_under_the_mark_is_no_click() {
    if !ely_ui::autoscroll::ON {
        return eprintln!("SKIP: only Windows scrolls by the middle button");
    }
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = crate::tests::Quitting::single();
    let (_, cx, view) = marking(&mut cx, dir.path());
    // Low enough to scroll, down to the field.
    cx.simulate_resize(gpui::size(px(1000.0), px(600.0)));
    frames(cx);
    cx.update(|_, app| view.update(app, |view, _| view.go_to = Some((0.0, 340.0))));
    frames(cx);
    let field = notes(cx, &view).fields[0].rect;
    let at = over(
        cx,
        &view,
        0,
        ((field[0] + field[2]) / 2.0, (field[1] + field[3]) / 2.0),
    );
    let aimed = |cx: &mut VisualTestContext| cx.update(|_, app| view.read(app).aim.is_some());
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    click(cx, at);
    assert!(on(cx, &view));
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    assert!(!aimed(cx), "let go under the mark");
    click(cx, at);
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    assert!(aimed(cx), "a plain click picks the field");
}

#[test]
fn a_middle_click_scrolls_across_pages_until_the_next_click() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = crate::tests::Quitting::single();
    let (view, cx) = opened(&mut cx, dir.path());
    set(cx, &view, Mode::Continuous, Zoom::Width);
    cx.update(|_, app| view.update(app, |view, _| view.go_to = Some((0.0, 0.0))));
    frames(cx);
    let from = cx.update(|_, app| view.read(app).room.center());
    let below = |by: f32| from + point(px(0.0), px(by));
    click(cx, from);
    if !ely_ui::autoscroll::ON {
        return assert!(!on(cx, &view), "only Windows scrolls this way");
    }
    assert!(on(cx, &view), "its own release does not end it");
    hover(cx, below(5.0), 200);
    assert!(near(offset(cx, &view).1, 0.0), "still at the mark");
    hover(cx, below(60.0), 200);
    let slow = offset(cx, &view).1;
    hover(cx, below(250.0), 200);
    let fast = offset(cx, &view).1 - slow;
    assert!(slow > 0.0 && fast > 2.0 * slow, "faster: {slow}, {fast}");
    hover(cx, below(250.0), 2000);
    assert!(current(cx, &view) > 0, "on to later pages");
    hover(cx, from, 200);
    let held = offset(cx, &view).1;
    hover(cx, from, 200);
    assert!(near(offset(cx, &view).1, held), "back at the mark it rests");
    hover(cx, below(-250.0), 200);
    assert!(offset(cx, &view).1 < held, "up above the mark");
    hover(cx, below(-250.0), 6000);
    assert!(near(offset(cx, &view).1, 0.0), "the top stops it");
    assert_eq!(asks(cx, &view), 0, "at the top no redraw asks another");
    let end = cx.update(|_, app| view.read(app).spot().1.1);
    cx.update(|_, app| view.update(app, |view, _| view.go_to = Some((0.0, end - 50.0))));
    hover(cx, below(250.0), 1000);
    assert!(near(offset(cx, &view).1, end), "the bottom stops it");
    assert_eq!(asks(cx, &view), 0, "nor at the bottom");
    click(cx, below(-250.0));
    assert!(!on(cx, &view), "a second click ends it");
    let ended = offset(cx, &view).1;
    hover(cx, below(250.0), 200);
    assert!(near(offset(cx, &view).1, ended), "it stays where it ended");
}

/// Pages scrolled to `up` pixels off the painted bottom.
fn low<'a>(
    cx: &'a mut gpui::TestAppContext,
    dir: &std::path::Path,
    (count, size, scale): (usize, (f32, f32), f32),
    (height, up): (f32, f32),
) -> (Entity<PdfView>, &'a mut VisualTestContext) {
    let page: (f32, f32, &[&str]) = (size.0, size.1, &["page"]);
    let files = [file(dir, "low.pdf", &vec![page; count])];
    let (viewer, cx) = windowed(cx, dir, &files, true);
    cx.simulate_resize(gpui::size(px(1000.0), px(height)));
    let view = shown(cx, &viewer);
    settle(cx, |app| {
        let view = view.read(app);
        view.room.size.width > px(100.0) && view.measured == count
    });
    set(cx, &view, Mode::Continuous, Zoom::Scale(scale));
    let to = ends(cx, &view).1 - up;
    cx.update(|_, app| view.update(app, |view, _| view.go_to = Some((0.0, to))));
    frames(cx);
    (view, cx)
}

/// The bottom the layout reckons, and the one gpui paints.
fn ends(cx: &mut VisualTestContext, view: &Entity<PdfView>) -> (f32, f32) {
    cx.update(|_, app| {
        let view = view.read(app);
        (view.spot().1.1, f32::from(view.scroll.max_offset().y))
    })
}

/// Clicks amid the view; gives where.
fn mark(cx: &mut VisualTestContext, view: &Entity<PdfView>) -> Point<Pixels> {
    let from = cx.update(|_, app| view.read(app).room.center());
    click(cx, from);
    from
}

fn down(by: f32) -> Point<Pixels> {
    point(px(0.0), px(by))
}

#[test]
fn a_bottom_gpui_rounds_still_rests() {
    if !ely_ui::autoscroll::ON {
        return eprintln!("SKIP: only Windows scrolls by the middle button");
    }
    // Part of a pixel off, then a whole one.
    for (pages, height, off) in [
        ((2, (595.0, 842.0), 1.3), 700.0, 0.1),
        ((190, (100.0, 14400.0), 4.0), 694.0, 1.0),
    ] {
        let dir = tempfile::tempdir().expect("a temp dir");
        let mut cx = crate::tests::Quitting::single();
        let (view, cx) = low(&mut cx, dir.path(), pages, (height, 50.0));
        let (laid, painted) = ends(cx, &view);
        assert!(laid - painted >= off, "gpui rounds it: {painted}, {laid}");
        let from = mark(cx, &view);
        hover(cx, from + down(200.0), 1000);
        assert!(near(offset(cx, &view).1, painted), "down to the bottom");
        assert_eq!(asks(cx, &view), 0, "the bottom rests");
    }
}

#[test]
fn a_slow_scroll_moves_where_f32_holds_no_single_pixel() {
    if !ely_ui::autoscroll::ON {
        return eprintln!("SKIP: only Windows scrolls by the middle button");
    }
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = crate::tests::Quitting::single();
    let pages = (300, (100.0, 14400.0), 4.0);
    let (view, cx) = low(&mut cx, dir.path(), pages, (700.0, 400.0));
    let start = offset(cx, &view).1;
    assert_eq!(start - 1.0, start, "past what f32 counts by one");
    let from = mark(cx, &view);
    hover(cx, from + down(-20.0), 2000);
    let up = offset(cx, &view).1;
    // 35 pixels, and up to twice that by f32's rounding.
    assert!((start - 70.0..start - 20.0).contains(&up), "{start}, {up}");
    hover(cx, from + down(250.0), 2000);
    assert!(near(offset(cx, &view).1, ends(cx, &view).1), "the bottom");
    assert_eq!(asks(cx, &view), 0, "the bottom rests");
}

#[test]
fn a_rest_at_the_bottom_ends_with_a_longer_page_or_a_turn_back() {
    if !ely_ui::autoscroll::ON {
        return eprintln!("SKIP: only Windows scrolls by the middle button");
    }
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = crate::tests::Quitting::single();
    let pages = (2, (595.0, 842.0), 1.3);
    let (view, cx) = low(&mut cx, dir.path(), pages, (700.0, 50.0));
    let from = mark(cx, &view);
    hover(cx, from + down(200.0), 1000);
    let was = ends(cx, &view).1;
    assert_eq!(asks(cx, &view), 0);
    // Longer, the scroll left where it was.
    cx.update(|_, app| {
        view.update(app, |view, cx| {
            view.sizes[1].1 += 100.0;
            cx.notify();
        })
    });
    hover(cx, from + down(200.0), 1000);
    let now = ends(cx, &view).1;
    assert!(now > was + 100.0, "longer: {was}, {now}");
    assert!(near(offset(cx, &view).1, now), "on to the new bottom");
    assert_eq!(asks(cx, &view), 0);
    hover(cx, from + down(-200.0), 200);
    assert!(offset(cx, &view).1 < now, "a turn back moves");
    hover(cx, from + down(200.0), 1000);
    assert!(near(offset(cx, &view).1, now), "and down again");
    assert_eq!(asks(cx, &view), 0);
}

#[test]
fn a_crawl_and_a_jump_back_are_no_end() {
    if !ely_ui::autoscroll::ON {
        return eprintln!("SKIP: only Windows scrolls by the middle button");
    }
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = crate::tests::Quitting::single();
    let pages = (2, (595.0, 842.0), 1.3);
    let (view, cx) = low(&mut cx, dir.path(), pages, (700.0, 900.0));
    let from = mark(cx, &view);
    let start = offset(cx, &view).1;
    // Under a tenth of a pixel a frame.
    hover(cx, from + down(13.0), 2000);
    assert!(offset(cx, &view).1 > start, "it crawls");
    assert!(asks(cx, &view) > 0, "and goes on");
    hover(cx, from + down(200.0), 40);
    let before = offset(cx, &view).1;
    cx.executor().advance_clock(Duration::from_millis(40));
    cx.update(|window, app| {
        view.update(app, |view, cx| {
            view.autoscroll_frame(window, cx);
            assert!(-f32::from(view.scroll.offset().y) > before, "it moved");
            view.go_to = Some((0.0, before));
            cx.notify();
        });
        window.draw(app).clear(app);
    });
    assert!(asks(cx, &view) > 0, "back by a jump, it goes on");
    // The bar's drag writes the scroll itself, between frames.
    let before = offset(cx, &view);
    cx.executor().advance_clock(Duration::from_millis(40));
    cx.update(|window, app| {
        window.refresh();
        window.draw(app).clear(app);
        let scroll = &view.read(app).scroll;
        assert!(-f32::from(scroll.offset().y) > before.1, "it moved");
        scroll.set_offset(point(px(-before.0), px(-before.1)));
    });
    assert!(asks(cx, &view) > 0, "back by the bar, it goes on");
}

#[test]
fn a_page_that_fits_has_nothing_to_scroll() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = crate::tests::Quitting::single();
    let (view, cx) = opened(&mut cx, dir.path());
    set(cx, &view, Mode::Single, Zoom::Page);
    let at = cx.update(|_, app| view.read(app).room.center());
    click(cx, at);
    assert!(!on(cx, &view));
}

#[test]
fn wheels_and_hiding_leave_no_scroll_behind() {
    if !ely_ui::autoscroll::ON {
        return eprintln!("SKIP: only Windows scrolls by the middle button");
    }
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = crate::tests::Quitting::single();
    let (view, cx) = opened(&mut cx, dir.path());
    set(cx, &view, Mode::Continuous, Zoom::Width);
    let from = cx.update(|_, app| view.read(app).room.center());
    let before = offset(cx, &view).1;
    click(cx, from);
    frames(cx);
    cx.simulate_event(gpui::ScrollEvent {
        position: from,
        delta: gpui::ScrollDelta::Lines(point(0.0, -3.0)),
        ..Default::default()
    });
    hover(cx, from, 400);
    assert!(near(offset(cx, &view).1, before), "no wheel meanwhile");
    cx.update(|_, app| <crate::engine::Pdf as ely_office::Engine>::hide(&view, app));
    assert!(!on(cx, &view), "a hidden tab scrolls no more");
}

#[test]
fn a_shape_under_way_lands_with_its_release() {
    if !ely_ui::autoscroll::ON {
        return eprintln!("SKIP: only Windows scrolls by the middle button");
    }
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = crate::tests::Quitting::single();
    let (view, cx) = opened(&mut cx, dir.path());
    set(cx, &view, Mode::Continuous, Zoom::Width);
    tool(cx, &view, Tool::Square);
    let from = cx.update(|_, app| view.read(app).room.center());
    let to = from + point(px(80.0), px(80.0));
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
    assert!(cx.update(|_, app| view.read(app).sketch.is_some()));
    click(cx, to);
    frames(cx);
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    assert_eq!(kinds(&notes(cx, &view)), ["Square"]);
}
