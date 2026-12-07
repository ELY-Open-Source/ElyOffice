//! #188: the highlighter stays on; right-click deletes.

use gpui::{Modifiers, MouseButton, TestAppContext};

use super::frames;
use super::input::over;
use super::notes::{drag, kinds, marking, notes};
use crate::content::Tool;

#[test]
fn the_highlighter_marks_each_pick_and_a_right_click_deletes_one() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let (viewer, cx, view) = marking(&mut cx, dir.path());
    let on = |cx: &mut gpui::VisualTestContext, lit: bool| {
        frames(cx);
        cx.debug_bounds(if lit {
            "pdf-highlighter true"
        } else {
            "pdf-highlighter false"
        })
        .is_some()
    };
    assert!(on(cx, false), "the highlighter starts off");
    cx.update(|_, app| viewer.update(app, |viewer, cx| viewer.toggle_tool(Tool::Highlight, cx)));
    assert!(on(cx, true), "the button shows the highlighter on");
    drag(cx, &view, (74.0, 66.0), &[(140.0, 66.0)]);
    assert_eq!(kinds(&notes(cx, &view)), ["Highlight"]);
    drag(cx, &view, (74.0, 80.0), &[(140.0, 80.0)]);
    assert_eq!(
        kinds(&notes(cx, &view)),
        ["Highlight", "Highlight"],
        "it stays on for the next pick"
    );
    // A right-click off any highlight offers nothing.
    frames(cx);
    let blank = over(cx, &view, 0, (400.0, 600.0));
    cx.simulate_mouse_down(blank, MouseButton::Right, Modifiers::none());
    assert!(
        cx.update(|_, app| view.read(app).offer.is_none()),
        "no menu off a highlight"
    );
    let at = over(cx, &view, 0, (100.0, 66.0));
    cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
    let pointed = cx
        .update(|_, app| view.read(app).offer.as_ref().map(|offer| offer.what))
        .expect("a menu on the highlight");
    cx.update(|_, app| view.update(app, |view, cx| view.delete_pointed(pointed, cx)));
    assert_eq!(
        kinds(&notes(cx, &view)),
        ["Highlight"],
        "one highlight goes"
    );
    cx.update(|_, app| view.update(app, |view, cx| view.undo(false, cx)));
    assert_eq!(
        kinds(&notes(cx, &view)).len(),
        2,
        "one undo step brings it back"
    );
    cx.update(|_, app| viewer.update(app, |viewer, cx| viewer.toggle_tool(Tool::Highlight, cx)));
    assert!(on(cx, false), "a second press turns it off");
}

#[test]
fn a_right_click_between_two_marked_lines_offers_nothing() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let (viewer, cx, view) = marking(&mut cx, dir.path());
    cx.update(|_, app| viewer.update(app, |viewer, cx| viewer.toggle_tool(Tool::Highlight, cx)));
    // One highlight over two lines.
    drag(cx, &view, (130.0, 66.0), &[(90.0, 80.0)]);
    let marks = notes(cx, &view);
    assert_eq!(kinds(&marks), ["Highlight"]);
    assert_eq!(marks.annots[0].quads.len(), 2, "one box per line");
    press_right(cx, &view, (125.0, 80.0));
    assert!(
        cx.update(|_, app| view.read(app).offer.is_none()),
        "line two past the mark is not the highlight"
    );
    press_right(cx, &view, (135.0, 66.0));
    assert!(
        cx.update(|_, app| view.read(app).offer.is_some()),
        "line one's mark offers the menu"
    );
}

/// A right press at a page point.
fn press_right(
    cx: &mut gpui::VisualTestContext,
    view: &gpui::Entity<crate::view::PdfView>,
    at: (f32, f32),
) {
    frames(cx);
    let at = over(cx, view, 0, at);
    cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
}
