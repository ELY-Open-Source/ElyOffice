//! #256: a right-to-left sheet's tiles come screen-oriented.

use std::path::Path;

use super::analysis::skip;
use super::sheet::open_book;
use super::*;

/// Sheet S right to left, T left to right.
pub(crate) fn book() -> String {
    let table = |name: &str, style: &str| {
        format!(
            r#"<table:table table:name="{name}" table:style-name="{style}"><table:table-row><table:table-cell table:style-name="Red"/><table:table-cell table:style-name="Blue"/></table:table-row></table:table>"#
        )
    };
    format!(
        r##"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
 xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0"
 xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0"
 xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0"
 xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0"
 office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.spreadsheet">
 <office:automatic-styles>
  <style:style style:name="Rtl" style:family="table"><style:table-properties style:writing-mode="rl-tb"/></style:style>
  <style:style style:name="Ltr" style:family="table"><style:table-properties style:writing-mode="lr-tb"/></style:style>
  <style:style style:name="Red" style:family="table-cell"><style:table-cell-properties fo:background-color="#ff0000"/></style:style>
  <style:style style:name="Blue" style:family="table-cell"><style:table-cell-properties fo:background-color="#0000ff"/></style:style>
 </office:automatic-styles>
 <office:body><office:spreadsheet>{}{}</office:spreadsheet></office:body>
</office:document>"##,
        table("S", "Rtl"),
        table("T", "Ltr")
    )
}

/// The colour at `x` in the tile's first row.
fn colour(tile: &Tile, x: usize) -> &'static str {
    // A row is 256 twips, 17 pixels here; its middle.
    let at = (8 * 256 + x) * 4;
    match tile.pixels[at..at + 3] {
        [b, g, r] if r > 200 && g < 60 && b < 60 => "red",
        [b, g, r] if b > 200 && r < 60 && g < 60 => "blue",
        _ => "other",
    }
}

/// The (0, 0) tile of the shown sheet.
fn first_tile(worker: &mut Worker, doc: &Doc) -> Tile {
    doc.paint_tile(worker, (0, 0, 3840, 3840), (256, 256))
        .expect("the tile paints")
}

/// Waits until sheet `part` shows.
fn shown(worker: &mut Worker, doc: &Doc, part: usize) {
    let deadline = std::time::Instant::now() + HANG;
    while doc.sheets(worker).expect("the sheets").current != part {
        assert!(std::time::Instant::now() < deadline, "sheet {part} shows");
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

#[test]
fn a_right_to_left_sheet_reports_and_paints_its_tiles_flipped() {
    if skip() {
        return;
    }
    let (_dir, mut worker, doc) = open_book(&book());
    let sheets = doc.sheets(&mut worker).expect("the sheets");
    let rtl: Vec<bool> = sheets.list.iter().map(|sheet| sheet.rtl).collect();
    assert_eq!(rtl, [true, false], "S is right to left, T is not");
    shown(&mut worker, &doc, 0);
    // Red column A ends the tile; blue B precedes it.
    let tile = first_tile(&mut worker, &doc);
    assert!(tile.rtl, "the tile was flipped back");
    let seen = [215, 128, 40].map(|x| colour(&tile, x));
    assert_eq!(seen, ["red", "blue", "other"], "A1 at the right end");
    worker.run(&doc, "cell.goto", &["T!A1"]).expect("goes to T");
    shown(&mut worker, &doc, 1);
    let tile = first_tile(&mut worker, &doc);
    assert!(!tile.rtl, "a left-to-right sheet's tile stays");
    let seen = [40, 128, 215].map(|x| colour(&tile, x));
    assert_eq!(seen, ["red", "blue", "other"], "A1 at the left end");
}

#[test]
fn an_xlsx_right_to_left_view_reads_as_rtl() {
    let Some(install) = install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut worker = Worker::spawn(&install, &dir.path().join("profile")).expect("the worker");
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/table/rtl.xlsx");
    let doc = worker.load(&crate::file_url(&fixture)).expect("loads");
    let sheets = doc.sheets(&mut worker).expect("the sheets");
    let read: Vec<(&str, bool)> = sheets
        .list
        .iter()
        .map(|sheet| (sheet.name.as_str(), sheet.rtl))
        .collect();
    assert_eq!(read, [("RTL", true), ("LTR", false)]);
}
