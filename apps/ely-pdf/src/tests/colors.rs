//! #212: highlights take a chosen colour; a right-click recolours.

use ely_office::{Saving as _, Tabs as _};
use ely_pdf_engine::Worker;
use gpui::{Entity, Modifiers, MouseButton, TestAppContext, VisualTestContext};

use super::input::over;
use super::notes::{drag, marking, notes, send};
use super::{frames, settle};
use crate::annotate::Pick;
use crate::content::{Aim, Tool};
use crate::marking::Change;
use crate::view::PdfView;
use crate::viewer::Viewer;

/// Each highlight's colour, in page order.
fn colors(marks: &ely_pdf_engine::Marks, kind: &str) -> Vec<Option<u32>> {
    marks
        .annots
        .iter()
        .filter(|a| a.kind == kind)
        .map(|a| a.rgb)
        .collect()
}

/// Saves the tab in place; the file's page one, read anew.
fn saved(
    cx: &mut VisualTestContext,
    viewer: &Entity<Viewer>,
    path: &std::path::Path,
) -> ely_pdf_engine::Marks {
    let id = cx.update(|_, app| viewer.read(app).core.active().expect("a tab"));
    cx.update(|window, app| viewer.update(app, |viewer, cx| viewer.save(id, None, window, cx)));
    settle(cx, |app| {
        !viewer.read(app).active_tab().expect("a tab").dirty(app)
    });
    let mut worker = Worker::spawn().expect("the worker");
    let doc = worker.open(path).expect("opens").doc;
    worker.marks(doc, 0).expect("the marks")
}

fn right_click(cx: &mut VisualTestContext, view: &Entity<PdfView>, at: (f32, f32)) {
    frames(cx);
    let at = over(cx, view, 0, at);
    cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
}

#[test]
fn new_highlights_take_the_chosen_colour_into_the_file() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let (viewer, cx, view) = marking(&mut cx, dir.path());
    cx.update(|_, app| viewer.update(app, |viewer, cx| viewer.toggle_tool(Tool::Highlight, cx)));
    drag(cx, &view, (74.0, 66.0), &[(140.0, 66.0)]);
    cx.update(|_, app| ely_ui::settings::highlight::set(0xA6F06E, app));
    drag(cx, &view, (74.0, 80.0), &[(140.0, 80.0)]);
    let marks = notes(cx, &view);
    assert_eq!(
        colors(&marks, "Highlight"),
        [Some(0xFFFF00), Some(0xA6F06E)],
        "yellow until a colour is chosen"
    );
    cx.update(|_, app| view.update(app, |view, cx| view.set_tool(Tool::Underline, cx)));
    drag(cx, &view, (74.0, 66.0), &[(140.0, 66.0)]);
    let underline = colors(&notes(cx, &view), "Underline");
    assert_eq!(underline.len(), 1);
    assert_ne!(underline[0], Some(0xA6F06E), "underlines keep their own");
    let kept = saved(cx, &viewer, &dir.path().join("doc.pdf"));
    assert_eq!(
        colors(&kept, "Highlight"),
        [Some(0xFFFF00), Some(0xA6F06E)],
        "the file holds both colours"
    );
}

#[test]
fn a_right_click_recolours_a_highlight_in_one_undo_step() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let (viewer, cx, view) = marking(&mut cx, dir.path());
    cx.update(|_, app| viewer.update(app, |viewer, cx| viewer.toggle_tool(Tool::Highlight, cx)));
    drag(cx, &view, (74.0, 66.0), &[(140.0, 66.0)]);
    let id = notes(cx, &view).annots[0].id;
    right_click(cx, &view, (100.0, 66.0));
    let pointed = cx
        .update(|_, app| view.read(app).offer.as_ref().map(|offer| offer.what))
        .expect("a menu on the highlight");
    cx.update(|_, app| view.update(app, |view, cx| view.recolor_pointed(pointed, cx)));
    assert_eq!(
        cx.update(|_, app| view.read(app).aim),
        Some(Aim::Note(Pick::Annot { page: 0, id })),
        "the panel shows the highlight"
    );
    send(cx, &viewer, Change::Color(0xF9A8D4));
    assert_eq!(colors(&notes(cx, &view), "Highlight"), [Some(0xF9A8D4)]);
    cx.update(|_, app| view.update(app, |view, cx| view.undo(false, cx)));
    assert_eq!(
        colors(&notes(cx, &view), "Highlight"),
        [Some(0xFFFF00)],
        "one undo step"
    );
    cx.update(|_, app| view.update(app, |view, cx| view.undo(true, cx)));
    assert_eq!(colors(&notes(cx, &view), "Highlight"), [Some(0xF9A8D4)]);
    let kept = saved(cx, &viewer, &dir.path().join("doc.pdf"));
    assert_eq!(colors(&kept, "Highlight"), [Some(0xF9A8D4)], "saved");
}
