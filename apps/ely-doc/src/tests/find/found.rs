//! R27.4b: a step's match keeps the accent while selected.

use ely_office::{FindReplace, prelude::*};
use gpui::{Entity, TestAppContext};

use super::{finder, total};
use crate::docs::Docs;
use crate::tests::{blank, docs, settle, type_into, with_window};

/// Whether the selection paints as a step match.
fn marked(cx: &TestAppContext, docs: &Entity<Docs>) -> bool {
    cx.update(|app| {
        docs.read(app)
            .active_tab()
            .expect("a tab")
            .view
            .read(app)
            .selects_found()
    })
}

/// Steps forward and waits for the match to land.
fn step(cx: &mut TestAppContext, docs: &Entity<Docs>) {
    cx.update(|app| docs.update(app, |docs, cx| docs.step(true, cx)));
    settle(cx, |app| {
        docs.read(app)
            .core
            .finder
            .as_ref()
            .is_some_and(|finder| finder.current.is_some())
    });
    settle(cx, |app| {
        docs.read(app)
            .active_tab()
            .expect("a tab")
            .view
            .read(app)
            .selects_found()
    });
}

#[test]
fn a_step_match_takes_the_accent_until_the_selection_moves() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    blank(&mut cx, &docs);
    type_into(&mut cx, &docs, "cat dog cat");
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_find(&FindReplace, window, cx)
    });
    let query = finder(&cx, &docs, |finder| finder.query.clone());
    cx.update(|app| query.update(app, |query, cx| query.set_text("cat", cx)));
    settle(&cx, |app| total(app, &docs) == Some(2));
    assert!(!marked(&cx, &docs), "a count alone marks nothing");
    step(&mut cx, &docs);
    // A new query drops the mark.
    cx.update(|app| query.update(app, |query, cx| query.set_text("dog", cx)));
    assert!(!marked(&cx, &docs), "a changed query ends the mark");
    settle(&cx, |app| total(app, &docs) == Some(1));
    step(&mut cx, &docs);
    // The caret moves off: the selection is the user's again.
    cx.update(|app| {
        let docs = docs.read(app);
        let doc = docs.active_tab().expect("a tab").doc.clone();
        docs.core
            .worker
            .lock()
            .expect("the worker lock")
            .post_key(&doc, 0, 1027)
            .expect("right posts");
    });
    settle(&cx, |app| {
        !docs
            .read(app)
            .active_tab()
            .expect("a tab")
            .view
            .read(app)
            .selects_found()
    });
    // A hand selection of it stays plain.
    cx.update(|app| {
        let docs = docs.read(app);
        let doc = docs.active_tab().expect("a tab").doc.clone();
        let mut worker = docs.core.worker.lock().expect("the worker lock");
        // Left to the word's end, then back over it.
        for key in [1026, 1026 | 4096, 1026 | 4096, 1026 | 4096] {
            worker.post_key(&doc, 0, key).expect("left posts");
        }
    });
    settle(&cx, |app| {
        docs.read(app)
            .active_tab()
            .expect("a tab")
            .view
            .read(app)
            .selection()
            .len()
            == 1
    });
    assert!(
        !marked(&cx, &docs),
        "a hand selection of the old match stays plain"
    );
    // Back on the match, its number is told again.
    settle(&cx, |app| {
        (docs.read(app).core.finder.as_ref()).is_some_and(|finder| finder.current == Some(0))
    });
    step(&mut cx, &docs);
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.close_find(window, cx)
    });
    assert!(!marked(&cx, &docs), "closing the finder ends the mark");
}

#[test]
fn a_wrapped_match_takes_the_accent_until_it_grows_or_the_options_change() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    blank(&mut cx, &docs);
    // Longer than a line: the match wraps onto a second.
    let long = "a".repeat(140);
    type_into(&mut cx, &docs, &format!("{long} end"));
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_find(&FindReplace, window, cx)
    });
    let query = finder(&cx, &docs, |finder| finder.query.clone());
    cx.update(|app| query.update(app, |query, cx| query.set_text(&long, cx)));
    settle(&cx, |app| total(app, &docs) == Some(1));
    step(&mut cx, &docs);
    let lines = cx.update(|app| {
        docs.read(app)
            .active_tab()
            .expect("a tab")
            .view
            .read(app)
            .selection()
            .len()
    });
    assert!(lines >= 2, "the match wraps: {lines} lines");
    // Shift+Right grows the second line; the first stays.
    cx.update(|app| {
        let docs = docs.read(app);
        let doc = docs.active_tab().expect("a tab").doc.clone();
        docs.core
            .worker
            .lock()
            .expect("the worker lock")
            .post_key(&doc, 0, 1027 | 4096)
            .expect("shift-right posts");
    });
    settle(&cx, |app| {
        !docs
            .read(app)
            .active_tab()
            .expect("a tab")
            .view
            .read(app)
            .selects_found()
    });
    step(&mut cx, &docs);
    // A changed option recounts: the step's mark goes.
    cx.update(|app| {
        docs.update(app, |docs, cx| {
            docs.core.finder.as_mut().expect("open").options.case = true;
            docs.count_matches(cx);
        })
    });
    assert!(!marked(&cx, &docs), "a recount ends the mark");
}

#[test]
fn a_closed_finds_late_answer_counts_for_nothing() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    blank(&mut cx, &docs);
    type_into(&mut cx, &docs, "cat dog cat");
    // Count "cat", close and reopen before its answer lands.
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_find(&FindReplace, window, cx);
        let query = docs.core.finder.as_ref().expect("the finder").query.clone();
        query.update(cx, |query, cx| query.set_text("cat", cx));
    });
    assert_eq!(
        finder(&cx, &docs, |finder| finder.pending.len()),
        1,
        "the count is asked"
    );
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.close_find(window, cx);
        docs.on_find(&FindReplace, window, cx);
        let pending = &docs.core.finder.as_ref().expect("the finder").pending;
        assert!(
            pending.len() == 1 && !pending[0].1,
            "the old count waits, void"
        );
        let query = docs.core.finder.as_ref().expect("the finder").query.clone();
        query.update(cx, |query, cx| query.set_text("dog", cx));
    });
    settle(&cx, |app| total(app, &docs) == Some(1));
    assert!(!marked(&cx, &docs), "a count marks nothing");
}

#[test]
fn a_find_left_for_another_tab_keeps_its_late_answer_void() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let a = blank(&mut cx, &docs);
    type_into(&mut cx, &docs, "cat dog cat");
    let b = blank(&mut cx, &docs);
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.show_tab(a, window, cx);
        docs.on_find(&FindReplace, window, cx);
        let query = docs.core.finder.as_ref().expect("the finder").query.clone();
        query.update(cx, |query, cx| query.set_text("cat", cx));
    });
    // Find on B, back on A, before A's count.
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.show_tab(b, window, cx);
        docs.on_find(&FindReplace, window, cx);
        docs.show_tab(a, window, cx);
        docs.on_find(&FindReplace, window, cx);
        let pending = &docs.core.finder.as_ref().expect("the finder").pending;
        assert!(
            pending.len() == 1 && !pending[0].1,
            "A's old count waits, void"
        );
    });
}
