//! R27.37 pivots from the dialog; R27.36 outlines in them.

use ely_lok::sheet;

use super::annotate::{GROUP, holds};
use super::data::{open, quiet, run};
use super::*;
use crate::analysis::Asked;

/// Opens the pivot dialog with two value fields.
fn asked(cx: &mut TestAppContext, book: &Entity<Book>, dest: &str) {
    run(cx, book, "cell.goto", &["B3"]);
    update(cx, book, |book, cx| {
        book.dialog = None;
        book.ask(Asked::Pivot, cx)
    });
    settle(cx, |app| {
        matches!(
            book.read(app).dialog,
            Some(Dialog::Pivot { editing: false, .. })
        )
    });
    update(cx, book, |book, cx| {
        let Some(Dialog::Pivot {
            layout,
            dest: field,
            ..
        }) = &mut book.dialog
        else {
            unreachable!("a pivot dialog")
        };
        layout.rows.push("City".into());
        layout.data.push(("Qty".into(), "sum".into()));
        layout.data.push(("Qty".into(), "average".into()));
        field.update(cx, |input, cx| input.set_text(dest, cx));
        book.pivot_asked(cx)
    });
}

/// The pivot at `cell` of the shown sheet, if any.
fn pivot_at(cx: &mut TestAppContext, book: &Entity<Book>, cell: &str) -> Option<sheet::Pivot> {
    run(cx, book, "cell.goto", &[cell]);
    quiet(cx, book);
    cx.update(|app| {
        let book = book.read(app);
        let tab = book.active_tab().expect("a tab");
        let mut worker = book.core.worker.lock().expect("the worker lock");
        sheet::pivot(&worker.values(&tab.doc, sheet::PIVOT).expect("the read")).expect("parses")
    })
}

#[test]
fn a_pivot_lands_on_a_quoted_sheet_refuses_a_pivot_and_undoes_once() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    cx.update(ely_gpui_component::init_for_tests);
    let Some((_window, book)) = book(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    open(&mut cx, &book);
    // A space and a quote need quoting in Excel A1.
    run(&mut cx, &book, "sheet.rename", &["O'Brien 2026", "1"]);
    settle(&cx, |app| sheet_names(app, &book) == ["O'Brien 2026"]);
    asked(&mut cx, &book, "E1");
    quiet(&cx, &book);
    let made = pivot_at(&mut cx, &book, "E2").expect("a pivot at E1");
    assert_eq!(made.layout.data.len(), 2, "two value fields");
    // A destination inside that pivot is refused; it stays.
    asked(&mut cx, &book, "E2");
    settle(&cx, |app| book.read(app).dialog.is_none());
    quiet(&cx, &book);
    assert_eq!(
        pivot_at(&mut cx, &book, "E2").map(|pivot| pivot.layout),
        Some(made.layout.clone()),
        "the old pivot stays"
    );
    // One whose output would spill onto it is refused (0211).
    asked(&mut cx, &book, "D1");
    settle(&cx, |app| book.read(app).dialog.is_none());
    quiet(&cx, &book);
    assert!(pivot_at(&mut cx, &book, "D2").is_none(), "no pivot at D1");
    assert_eq!(
        pivot_at(&mut cx, &book, "E2").map(|pivot| pivot.layout),
        Some(made.layout.clone()),
        "the old pivot is not written over"
    );
    // Outline commands in it take the sheet's rows (0212).
    let flat = dir.path().join("flat.fods");
    run(&mut cx, &book, "cell.goto", &["E3:E4"]);
    update(&mut cx, &book, |book, cx| book.outline("outline.group", cx));
    holds(&cx, &book, &flat, GROUP, true);
    run(&mut cx, &book, "cell.goto", &["E3:E4"]);
    run(&mut cx, &book, "outline.hide", &[]);
    holds(&cx, &book, &flat, "table:visibility=\"collapse\"", true);
    assert_eq!(
        pivot_at(&mut cx, &book, "E2").map(|pivot| pivot.layout),
        Some(made.layout.clone()),
        "the pivot keeps its details"
    );
    run(&mut cx, &book, "cell.goto", &["E3:E4"]);
    run(&mut cx, &book, "outline.show", &[]);
    holds(&cx, &book, &flat, "table:visibility=\"collapse\"", false);
    // A blank destination: one Undo takes the sheet and pivot.
    asked(&mut cx, &book, "");
    settle(&cx, |app| sheet_names(app, &book).len() == 2);
    run(&mut cx, &book, "edit.undo", &[]);
    settle(&cx, |app| sheet_names(app, &book).len() == 1);
    run(&mut cx, &book, "edit.redo", &[]);
    settle(&cx, |app| sheet_names(app, &book).len() == 2);
    // Both value fields survive an XLSX save and reopen.
    let xlsx = dir.path().join("pivot.xlsx");
    cx.update(|app| {
        let book = book.read(app);
        let mut worker = book.core.worker.lock().expect("the worker lock");
        let tab = book.active_tab().expect("a tab");
        tab.doc
            .save_as(&mut worker, &ely_lok::file_url(&xlsx), "xlsx")
            .expect("the xlsx");
    });
    update(&mut cx, &book, |book, cx| book.open_asked(xlsx.clone(), cx));
    settle(&cx, |app| {
        book.read(app).core.tabs.len() == 2 && sheet_names(app, &book).len() == 2
    });
    update(&mut cx, &book, |book, cx| book.show_sheet(0, cx));
    quiet(&cx, &book);
    let kept = pivot_at(&mut cx, &book, "E2").expect("the pivot reopens");
    assert_eq!(kept.layout.data.len(), 2, "both value fields kept");
}
