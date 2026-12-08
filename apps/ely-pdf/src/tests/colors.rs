//! #212: highlights take a chosen colour; a right-click recolours.

use ely_office::{Saving as _, Tabs as _};
use ely_pdf_engine::Worker;
use gpui::{Entity, Modifiers, MouseButton, TestAppContext, VisualTestContext};

use super::input::over;
use super::notes::{drag, marking, notes};
use super::{frames, settle};
use crate::annotate::Pick;
use crate::content::{Aim, Tool};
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

/// Saves in place; page one, read from the file.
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

/// Clicks swatch `at` of a palette `columns` wide.
fn pick_swatch(
    cx: &mut VisualTestContext,
    palette: &'static str,
    columns: usize,
    count: usize,
    at: usize,
) {
    frames(cx);
    let bounds = cx.debug_bounds(palette).expect("the palette");
    let rows = count.div_ceil(columns);
    let (column, row) = (at % columns, at / columns);
    let x = bounds.left() + bounds.size.width * ((column as f32 + 0.5) / columns as f32);
    let y = bounds.top() + bounds.size.height * ((row as f32 + 0.5) / rows as f32);
    cx.simulate_click(gpui::point(x, y), Modifiers::none());
    frames(cx);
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
    let store = ely_platform::settings::Store::at(dir.path().join("settings.json"));
    cx.update(|_, app| ely_ui::settings::highlight::keep_in(store.clone(), app));
    frames(cx);
    let swatch = cx.debug_bounds("pdf-highlight-color").expect("the swatch");
    cx.simulate_click(swatch.center(), Modifiers::none());
    pick_swatch(cx, "pdf-highlight-palette", 6, 6, 1);
    settle(cx, |_| {
        ely_ui::settings::highlight::load(&store).ok().flatten() == Some(0xA6F06E)
    });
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
    frames(cx);
    let item = cx.debug_bounds("menu-row-Change Color…").expect("the menu");
    cx.simulate_click(item.center(), Modifiers::none());
    frames(cx);
    assert_eq!(
        cx.update(|_, app| view.read(app).aim),
        Some(Aim::Note(Pick::Annot { page: 0, id })),
        "the panel shows the highlight"
    );
    pick_swatch(cx, "pdf-note-color", 5, 6, 3);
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
