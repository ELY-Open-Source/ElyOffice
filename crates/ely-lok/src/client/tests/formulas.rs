//! #271: formulas listed, inserted and changed by their place.

use std::path::Path;

use super::analysis::steps;
use super::independent::read_with;
use super::input::{open, saved};
use super::*;
use crate::review;

const TEXT: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
 xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text">
 <office:body><office:text><text:p>first line</text:p><text:p>second line</text:p></office:text></office:body>
</office:document>"#;

/// Shift and the right arrow.
const EXTEND: i32 = 4096 | 1027;

fn listed(worker: &mut Worker, doc: &Doc) -> Vec<String> {
    let json = worker.values(doc, review::FORMULAS).expect("the formulas");
    let read = review::formulas(&json).expect("the formulas parse");
    read.into_iter().map(|it| it.expect("it runs")).collect()
}

fn lines(worker: &mut Worker, doc: &Doc) -> Vec<String> {
    let json = worker.values(doc, review::BODY).expect("the body");
    let read = review::body(&json).expect("the body parses");
    read.into_iter().map(|it| it.text).collect()
}

/// Inserts, or with `index` sets; `after` empty means the end.
fn put(
    worker: &mut Worker,
    doc: &Doc,
    formula: &str,
    after: &str,
    index: &str,
) -> std::io::Result<()> {
    worker.run(doc, "text.formula", &[formula, after, index])
}

/// Each saved frame's width, height and place on its line.
fn frames(xml: &str) -> Vec<[String; 3]> {
    xml.split("<draw:frame ")
        .skip(1)
        .map(|frame| {
            let tag = frame.split('>').next().expect("a tag");
            ["svg:width=\"", "svg:height=\"", "svg:y=\""].map(|name| {
                tag.split(name)
                    .nth(1)
                    .and_then(|rest| rest.split('"').next())
                    .unwrap_or_default()
                    .to_owned()
            })
        })
        .collect()
}

#[test]
fn formulas_go_in_by_place_and_leave_the_selection() {
    if install().is_none() {
        return eprintln!("SKIP: no pinned LOK build");
    }
    let (dir, mut worker, doc) = open(TEXT);
    for _ in 0..5 {
        worker.post_key(&doc, 0, EXTEND).expect("a key");
    }
    let start = std::time::Instant::now();
    while doc.selection_text(&mut worker).expect("the selection") != "first" {
        assert!(start.elapsed() < HANG, "five letters get selected");
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let before = steps(&mut worker, &doc);
    put(&mut worker, &doc, "a over b", "", "").expect("at the end");
    put(&mut worker, &doc, "x^2", "first", "").expect("after a match");
    assert_eq!(listed(&mut worker, &doc), ["x^2", "a over b"]);
    let body = lines(&mut worker, &doc);
    assert_eq!(body.len(), 4, "a paragraph each: {body:?}");
    assert_eq!((&*body[0], &*body[2]), ("first line", "second line"));
    assert_eq!(steps(&mut worker, &doc), before + 2, "one step each");
    let kept = doc.selection_text(&mut worker).expect("the selection");
    assert_eq!(kept, "first", "the selection stays");

    put(&mut worker, &doc, "y", "zebra", "").expect_err("no such text");
    assert_eq!(lines(&mut worker, &doc), body, "a refusal changes nothing");
    assert_eq!(steps(&mut worker, &doc), before + 2, "nor adds a step");

    // One typed into the same document sits the same.
    worker
        .run(&doc, "formula.insert", &["a over b"])
        .expect("a typed one");
    let shapes = frames(&saved(&dir, &mut worker, &doc, "out.fodt"));
    assert_eq!(shapes.len(), 3, "{shapes:?}");
    assert!(shapes[0].iter().all(|it| !it.is_empty()), "{shapes:?}");
    assert_eq!(shapes[0], shapes[2], "typed, then inserted: {shapes:?}");

    for _ in 0..3 {
        worker.run(&doc, "edit.undo", &[]).expect("undone");
    }
    assert_eq!(lines(&mut worker, &doc), ["first line", "second line"]);
    for _ in 0..2 {
        worker.run(&doc, "edit.redo", &[]).expect("redone");
    }
    assert_eq!(listed(&mut worker, &doc), ["x^2", "a over b"]);
}

#[test]
fn a_formula_from_word_is_set_by_its_number() {
    let Some(install) = install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut worker = Worker::spawn(&install, &dir.path().join("profile")).expect("the worker");
    let source =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/office/formulas.docx");
    let doc = worker.load(&crate::file_url(&source)).expect("loads");
    let was = listed(&mut worker, &doc);
    assert_eq!(was.len(), 24, "{was:?}");
    assert!(was[0].contains("over"), "the first in order: {was:?}");
    for index in ["0", "25"] {
        put(&mut worker, &doc, "z", "", index).expect_err("no such formula");
    }
    let before = steps(&mut worker, &doc);
    put(&mut worker, &doc, "c over d", "", "1").expect("the first is set");
    assert_eq!(steps(&mut worker, &doc), before + 1, "one step");
    let now = listed(&mut worker, &doc);
    assert_eq!((&*now[0], &now[1..]), ("c over d", &was[1..]));
    let out = dir.path().join("out.docx");
    doc.save_as(&mut worker, &crate::file_url(&out), "docx")
        .expect("saves");
    read_with("ooxml_word.py", &out, "formula-edited");
    worker.run(&doc, "edit.undo", &[]).expect("undone");
    assert_eq!(listed(&mut worker, &doc), was, "undone in its place");
    worker.run(&doc, "edit.redo", &[]).expect("redone");
    assert_eq!(listed(&mut worker, &doc), now, "and done again");
}

#[test]
fn a_recorded_set_marks_only_the_old_formula() {
    if install().is_none() {
        return eprintln!("SKIP: no pinned LOK build");
    }
    // As typing one does: the new one carries no mark.
    for (answer, want) in [
        ("track.accept_all", &["c", "b"][..]),
        ("track.reject_all", &["a", "c", "b"]),
    ] {
        let (_dir, mut worker, doc) = open(TEXT);
        put(&mut worker, &doc, "a", "first", "").expect("one");
        put(&mut worker, &doc, "b", "", "").expect("another");
        worker.run(&doc, "track.toggle", &[]).expect("recording");
        put(&mut worker, &doc, "c", "", "1").expect("set");
        assert_eq!(listed(&mut worker, &doc), ["c", "b"], "the old one hides");
        put(&mut worker, &doc, "d", "", "2").expect("numbers skip the old one");
        assert_eq!(listed(&mut worker, &doc), ["c", "d"]);
        worker.run(&doc, "edit.undo", &[]).expect("undone");
        worker.run(&doc, answer, &[]).expect(answer);
        assert_eq!(listed(&mut worker, &doc), want, "{answer}");
    }
}
