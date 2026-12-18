//! The wheel and arrows turn pages, single page too (#114).

use gpui::{
    Entity, ScrollDelta, ScrollEvent, TestAppContext, TouchPhase, VisualTestContext, point, px,
};

use super::{file, frames, settle, shown, windowed};
use crate::layout::{Mode, Zoom};
use crate::view::PdfView;

pub(super) fn current(cx: &mut VisualTestContext, view: &Entity<PdfView>) -> usize {
    cx.update(|_, app| view.read(app).current)
}

pub(super) fn offset(cx: &mut VisualTestContext, view: &Entity<PdfView>) -> (f32, f32) {
    let offset = cx.update(|_, app| view.read(app).scroll.offset());
    (-f32::from(offset.x), -f32::from(offset.y))
}

/// The scroll handle rounds below a thousandth.
pub(super) fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.01
}

/// The lowest scroll: the page's end.
fn end(cx: &mut VisualTestContext, view: &Entity<PdfView>) -> f32 {
    cx.update(|_, app| {
        let view = view.read(app);
        (view.laid_out().size.1 - f32::from(view.room.size.height)).max(0.0)
    })
}

/// Past a wheel's glide, drawn where it lands.
pub(super) fn glided(cx: &mut VisualTestContext) {
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(250));
    frames(cx);
}

pub(super) fn set(cx: &mut VisualTestContext, view: &Entity<PdfView>, mode: Mode, zoom: Zoom) {
    cx.update(|_, app| {
        view.update(app, |view, cx| {
            view.change(|view, _| (view.mode, view.zoom) = (mode, zoom), cx)
        })
    });
    frames(cx);
}

pub(super) fn opened<'a>(
    cx: &'a mut TestAppContext,
    dir: &std::path::Path,
) -> (Entity<PdfView>, &'a mut VisualTestContext) {
    let page: (f32, f32, &[&str]) = (612.0, 792.0, &["page"]);
    let (viewer, cx) = windowed(cx, dir, &[file(dir, "flip.pdf", &[page; 6])], true);
    cx.simulate_resize(gpui::size(px(1000.0), px(800.0)));
    let view = shown(cx, &viewer);
    settle(cx, |app| view.read(app).room.size.width > px(100.0));
    (view, cx)
}

#[test]
fn a_single_page_turns_when_the_wheel_goes_past_it() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = crate::tests::Quitting::single();
    let (view, cx) = opened(&mut cx, dir.path());
    set(cx, &view, Mode::Single, Zoom::Page);
    let at = cx.update(|_, app| view.read(app).room.center());
    let wheel = |delta, touch_phase| ScrollEvent {
        position: at,
        delta,
        touch_phase,
        ..Default::default()
    };
    let lines = |x, y| wheel(ScrollDelta::Lines(point(x, y)), TouchPhase::Moved);
    // Down, up, then across as Shift turns the wheel.
    for (event, expected) in [
        (lines(0.0, -3.0), 1),
        (lines(0.0, -3.0), 2),
        (lines(0.0, 3.0), 1),
        (lines(-3.0, 0.0), 2),
        (lines(3.0, 0.0), 1),
    ] {
        cx.simulate_event(event);
        frames(cx);
        assert_eq!(
            current(cx, &view),
            expected,
            "a notch past a whole page turns it"
        );
    }
    // A trackpad swipe and its momentum turn one page.
    let pixels = |y, phase| wheel(ScrollDelta::Pixels(point(px(0.0), px(y))), phase);
    // A new touch, or a pause, starts the next swipe.
    for (swipe, touched) in [(2, true), (3, false)] {
        match touched {
            true => cx.simulate_event(pixels(-30.0, TouchPhase::Started)),
            false => cx
                .executor()
                .advance_clock(std::time::Duration::from_millis(200)),
        }
        for _ in 0..30 {
            cx.simulate_event(pixels(-30.0, TouchPhase::Moved));
        }
        frames(cx);
        assert_eq!(current(cx, &view), swipe, "one page a swipe");
    }
    // A page taller than the view scrolls before it turns.
    set(cx, &view, Mode::Single, Zoom::Width);
    let page_end = end(cx, &view);
    assert!(page_end > 100.0, "the page outgrows the view: {page_end}");
    let mut notches = 0;
    while current(cx, &view) == 3 && notches < 100 {
        cx.simulate_event(lines(0.0, -3.0));
        frames(cx);
        notches += 1;
    }
    assert!(notches > 1, "the page scrolled first");
    assert_eq!(current(cx, &view), 4);
    assert!(near(offset(cx, &view).1, 0.0), "the next page from its top");
    cx.simulate_event(lines(0.0, 3.0));
    frames(cx);
    assert_eq!(current(cx, &view), 3, "back past the top");
    assert!(
        near(offset(cx, &view).1, end(cx, &view)),
        "the page before, from its end"
    );
}

#[test]
fn arrows_scroll_and_turn_in_every_view() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = crate::tests::Quitting::single();
    let (view, cx) = opened(&mut cx, dir.path());
    let focus = cx.update(|_, app| view.read(app).focus.clone());
    cx.update(|window, app| window.focus(&focus, app));
    set(cx, &view, Mode::Single, Zoom::Page);
    for (key, expected) in [("down", 1), ("right", 2), ("left", 1), ("up", 0)] {
        cx.simulate_keystrokes(key);
        frames(cx);
        assert_eq!(current(cx, &view), expected, "{key} turns a whole page");
    }
    // A taller page: arrows scroll, then turn at the edge.
    set(cx, &view, Mode::Single, Zoom::Width);
    cx.simulate_keystrokes("down");
    frames(cx);
    assert_eq!(current(cx, &view), 0);
    assert!(near(offset(cx, &view).1, 40.0), "a step down the page");
    cx.simulate_keystrokes("up up");
    frames(cx);
    assert_eq!(current(cx, &view), 0);
    assert!(near(offset(cx, &view).1, 0.0), "the first page's top stays");
    set(cx, &view, Mode::Continuous, Zoom::Page);
    for (key, expected) in [("right", 1), ("right", 2), ("left", 1)] {
        cx.simulate_keystrokes(key);
        frames(cx);
        assert_eq!(current(cx, &view), expected, "{key} turns in a column");
    }
    let before = offset(cx, &view);
    cx.simulate_keystrokes("down");
    frames(cx);
    let after = offset(cx, &view);
    assert!(
        near(after.0, before.0) && near(after.1, before.1 + 40.0),
        "down scrolls: {before:?} to {after:?}"
    );
    // Zoomed past the width, across scrolls first.
    set(cx, &view, Mode::Continuous, Zoom::Scale(4.0));
    let (page, before) = (current(cx, &view), offset(cx, &view));
    cx.simulate_keystrokes("right");
    frames(cx);
    assert_eq!(current(cx, &view), page, "right keeps the wide page");
    assert!(
        near(offset(cx, &view).0, before.0 + 40.0),
        "right scrolls across: {before:?}"
    );
}

#[test]
fn a_wheel_notch_scrolls_as_far_as_in_documents() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = crate::tests::Quitting::single();
    let (view, cx) = opened(&mut cx, dir.path());
    set(cx, &view, Mode::Continuous, Zoom::Width);
    let at = cx.update(|_, app| view.read(app).room.center());
    let notch = |y| ScrollEvent {
        position: at,
        delta: ScrollDelta::Lines(point(0.0, y)),
        ..Default::default()
    };
    // Three lines a notch, 40 pixels each, as ElyDoc.
    for (y, expected) in [
        (3.0, 0.0),
        (-3.0, 120.0),
        (-3.0, 240.0),
        (3.0, 120.0),
        (6.0, 0.0),
    ] {
        cx.simulate_event(notch(y));
        glided(cx);
        let got = offset(cx, &view).1;
        assert!(
            near(got, expected),
            "a notch scrolls 120 pixels: {got}, not {expected}"
        );
    }
    // Jumps, as reduced motion has: notch and pixels add.
    cx.update(|_, app| {
        ely_gpui_component::theme::Theme::update(app, |theme| theme.reduced_motion = true)
    });
    cx.simulate_event(notch(-3.0));
    cx.simulate_event(ScrollEvent {
        position: at,
        delta: ScrollDelta::Pixels(point(px(0.0), px(-30.0))),
        ..Default::default()
    });
    frames(cx);
    let both = offset(cx, &view).1;
    assert!(near(both, 150.0), "both moves count: {both}");
    // The scroll's own end, as a trackpad stops at.
    let bottom = f32::from(cx.update(|_, app| view.read(app).scroll.max_offset()).y);
    cx.update(|_, app| {
        ely_gpui_component::theme::Theme::update(app, |theme| theme.reduced_motion = false)
    });
    for _ in 0..1000 {
        cx.simulate_event(notch(-3.0));
    }
    glided(cx);
    let got = offset(cx, &view).1;
    assert!(
        near(got, bottom),
        "the wheel stops at the end: {got}, not {bottom}"
    );
}

#[test]
fn a_wheel_forgets_the_place_a_resize_or_restore_would_bring_back() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = crate::tests::Quitting::single();
    let (view, cx) = opened(&mut cx, dir.path());
    set(cx, &view, Mode::Continuous, Zoom::Width);
    let at = cx.update(|_, app| view.read(app).room.center());
    let notch = ScrollEvent {
        position: at,
        delta: ScrollDelta::Lines(point(0.0, -3.0)),
        ..Default::default()
    };
    cx.update(|_, app| {
        view.update(app, |v, cx| {
            v.restore_reading(crate::history::Reading::at_page(1), cx)
        })
    });
    frames(cx);
    assert!(
        cx.update(|_, app| view.read(app).layout_anchor.is_some()),
        "a restore holds its place"
    );
    for _ in 0..20 {
        cx.simulate_event(notch.clone());
    }
    glided(cx);
    assert!(
        cx.update(|_, app| view.read(app).layout_anchor.is_none()),
        "the wheel forgets it"
    );
    let (page, scrolled) = (current(cx, &view), offset(cx, &view).1);
    let viewport = cx.update(|window, _| window.viewport_size());
    cx.simulate_resize(gpui::size(viewport.width + px(100.0), viewport.height));
    frames(cx);
    assert_eq!(current(cx, &view), page, "a resize keeps the wheel's page");
    // A restore still pending loses to the wheel.
    cx.update(|_, app| {
        view.update(app, |v, _| {
            v.restore_view = Some(crate::history::Reading::at_page(0))
        })
    });
    let before = offset(cx, &view).1;
    cx.simulate_event(notch);
    glided(cx);
    assert!(
        cx.update(|_, app| view.read(app).restore_view.is_none()),
        "the wheel drops the restore"
    );
    assert!(
        offset(cx, &view).1 > before,
        "the wheel's move stands: {scrolled}"
    );
}
