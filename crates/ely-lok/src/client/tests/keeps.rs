//! What a command must leave alone, and says it did.

use super::input::{open, paragraphs, saved};
use super::jumps::{after, is_modified, text};
use super::*;

const CASES: [&str; 5] = [
    "format.case_upper",
    "format.case_lower",
    "format.case_title",
    "format.case_sentence",
    "format.case_toggle",
];

fn types(worker: &mut Worker, doc: &Doc, words: &str) {
    for ch in words.chars() {
        worker.post_key(doc, ch as u32, 0).expect("a key posts");
    }
}

#[test]
fn text_without_case_stays_and_leaves_nothing_to_save() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (_dir, mut worker, doc) = open(&text("<text:p>123 456</text:p>"));
    click(&mut worker, &doc, 150, 150);
    worker.run(&doc, "edit.select_all", &[]).expect("selects");
    let start = after(&mut worker, &doc, &Events::default());
    for case in CASES {
        let error = worker.run(&doc, case, &[]).expect_err(case);
        assert!(crate::is_nothing(&error), "{case}: {error}");
        let seen = after(&mut worker, &doc, &start);
        assert!(!is_modified(&seen), "{case} leaves nothing to save");
    }

    let (dir, mut worker, doc) = open(&text("<text:p>one two</text:p>"));
    click(&mut worker, &doc, 150, 150);
    worker.run(&doc, "edit.select_all", &[]).expect("selects");
    let start = after(&mut worker, &doc, &Events::default());
    worker
        .run(&doc, "format.case_upper", &[])
        .expect("letters change");
    assert!(is_modified(&after(&mut worker, &doc, &start)));
    let flat = saved(&dir, &mut worker, &doc, "upper.fodt");
    assert_eq!(paragraphs(&flat), ["ONE TWO"]);
}

#[test]
fn fields_that_stay_leave_nothing_to_save() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let body = "<text:p>Pages: <text:page-count>1</text:page-count></text:p>";
    for body in ["<text:p>No fields</text:p>", body] {
        let (_dir, mut worker, doc) = open(&text(body));
        click(&mut worker, &doc, 150, 150);
        let start = after(&mut worker, &doc, &Events::default());
        let error = worker.run(&doc, "field.update_all", &[]);
        let error = error.expect_err("nothing to update");
        assert!(crate::is_nothing(&error), "{error}");
        let seen = after(&mut worker, &doc, &start);
        assert!(!is_modified(&seen), "nothing to save: {body}");
    }
}

#[test]
fn a_clock_that_moved_on_is_a_change() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let body = "<text:p>At <text:time text:fixed=\"false\" \
                style:data-style-name=\"T\">00:00:00</text:time></text:p>";
    let flat = text(body).replace(
        "<office:body>",
        "<office:automatic-styles>\
         <number:time-style style:name=\"T\"><number:hours number:style=\"long\"/>\
         <number:text>:</number:text><number:minutes number:style=\"long\"/>\
         <number:text>:</number:text><number:seconds number:style=\"long\"/>\
         </number:time-style></office:automatic-styles><office:body>",
    );
    let flat = flat.replace(
        "office:version",
        "xmlns:style=\"urn:oasis:names:tc:opendocument:xmlns:style:1.0\" \
         xmlns:number=\"urn:oasis:names:tc:opendocument:xmlns:datastyle:1.0\" office:version",
    );
    let (_dir, mut worker, doc) = open(&flat);
    click(&mut worker, &doc, 150, 150);
    let start = after(&mut worker, &doc, &Events::default());
    // The clock shows seconds, and more than one passed.
    let start = after(&mut worker, &doc, &start);
    worker
        .run(&doc, "field.update_all", &[])
        .expect("the time moved on");
    let seen = after(&mut worker, &doc, &start);
    assert!(is_modified(&seen), "new words to save");
}

#[test]
fn toggling_case_after_a_tracked_replacement_keeps_both_changes() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = open(&text("<text:p>One</text:p>"));
    click(&mut worker, &doc, 150, 150);
    worker.run(&doc, "track.toggle", &[]).expect("tracks");
    worker.run(&doc, "edit.select_all", &[]).expect("selects");
    // The caret ends after a mark, in no word.
    types(&mut worker, &doc, "Two!");
    let changes = |worker: &mut Worker, name: &str| {
        let flat = saved(&dir, worker, &doc, name);
        ["<text:deletion>", "<text:insertion>"].map(|mark| flat.matches(mark).count())
    };
    assert_eq!(changes(&mut worker, "typed.fodt"), [1, 1]);
    let toggled = worker.run(&doc, "format.case_toggle", &[]);
    if let Err(error) = toggled {
        assert!(crate::is_nothing(&error), "{error}");
    }
    assert_eq!(changes(&mut worker, "kept.fodt"), [1, 1]);
}

#[test]
fn new_margins_keep_the_gutter() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let flat = text("<text:p>Bound</text:p>")
        .replace(
            "office:version",
            "xmlns:style=\"urn:oasis:names:tc:opendocument:xmlns:style:1.0\" \
             xmlns:fo=\"urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0\" \
             xmlns:loext=\"urn:org:documentfoundation:names:experimental:office:xmlns:loext:1.0\" \
             office:version",
        )
        .replace(
            "<office:body>",
            "<office:automatic-styles><style:page-layout style:name=\"P\">\
             <style:page-layout-properties fo:page-width=\"8.5in\" fo:page-height=\"11in\" \
             fo:margin-left=\"1.5in\" fo:margin-right=\"1in\" fo:margin-top=\"1in\" \
             fo:margin-bottom=\"1in\" loext:margin-gutter=\"0.5in\"/></style:page-layout>\
             </office:automatic-styles><office:master-styles><style:master-page \
             style:name=\"Standard\" style:page-layout-name=\"P\"/></office:master-styles>\
             <office:body>",
        );
    let (dir, mut worker, doc) = open(&flat);
    click(&mut worker, &doc, 150, 150);
    let gutter = |flat: &str| flat.contains("loext:margin-gutter=\"0.5in\"");
    let before = saved(&dir, &mut worker, &doc, "before.fodt");
    assert!(gutter(&before), "the file has a gutter");
    worker
        .run(&doc, "page.margins", &["1270", "1270", "1270", "1270"])
        .expect("narrow margins");
    let set = saved(&dir, &mut worker, &doc, "set.fodt");
    // ODF writes the gutter into the left margin too.
    assert!(set.contains("fo:margin-left=\"1in\""), "narrow now");
    assert!(set.contains("fo:margin-right=\"0.5in\""), "narrow now");
    assert!(gutter(&set), "the gutter stays");
}
