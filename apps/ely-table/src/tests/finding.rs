//! A find step's cell paints as found until other input.

use super::data::quiet;
use super::*;

/// "cat" in A1 and A2, next to each other.
const CATS: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
 xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0"
 xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.spreadsheet">
 <office:body><office:spreadsheet><table:table table:name="S">
 <table:table-row><table:table-cell><text:p>cat</text:p></table:table-cell></table:table-row>
 <table:table-row><table:table-cell><text:p>cat</text:p></table:table-cell></table:table-row>
 <table:table-row><table:table-cell><text:p>dog</text:p></table:table-cell></table:table-row>
 </table:table></office:spreadsheet></office:body>
</office:document>"#;

#[test]
fn neighbouring_found_cells_paint_as_found_until_the_box_closes() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((window, book)) = book(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    update(&mut cx, &book, |book, cx| book.new_from_text("cats.fods", CATS, cx));
    settle(&cx, |app| book.read(app).active_tab().is_some());
    quiet(&cx, &book);
    cx.update_window(window.into(), |_, window, app| book.update(app, |book, cx| book.on_find(&ely_office::FindReplace, window, cx)))
        .expect("the window lives");
    let query = cx.update(|app| book.read(app).core.finder.as_ref().expect("the finder").query.clone());
    cx.update(|app| query.update(app, |query, cx| query.set_text("cat", cx)));
    settle(&cx, |app| book.read(app).core.finder.as_ref().is_some_and(|finder| finder.all.len() == 2));
    quiet(&cx, &book);
    let found = |app: &gpui::App| book.read(app).active_tab().expect("a tab").view.read(app).selects_found();
    let step = |cx: &mut TestAppContext| {
        update(cx, &book, |book, cx| book.step(true, cx));
        settle(cx, |app| book.read(app).core.finder.as_ref().is_some_and(|finder| finder.current.is_some()));
        quiet(cx, &book);
    };
    assert!(!cx.update(|app| found(app)), "a count alone paints no match");
    step(&mut cx);
    assert!(cx.update(|app| found(app)), "the stepped-to cell paints as found");
    // Any other input makes the selection plain again.
    update(&mut cx, &book, |book, cx| book.run_active("cell.goto", &["A1:A2"], cx));
    quiet(&cx, &book);
    assert!(!cx.update(|app| found(app)), "a chosen range paints as found");
    step(&mut cx);
    assert!(cx.update(|app| found(app)), "a second step paints as found");
    cx.update_window(window.into(), |_, window, app| book.update(app, |book, cx| book.close_find(window, cx)))
        .expect("the window lives");
    assert!(!cx.update(|app| found(app)), "the closed box still paints its matches");
}
