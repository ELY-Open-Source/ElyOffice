//! #256: a right-to-left sheet keeps its headers on the right.

use super::*;

/// One right-to-left sheet with a cell in A1.
const RTL: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
 xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0"
 xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0"
 xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.spreadsheet">
 <office:automatic-styles><style:style style:name="Rtl" style:family="table"><style:table-properties style:writing-mode="rl-tb"/></style:style></office:automatic-styles>
 <office:body><office:spreadsheet><table:table table:name="S" table:style-name="Rtl">
 <table:table-row><table:table-cell><text:p>مرحبا</text:p></table:table-cell></table:table-row>
 </table:table></office:spreadsheet></office:body>
</office:document>"#;

#[test]
fn a_right_to_left_sheet_puts_column_a_and_the_row_numbers_at_the_right() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((_, book)) = book(&mut cx, dir.path()) else {
        return eprintln!("SKIP: no LOK build");
    };
    update(&mut cx, &book, |book, cx| {
        book.new_from_text("rtl.fods", RTL, cx)
    });
    settle(&cx, |app| {
        book.read(app)
            .active_tab()
            .is_some_and(|tab| tab.view.read(app).mirrored() && tab.view.read(app).settled())
    });
    let mut shown = drawn(&mut cx, &book);
    shown.update(|window, app| book.update(app, |book, cx| book.own_window(window, cx)));
    for _ in 0..3 {
        shown.update(|window, _| window.refresh());
        shown.run_until_parked();
    }
    let (origin, (width, _)) = cx.update(|app| {
        let view = book.read(app).active_tab().expect("a tab").view.read(app);
        (view.origin(), view.viewport())
    });
    assert!(width > 0.0, "the sheet is drawn");
    let right = origin.x + gpui::px(width);
    let mut bounds = |selector: &'static str| shown.debug_bounds(selector).expect(selector);
    let (a, b) = (bounds("table-column-0"), bounds("table-column-1"));
    assert!(
        (a.right() - right).abs() < gpui::px(1.0),
        "A ends at the right: {a:?}, {right:?}"
    );
    assert!(
        b.right() <= a.left() + gpui::px(1.0),
        "B is left of A: {b:?}"
    );
    let (row, corner) = (bounds("table-row-0"), bounds("table-select-all"));
    assert!(
        row.left() >= right - gpui::px(1.0),
        "row numbers right of the sheet: {row:?}"
    );
    assert!(
        corner.left() >= a.right() - gpui::px(1.0),
        "the corner too: {corner:?}"
    );
}
