//! Jumps and paragraph moves say whether they went anywhere.

use super::input::{open, paragraphs, saved};
use super::*;

const JUMPS: [&str; 7] = [
    "table.next",
    "table.previous",
    "note.next",
    "note.previous",
    "note.anchor",
    "bookmark.next",
    "bookmark.previous",
];

/// A text document holding `body`.
pub(super) fn text(body: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
 xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0"
 xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0"
 office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text">
 <office:body><office:text>{body}</office:text></office:body>
</office:document>"#
    )
}

/// Everything reported within a second of `from`.
pub(super) fn after(worker: &mut Worker, doc: &Doc, from: &Events) -> Events {
    let wait = std::time::Duration::from_secs(1);
    poll_until(worker, doc, from, wait, |_| false)
}

pub(super) fn is_modified(seen: &Events) -> bool {
    let mut states = seen.states.iter().rev();
    let last = states.find(|(name, _)| name == ".uno:ModifiedStatus");
    last.is_some_and(|(_, value)| value == "true")
}

#[test]
fn a_jump_with_nowhere_to_go_says_so_and_stays() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (_dir, mut worker, doc) = open(&text("<text:p>One</text:p><text:p>Two</text:p>"));
    click(&mut worker, &doc, 1500, 1500);
    let start = after(&mut worker, &doc, &Events::default());
    assert!(start.cursor.is_some(), "the caret shows");
    for jump in JUMPS {
        let error = worker.run(&doc, jump, &[]).expect_err(jump);
        assert!(crate::is_nothing(&error), "{jump}: {error}");
        let seen = after(&mut worker, &doc, &start);
        assert_eq!(seen.cursor, start.cursor, "{jump} moves nothing");
        assert!(!is_modified(&seen), "{jump} edits nothing");
    }
    // Shift with End selects the paragraph.
    worker
        .post_key(&doc, 0, 1029 | 0x1000)
        .expect("shift-end posts");
    after(&mut worker, &doc, &start);
    let picked = doc.selection_text(&mut worker).expect("the selection");
    assert!(!picked.trim().is_empty(), "some words are selected");
    for jump in JUMPS {
        worker.run(&doc, jump, &[]).expect_err(jump);
        let left = doc.selection_text(&mut worker).expect("the selection");
        assert_eq!(left, picked, "{jump} leaves the selection");
    }
}

#[test]
fn a_jump_leaves_several_selections_alone() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let body = "<text:p>pick one, pick two</text:p>\
                <text:p><text:bookmark text:name=\"B\"/>End</text:p>";
    let (_dir, mut worker, doc) = open(&text(body));
    click(&mut worker, &doc, 150, 150);
    let start = after(&mut worker, &doc, &Events::default());
    let all = ["pick", "false", "1", "256", "0", "1"];
    worker.run(&doc, "find.run", &all).expect("finds all");
    after(&mut worker, &doc, &start);
    let picked = doc.selection_text(&mut worker).expect("the selection");
    assert_eq!(picked.matches("pick").count(), 2, "{picked}");
    for jump in JUMPS {
        let error = worker.run(&doc, jump, &[]).expect_err(jump);
        assert!(crate::is_nothing(&error), "{jump}: {error}");
        let left = doc.selection_text(&mut worker).expect("the selection");
        assert_eq!(left, picked, "{jump} leaves both");
    }
}

#[test]
fn a_paragraph_at_the_edge_stays_and_changes_nothing() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = open(&text("<text:p>One</text:p><text:p>Two</text:p>"));
    click(&mut worker, &doc, 150, 150);
    let start = after(&mut worker, &doc, &Events::default());
    let error = worker.run(&doc, "paragraph.move_up", &[]);
    let error = error.expect_err("the first paragraph stays");
    assert!(crate::is_nothing(&error), "{error}");
    let seen = after(&mut worker, &doc, &start);
    assert!(!is_modified(&seen), "nothing moved, nothing to save");
    worker
        .run(&doc, "paragraph.move_down", &[])
        .expect("it moves down");
    let seen = after(&mut worker, &doc, &seen);
    assert!(is_modified(&seen), "a move is a change");
    let error = worker.run(&doc, "paragraph.move_down", &[]);
    let error = error.expect_err("the last paragraph stays");
    assert!(crate::is_nothing(&error), "{error}");
    let flat = saved(&dir, &mut worker, &doc, "moved.fodt");
    assert_eq!(paragraphs(&flat), ["Two", "One"]);
}

#[test]
fn a_table_jump_from_a_selection_selects_no_cells() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let row = |a: &str, b: &str| {
        format!(
            "<table:table-row><table:table-cell><text:p>{a}</text:p></table:table-cell>\
             <table:table-cell><text:p>{b}</text:p></table:table-cell></table:table-row>"
        )
    };
    let body = format!(
        "<text:p>Intro</text:p><table:table table:name=\"T\">\
         <table:table-column table:number-columns-repeated=\"2\"/>{}{}</table:table>\
         <text:p>End</text:p>",
        row("a", "b"),
        row("c", "d")
    );
    let (dir, mut worker, doc) = open(&text(&body));
    click(&mut worker, &doc, 150, 150);
    let start = after(&mut worker, &doc, &Events::default());
    // Shift with End selects the paragraph.
    worker
        .post_key(&doc, 0, 1029 | 0x1000)
        .expect("shift-end posts");
    after(&mut worker, &doc, &start);
    worker.run(&doc, "table.next", &[]).expect("it jumps");
    worker.post_key(&doc, 'x' as u32, 535).expect("x posts");
    let flat = saved(&dir, &mut worker, &doc, "typed.fodt");
    assert_eq!(paragraphs(&flat), ["Intro", "xa", "b", "c", "d", "End"]);
}
