//! Show Note draws a note's box in tiles (R27.109).

use super::analysis::skip;
use super::rules::row;
use super::sheet::open_book;
use super::*;

/// One sheet with a word in A1.
fn book() -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
 xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0"
 xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.spreadsheet">
 <office:body><office:spreadsheet><table:table table:name="S">{}</table:table></office:spreadsheet></office:body>
</office:document>"#,
        row(&["Item"])
    )
}

#[test]
fn a_shown_note_draws_its_box_and_hiding_takes_it_away() {
    if skip() {
        return;
    }
    let (_dir, mut worker, doc) = open_book(&book());
    worker.run(&doc, "cell.goto", &["B2"]).expect("marks");
    worker
        .run(&doc, "comment.insert", &["Check Q4 total"])
        .expect("adds a note");
    let area = |worker: &mut Worker| {
        doc.paint_tile(worker, (0, 0, 7680, 3840), (256, 128))
            .expect("the cells paint")
            .pixels
    };
    let hidden = area(&mut worker);
    worker.run(&doc, "cell.goto", &["B2"]).expect("marks");
    worker.run(&doc, "note.show", &[]).expect("shows the note");
    assert_ne!(area(&mut worker), hidden, "the note's box draws beside B2");
    let again = worker
        .run(&doc, "note.show", &[])
        .expect_err("a shown note shows already");
    assert!(
        crate::is_nothing(&again),
        "nothing changed, not a failure: {again}"
    );
    worker.run(&doc, "note.hide", &[]).expect("hides the note");
    let again = worker
        .run(&doc, "note.hide", &[])
        .expect_err("a hidden note hides already");
    assert!(
        crate::is_nothing(&again),
        "nothing changed, not a failure: {again}"
    );
    assert_eq!(area(&mut worker), hidden, "hiding takes the box away");
}
