//! R27.36: links, notes, outlines: one undo step, kept in XLSX.

use std::path::Path;

use gpui::{Entity, TestAppContext};

use super::*;
use crate::book::Book;

const HREF: &str = "xlink:href=\"https://example.com/\"";
const NOTE: &str = "Check Q4 total";
pub(super) const GROUP: &str = "<table:table-row-group";
const COLUMNS: &str = "<table:table-column-group";

/// The active workbook saved as flat XML.
pub(super) fn fods(app: &gpui::App, book: &Entity<Book>, path: &Path) -> String {
    let book = book.read(app);
    let mut worker = book.core.worker.lock().expect("the worker lock");
    let tab = book.active_tab().expect("a tab");
    tab.doc
        .save_as(&mut worker, &ely_lok::file_url(path), "fods")
        .expect("the save");
    std::fs::read_to_string(path).expect("the saved file")
}

/// Waits until a save holds `mark`, or lacks it.
pub(super) fn holds(cx: &TestAppContext, book: &Entity<Book>, path: &Path, mark: &str, yes: bool) {
    settle(cx, |app| {
        // A tab still opening shows none yet.
        let ready = book
            .read(app)
            .active_tab()
            .is_some_and(|tab| tab.view.read(app).settled());
        let xml = if ready {
            fods(app, book, path)
        } else {
            String::new()
        };
        ready && xml.contains(mark) == yes
    });
}

/// Runs `run`; one Undo takes it back.
fn once(
    cx: &mut TestAppContext,
    book: &Entity<Book>,
    path: &Path,
    run: impl FnOnce(&mut Book, &mut gpui::Context<Book>),
    mark: &str,
) {
    step(cx, book, path, run, mark, true);
}

/// As `once`; `adds` says whether `mark` appears.
fn step(
    cx: &mut TestAppContext,
    book: &Entity<Book>,
    path: &Path,
    run: impl FnOnce(&mut Book, &mut gpui::Context<Book>),
    mark: &str,
    adds: bool,
) {
    let before = cx.update(|app| {
        book.read(app)
            .active_tab()
            .map(|tab| tab.view.read(app).edited())
    });
    update(cx, book, run);
    // The write lands before a save reads it.
    settle(cx, |app| {
        book.read(app)
            .active_tab()
            .map(|tab| tab.view.read(app).edited())
            != before
    });
    holds(cx, book, path, mark, adds);
    update(cx, book, |book, cx| book.run_active("edit.undo", &[], cx));
    holds(cx, book, path, mark, !adds);
    update(cx, book, |book, cx| book.run_active("edit.redo", &[], cx));
    holds(cx, book, path, mark, adds);
}

#[test]
fn links_notes_and_outlines_undo_once_and_survive_xlsx() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((_, book)) = book(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    update(&mut cx, &book, |book, cx| book.new_blank(cx));
    settle(&cx, |app| book.read(app).core.tabs.len() == 1);
    fresh(&cx, &book);
    // A sheet name holding " at " and a comma.
    update(&mut cx, &book, |book, cx| {
        book.run_active("sheet.rename", &["Sales at Home, B", "1"], cx)
    });
    fresh(&cx, &book);
    let flat = dir.path().join("flat.fods");
    update(&mut cx, &book, |book, cx| {
        book.run_active("cell.goto", &["A1"], cx)
    });
    once(
        &mut cx,
        &book,
        &flat,
        |book, cx| book.run_active("link.insert", &["Ely", "https://example.com/"], cx),
        HREF,
    );
    update(&mut cx, &book, |book, cx| {
        book.run_active("cell.goto", &["B1"], cx)
    });
    once(
        &mut cx,
        &book,
        &flat,
        |book, cx| book.run_active("comment.insert", &[NOTE], cx),
        NOTE,
    );
    // A cell block groups rows, no dialog.
    update(&mut cx, &book, |book, cx| {
        book.run_active("cell.goto", &["B2:D5"], cx)
    });
    once(
        &mut cx,
        &book,
        &flat,
        |book, cx| book.outline("outline.group", cx),
        GROUP,
    );
    // Whole columns group columns.
    update(&mut cx, &book, |book, cx| {
        book.run_active("cell.goto", &["E:F"], cx)
    });
    once(
        &mut cx,
        &book,
        &flat,
        |book, cx| book.outline("outline.group", cx),
        COLUMNS,
    );
    // All three survive an XLSX save and reopen.
    let xlsx = dir.path().join("kept.xlsx");
    cx.update(|app| {
        let book = book.read(app);
        let mut worker = book.core.worker.lock().expect("the worker lock");
        let tab = book.active_tab().expect("a tab");
        tab.doc
            .save_as(&mut worker, &ely_lok::file_url(&xlsx), "xlsx")
            .expect("the xlsx");
    });
    update(&mut cx, &book, |book, cx| book.open_asked(xlsx.clone(), cx));
    settle(&cx, |app| book.read(app).core.tabs.len() == 2);
    fresh(&cx, &book);
    let back = dir.path().join("back.fods");
    for mark in [HREF, NOTE, GROUP, COLUMNS] {
        holds(&cx, &book, &back, mark, true);
    }
    // Removing the link takes it out; Undo restores it.
    update(&mut cx, &book, |book, cx| {
        book.run_active("cell.goto", &["A1"], cx)
    });
    step(
        &mut cx,
        &book,
        &back,
        |book, cx| book.run_active("link.remove", &[], cx),
        HREF,
        false,
    );
}

#[test]
fn a_note_shows_and_hides_in_one_step_and_stays_shown_in_xlsx() {
    const SHOWN: &str = "office:display=\"true\"";
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((_, book)) = book(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    update(&mut cx, &book, |book, cx| book.new_blank(cx));
    settle(&cx, |app| book.read(app).core.tabs.len() == 1);
    fresh(&cx, &book);
    let flat = dir.path().join("flat.fods");
    update(&mut cx, &book, |book, cx| {
        book.run_active("cell.goto", &["B1"], cx)
    });
    once(
        &mut cx,
        &book,
        &flat,
        |book, cx| book.run_active("comment.insert", &[NOTE], cx),
        NOTE,
    );
    update(&mut cx, &book, |book, cx| {
        book.run_active("cell.goto", &["B1"], cx)
    });
    once(
        &mut cx,
        &book,
        &flat,
        |book, cx| book.run_active("note.show", &[], cx),
        SHOWN,
    );
    let xlsx = dir.path().join("shown.xlsx");
    cx.update(|app| {
        let book = book.read(app);
        let mut worker = book.core.worker.lock().expect("the worker lock");
        let tab = book.active_tab().expect("a tab");
        tab.doc
            .save_as(&mut worker, &ely_lok::file_url(&xlsx), "xlsx")
            .expect("the xlsx");
    });
    update(&mut cx, &book, |book, cx| book.open_asked(xlsx.clone(), cx));
    settle(&cx, |app| book.read(app).core.tabs.len() == 2);
    fresh(&cx, &book);
    let back = dir.path().join("back.fods");
    holds(&cx, &book, &back, SHOWN, true);
    update(&mut cx, &book, |book, cx| {
        book.run_active("cell.goto", &["B1"], cx)
    });
    step(
        &mut cx,
        &book,
        &back,
        |book, cx| book.run_active("note.hide", &[], cx),
        SHOWN,
        false,
    );
}
