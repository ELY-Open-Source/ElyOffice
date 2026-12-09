//! Dialogs asked over one document write into no other (R27.44).

use ely_office::prelude::*;
use gpui::{App, Entity, TestAppContext};

use crate::actions::{Dialog, Over};
use crate::docs::Docs;
use crate::tests::{blank, docs, settle, settled, with_window};

/// Opens `make`'s dialog over the front tab.
pub(crate) fn open_over(docs: &mut Docs, cx: &App, make: impl FnOnce(Over) -> Dialog) -> Over {
    let over = docs.front(cx).expect("a document in front");
    docs.dialog = Some(make(over.clone()));
    over
}

/// The open dialog's tab, else the front one.
pub(crate) fn front_of(docs: &Docs, cx: &App) -> Over {
    let open = docs.dialog.as_ref().and_then(Dialog::opened);
    let mut over = docs.front(cx).expect("a document in front");
    over.opened = open.unwrap_or(over.opened);
    over
}

/// The open dialog's tab.
fn held(docs: &Docs) -> Over {
    match &docs.dialog {
        Some(Dialog::Table { over, .. }) => over.clone(),
        _ => unreachable!("a table dialog"),
    }
}

/// Edits tab `tab` counted so far.
fn edits(cx: &TestAppContext, docs: &Entity<Docs>, tab: u64) -> u64 {
    cx.update(|app| {
        docs.read(app)
            .tab(tab)
            .expect("the tab")
            .view
            .read(app)
            .edited()
    })
}

/// Tab `tab` to the front.
fn front(cx: &mut TestAppContext, docs: &Entity<Docs>, tab: u64) {
    with_window(cx, docs, |docs, _, cx| {
        docs.core.set_active(Some(tab));
        cx.notify();
    });
    settled(cx, docs);
}

#[test]
fn a_dialog_leaves_with_its_tab_and_a_late_confirm_writes_nothing() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let a = blank(&mut cx, &docs);
    let b = blank(&mut cx, &docs);
    front(&mut cx, &docs, a);
    let over = |app: &gpui::App| {
        docs.read(app)
            .dialog
            .as_ref()
            .and_then(Dialog::over)
            .map(|(tab, _)| tab)
    };
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_insert_table(&crate::insert::InsertTable, window, cx)
    });
    assert_eq!(
        cx.update(|app| over(app)),
        Some(a),
        "the table dialog asks over A"
    );
    front(&mut cx, &docs, b);
    // The check each render runs.
    cx.update(|app| docs.update(app, |docs, cx| docs.drop_stale_dialog(cx)));
    assert!(
        cx.update(|app| docs.read(app).dialog.is_none()),
        "it left with A"
    );
    // Confirmed before a render saw B: refused.
    settle(&cx, |app| {
        [a, b].iter().all(|tab| {
            docs.read(app)
                .tab(*tab)
                .expect("a tab")
                .view
                .read(app)
                .settled()
        })
    });
    let before = (edits(&cx, &docs, a), edits(&cx, &docs, b));
    front(&mut cx, &docs, a);
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_insert_table(&crate::insert::InsertTable, window, cx)
    });
    let asked = cx.update(|app| held(docs.read(app)));
    front(&mut cx, &docs, b);
    // B's own dialog took the slot; A's button still fires.
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_insert_table(&crate::insert::InsertTable, window, cx)
    });
    with_window(&mut cx, &docs, |docs, _, cx| {
        docs.insert_table(2.0, 2.0, &asked, cx)
    });
    settle(&cx, |app| {
        [a, b].iter().all(|tab| {
            docs.read(app)
                .tab(*tab)
                .expect("a tab")
                .view
                .read(app)
                .settled()
        })
    });
    assert_eq!(
        (edits(&cx, &docs, a), edits(&cx, &docs, b)),
        before,
        "no table in A or B"
    );
    assert!(
        cx.update(|app| docs.read(app).dialog.is_some()),
        "B's dialog stays"
    );
    // In front, it writes.
    let mine = edits(&cx, &docs, b);
    let held_b = cx.update(|app| held(docs.read(app)));
    with_window(&mut cx, &docs, |docs, _, cx| {
        docs.insert_table(2.0, 2.0, &held_b, cx)
    });
    assert!(
        cx.update(|app| docs.read(app).dialog.is_none()),
        "B's dialog closed"
    );
    settle(&cx, |app| {
        docs.read(app).tab(b).expect("B").view.read(app).edited() > mine
    });
    // A's late close and field edit leave B's dialog alone.
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_insert_table(&crate::insert::InsertTable, window, cx)
    });
    let b_table = cx.update(|app| held(docs.read(app)));
    with_window(&mut cx, &docs, |docs, _, cx| {
        let a_key = Dialog::Table {
            columns: 2.0,
            rows: 2.0,
            over: asked.clone(),
        }
        .key();
        docs.close_dialog(a_key, cx);
        assert!(
            docs.dialog_opened(asked.opened).is_none(),
            "A's opening is gone"
        );
        assert!(
            docs.dialog_opened(b_table.opened).is_some(),
            "B's dialog stays"
        );
        docs.dialog = None;
        cx.notify();
    });
    // A prompt closes before it submits, as the component does.
    let mine = edits(&cx, &docs, b);
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.ask(crate::refs::Ask::Bookmark(Vec::new()), "", window, cx)
    });
    let asked = cx.update(|app| match &docs.read(app).dialog {
        Some(Dialog::Ask { over, .. }) => over.clone(),
        _ => unreachable!("a prompt"),
    });
    with_window(&mut cx, &docs, |docs, _, cx| {
        let key = docs.dialog.as_ref().expect("the prompt").key();
        docs.close_dialog(key, cx);
        docs.answer(&crate::refs::Ask::Bookmark(Vec::new()), "Here", &asked, cx)
    });
    settle(&cx, |app| {
        docs.read(app).tab(b).expect("B").view.read(app).edited() > mine
    });
}

#[test]
fn a_withdrawn_dialog_stays_withdrawn_when_its_tab_returns() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let a = blank(&mut cx, &docs);
    let b = blank(&mut cx, &docs);
    front(&mut cx, &docs, a);
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_insert_table(&crate::insert::InsertTable, window, cx)
    });
    let asked = cx.update(|app| held(docs.read(app)));
    // B, then A again, before any render checks.
    front(&mut cx, &docs, b);
    front(&mut cx, &docs, a);
    settle(&cx, |app| {
        [a, b].iter().all(|tab| {
            docs.read(app)
                .tab(*tab)
                .expect("a tab")
                .view
                .read(app)
                .settled()
        })
    });
    let before = edits(&cx, &docs, a);
    // A's old button, late, with A in front again.
    with_window(&mut cx, &docs, |docs, _, cx| {
        docs.insert_table(2.0, 2.0, &asked, cx)
    });
    settle(&cx, |app| {
        [a, b].iter().all(|tab| {
            docs.read(app)
                .tab(*tab)
                .expect("a tab")
                .view
                .read(app)
                .settled()
        })
    });
    assert_eq!(
        edits(&cx, &docs, a),
        before,
        "the withdrawn table never lands"
    );
    // A cancel's close does not pass a later, separate confirm.
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.on_section_break(&crate::insert::InsertSectionBreak, window, cx)
    });
    let section = cx.update(|app| {
        docs.read(app)
            .dialog
            .as_ref()
            .and_then(Dialog::asked)
            .cloned()
            .expect("a section dialog")
    });
    with_window(&mut cx, &docs, |docs, _, cx| {
        let key = docs.dialog.as_ref().expect("the dialog").key();
        docs.close_dialog(key, cx);
    });
    let shown = edits(&cx, &docs, a);
    with_window(&mut cx, &docs, |docs, _, cx| {
        docs.insert_section(&section, cx)
    });
    settled(&cx, &docs);
    cx.run_until_parked();
    assert_eq!(edits(&cx, &docs, a), shown, "no section after a cancel");
}
