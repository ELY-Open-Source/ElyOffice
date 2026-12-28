//! The jumps and the moves in a drawn window.

use gpui::{App, Entity, TestAppContext};

use super::*;
use crate::props::bar_tests::{frames, typed};
use crate::tests::{settle, settled, type_into, with_window};

/// Two each of tables, footnotes and bookmarks.
const MARKED: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
 xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0"
 xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0"
 office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text">
 <office:body><office:text>
  <text:p>Intro</text:p>
  <text:p>First<text:note text:id="ftn1" text:note-class="footnote"><text:note-citation>1</text:note-citation><text:note-body><text:p>Note one</text:p></text:note-body></text:note></text:p>
  <table:table table:name="T1"><table:table-column/><table:table-row><table:table-cell><text:p>Cell1</text:p></table:table-cell></table:table-row></table:table>
  <text:p><text:bookmark text:name="MarkOne"/>Middle</text:p>
  <table:table table:name="T2"><table:table-column/><table:table-row><table:table-cell><text:p>Cell2</text:p></table:table-cell></table:table-row></table:table>
  <text:p>Second<text:note text:id="ftn2" text:note-class="footnote"><text:note-citation>2</text:note-citation><text:note-body><text:p>Note two</text:p></text:note-body></text:note></text:p>
  <text:p><text:bookmark text:name="MarkTwo"/>Last</text:p>
 </office:text></office:body>
</office:document>"#;

fn body(cx: &mut TestAppContext, docs: &Entity<Docs>) -> Vec<String> {
    settled(cx, docs);
    let (worker, doc) = cx.update(|app| {
        let docs = docs.read(app);
        let doc = docs.active_tab().expect("a tab").doc.clone();
        (docs.core.worker.clone(), doc)
    });
    let json = worker
        .lock()
        .expect("the worker lock")
        .values(&doc, ely_lok::review::BODY)
        .expect("the body reads");
    let body = ely_lok::review::body(&json).expect("the body parses");
    body.into_iter().map(|p| p.text).collect()
}

#[test]
fn chords_move_the_paragraph_and_one_undo_returns_it() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((docs, mut shown)) = typed(&mut cx, dir.path(), "One") else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    shown.simulate_keystrokes("enter");
    type_into(&mut cx, &docs, "Two");
    assert_eq!(body(&mut cx, &docs), ["One", "Two"]);
    shown.simulate_keystrokes("alt-shift-up");
    assert_eq!(body(&mut cx, &docs), ["Two", "One"]);
    cx.update(|app| docs.update(app, |docs, cx| docs.run_active("edit.undo", &[], cx)));
    assert_eq!(body(&mut cx, &docs), ["One", "Two"], "one step back");
    shown.simulate_keystrokes("alt-shift-up");
    shown.simulate_keystrokes("alt-shift-down");
    assert_eq!(body(&mut cx, &docs), ["One", "Two"]);
}

#[test]
fn menu_jumps_go_and_return_or_say_there_is_nowhere() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((docs, mut shown)) = typed(&mut cx, dir.path(), "Words") else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let root = crate::tests::words::rooted(&mut cx, &docs);
    let jumps = |app: &App| -> Vec<Box<dyn Action>> {
        let MenuItem::Submenu(menu) = menu(app) else {
            panic!("the jumps are a submenu");
        };
        let actions = menu.items.into_iter().filter_map(|item| match item {
            MenuItem::Action { action, .. } => Some(action),
            _ => None,
        });
        actions.collect()
    };
    let back = |app: &App| docs.read(app).back.len();
    let nowhere = cx.update(|app| Docs::text(app, "doc.nav.nowhere", &[]));
    let told = |app: &App| {
        let toasts = root.read(app).toasts(app);
        toasts.iter().any(|(text, _)| *text == nowhere)
    };
    let actions = cx.update(|app| jumps(app));
    assert_eq!(actions.len(), 7);
    for action in actions {
        shown.update(|window, app| window.dispatch_action(action, app));
        settled(&cx, &docs);
    }
    settle(&cx, |app| told(app));
    assert_eq!(cx.update(|app| back(app)), 0, "Back has nowhere to return");

    let blank = cx.update(|app| docs.read(app).core.active());
    let path = dir.path().join("marked.fodt");
    std::fs::write(&path, MARKED).expect("the file writes");
    with_window(&mut cx, &docs, |docs, _, cx| {
        docs.open_file(path.clone(), cx)
    });
    let cursor = |app: &App| {
        let docs = docs.read(app);
        docs.active_tab()
            .and_then(|tab| tab.view.read(app).cursor())
    };
    settle(&cx, |app| {
        docs.read(app).core.active() != blank && cursor(app).is_some()
    });
    settled(&cx, &docs);
    frames(&mut shown);
    shown.update(|window, app| {
        let docs = docs.read(app);
        let view = &docs.active_tab().expect("a tab").view;
        let focus = view.read(app).focus_handle().clone();
        window.focus(&focus, app);
    });
    frames(&mut shown);
    let start = cx.update(|app| cursor(app));
    // Into the note and out again: the anchor jump twice.
    for (done, at) in [0, 1, 2, 3, 4, 4, 5, 6].into_iter().enumerate() {
        let action = cx.update(|app| jumps(app)).swap_remove(at);
        let (name, was) = (action.name(), cx.update(|app| cursor(app)));
        shown.update(|window, app| window.dispatch_action(action, app));
        settle(&cx, |app| back(app) == done + 1);
        settle(&cx, |app| cursor(app) != was);
        settled(&cx, &docs);
        log::info!("test: {name} went");
    }
    for _ in 0..8 {
        shown.update(|window, app| {
            window.dispatch_action(Box::new(crate::navigate::GoBack), app);
        });
        shown.run_until_parked();
    }
    assert_eq!(cx.update(|app| back(app)), 0);
    let line = |at: Option<(i32, i32, i32, i32)>| at.map(|at| at.1);
    settle(&cx, |app| line(cursor(app)) == line(start));
}
