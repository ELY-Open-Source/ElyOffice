//! The page bar drags the view (#84).

use gpui::{Bounds, Modifiers, MouseButton, TestAppContext, point, px, size};

use super::{file, frames, settle, shown, windowed};
use crate::layout::{Mode, Zoom};

#[test]
fn a_dragged_bar_moves_the_pages_and_a_resize_keeps_them() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let page: (f32, f32, &[&str]) = (612.0, 792.0, &["page"]);
    let pages = vec![page; 30];
    let (viewer, cx) = windowed(
        &mut cx,
        dir.path(),
        &[file(dir.path(), "thirty.pdf", &pages)],
        true,
    );
    let view = shown(cx, &viewer);
    settle(cx, |app| view.read(app).room.size.width > px(100.0));
    let room = cx.update(|_, app| view.read(app).room);
    // A resize before any move keeps a place.
    cx.update(|_, app| view.update(app, |view, cx| view.resize_reading(room, cx)));
    frames(cx);
    let thumb = cx.debug_bounds("scrollbar-thumb").expect("the page bar");
    let grip = thumb.center();
    cx.simulate_mouse_move(grip, None, Modifiers::none());
    cx.simulate_mouse_down(grip, MouseButton::Left, Modifiers::none());
    let down = room.size.height / 2.0;
    for step in [px(10.0), px(20.0), down] {
        cx.simulate_mouse_move(
            grip + point(px(0.0), step),
            MouseButton::Left,
            Modifiers::none(),
        );
    }
    cx.simulate_mouse_up(
        grip + point(px(0.0), down),
        MouseButton::Left,
        Modifiers::none(),
    );
    frames(cx);
    let (dragged, current) =
        cx.update(|_, app| (-view.read(app).scroll.offset().y, view.read(app).current));
    assert!(
        dragged > px(5000.0),
        "half the bar is half the file: {dragged:?}"
    );
    assert!(current > 10, "the page read follows the bar: {current}");
    let narrower = Bounds::new(
        room.origin,
        size(room.size.width - px(40.0), room.size.height),
    );
    cx.update(|_, app| view.update(app, |view, cx| view.resize_reading(narrower, cx)));
    frames(cx);
    let kept = cx.update(|_, app| view.read(app).current);
    assert_eq!(kept, current, "a resize keeps the dragged page");
}

#[test]
fn resizes_alone_return_to_the_page_read() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let page: (f32, f32, &[&str]) = (612.0, 792.0, &["page"]);
    let pages = vec![page; 30];
    let (viewer, cx) = windowed(
        &mut cx,
        dir.path(),
        &[file(dir.path(), "thirty.pdf", &pages)],
        true,
    );
    let view = shown(cx, &viewer);
    settle(cx, |app| view.read(app).room.size.width > px(100.0));
    cx.update(|_, app| view.update(app, |view, cx| view.show(29, 300.0, cx)));
    frames(cx);
    let initial = cx.update(|window, _| window.viewport_size());
    let read = |cx: &mut gpui::VisualTestContext| {
        cx.update(|_, app| (view.read(app).current, view.read(app).scroll.offset().y))
    };
    let (page, top) = read(cx);
    // The widths that once lost a page (R20.16 r1).
    for width in [901.0, 680.0, 1218.0, 1000.0, 641.0, 800.0] {
        cx.simulate_resize(size(px(width), initial.height));
        frames(cx);
    }
    cx.simulate_resize(initial);
    frames(cx);
    let (now, back) = read(cx);
    assert_eq!(now, page, "widths alone keep the page");
    assert!(
        (back - top).abs() < px(1.0),
        "widths alone keep the place: {top:?} to {back:?}"
    );
}

#[test]
fn a_dragged_bar_moves_the_row_of_pages() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let page: (f32, f32, &[&str]) = (612.0, 792.0, &["page"]);
    let pages = vec![page; 30];
    let (viewer, cx) = windowed(
        &mut cx,
        dir.path(),
        &[file(dir.path(), "thirty.pdf", &pages)],
        true,
    );
    let view = shown(cx, &viewer);
    settle(cx, |app| view.read(app).room.size.width > px(100.0));
    cx.update(|_, app| {
        view.update(app, |view, cx| {
            view.change(
                |view, _| (view.mode, view.zoom) = (Mode::Horizontal, Zoom::Page),
                cx,
            )
        })
    });
    frames(cx);
    let room = cx.update(|_, app| view.read(app).room);
    // Pages fit the height: only the row's bar shows.
    let thumb = cx.debug_bounds("scrollbar-thumb").expect("the row's bar");
    assert!(
        thumb.size.width > thumb.size.height,
        "a bar along the row: {thumb:?}"
    );
    let grip = thumb.center();
    cx.simulate_mouse_move(grip, None, Modifiers::none());
    cx.simulate_mouse_down(grip, MouseButton::Left, Modifiers::none());
    let right = room.size.width / 2.0;
    for step in [px(10.0), px(20.0), right] {
        cx.simulate_mouse_move(
            grip + point(step, px(0.0)),
            MouseButton::Left,
            Modifiers::none(),
        );
    }
    cx.simulate_mouse_up(
        grip + point(right, px(0.0)),
        MouseButton::Left,
        Modifiers::none(),
    );
    frames(cx);
    let (dragged, current) =
        cx.update(|_, app| (-view.read(app).scroll.offset().x, view.read(app).current));
    assert!(
        dragged > px(2000.0),
        "half the bar is half the row: {dragged:?}"
    );
    assert!(current > 10, "the page read follows the bar: {current}");
}

#[test]
fn the_page_list_has_a_bar_that_rolls_it() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let page: (f32, f32, &[&str]) = (612.0, 792.0, &["page"]);
    let pages = vec![page; 30];
    let (viewer, cx) = windowed(
        &mut cx,
        dir.path(),
        &[file(dir.path(), "thirty.pdf", &pages)],
        true,
    );
    let view = shown(cx, &viewer);
    frames(cx);
    let list = cx.debug_bounds("pdf-pages-list").expect("the page list");
    let first = cx.debug_bounds("pdf-thumb-0").expect("page one's row");
    assert!(
        first.right() < list.right(),
        "rows leave the bar its track: {first:?} in {list:?}"
    );
    let (track, thickness) = cx.update(|window, app| {
        use ely_gpui_component::theme::ActiveTheme as _;
        let theme = app.theme();
        (
            theme.scrollbar_track().to_pixels(window.rem_size()),
            theme.scrollbar_thickness().to_pixels(window.rem_size()),
        )
    });
    // The thumb starts at the track's inner edge.
    let grip = point(list.right() - track + thickness / 2.0, list.top() + px(6.0));
    cx.simulate_mouse_move(grip, None, Modifiers::none());
    cx.simulate_mouse_down(grip, MouseButton::Left, Modifiers::none());
    let down = list.size.height / 2.0;
    for step in [px(10.0), px(20.0), down] {
        cx.simulate_mouse_move(
            grip + point(px(0.0), step),
            MouseButton::Left,
            Modifiers::none(),
        );
    }
    cx.simulate_mouse_up(
        grip + point(px(0.0), down),
        MouseButton::Left,
        Modifiers::none(),
    );
    frames(cx);
    assert!(
        cx.debug_bounds("pdf-thumb-0").is_none(),
        "page one's row rolled out of view"
    );
    assert!(
        cx.debug_bounds("pdf-thumb-14").is_some(),
        "half the bar shows the middle pages"
    );
    let pages = cx.update(|_, app| view.read(app).scroll.offset().y);
    assert_eq!(pages, px(0.0), "the page list's bar leaves the pages");
}
