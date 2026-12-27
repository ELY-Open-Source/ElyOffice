use ely_gpui_component::primitives::Severity;
use ely_office::prelude::*;
use gpui::{Entity, TestAppContext, WindowHandle};

use super::{Blank, blank, book, fresh, settle, update};
use crate::book::Book;
use crate::dialog::Dialog;

/// Opens Format as Table on `at`, names it, and applies.
fn format(cx: &mut TestAppContext, book: &Entity<Book>, at: &str, wanted: &str) {
    update(cx, book, |book, cx| book.run_active("cell.goto", &[at], cx));
    fresh(cx, book);
    update(cx, book, |book, cx| book.ask_table_style(cx));
    settle(cx, |app| {
        matches!(book.read(app).dialog, Some(Dialog::TableStyle { .. }))
    });
    update(cx, book, |book, cx| {
        let Some(Dialog::TableStyle { name, .. }) = &book.dialog else {
            panic!("the dialog closed");
        };
        name.update(cx, |name, cx| name.set_text(wanted.to_string(), cx));
        book.table_style_asked(cx);
        assert!(book.dialog.is_none(), "the name reads as valid");
    });
}

/// The names the tables dialog lists; leaves it open.
fn listed(cx: &mut TestAppContext, book: &Entity<Book>) -> Vec<String> {
    fresh(cx, book);
    update(cx, book, |book, cx| book.ask_tables(cx));
    settle(cx, |app| {
        matches!(book.read(app).dialog, Some(Dialog::Tables { .. }))
    });
    cx.update(|app| match &book.read(app).dialog {
        Some(Dialog::Tables { tables, .. }) => tables.iter().map(|t| t.name.clone()).collect(),
        _ => Vec::new(),
    })
}

/// The root `book`'s toasts go to.
pub(super) fn rooted(
    cx: &mut TestAppContext,
    window: WindowHandle<Blank>,
    book: &Entity<Book>,
) -> Entity<ely_ui::Root> {
    cx.update(ely_gpui_component::init_for_tests);
    window
        .update(cx, |_, window, cx| {
            let root = ely_ui::document_root(
                ely_platform::AppId::Table,
                book.clone().into(),
                &ely_ui::commands::FILE,
                Vec::new(),
                window,
                cx,
            );
            book.update(cx, |book, _| book.core.root = root.downgrade());
            root
        })
        .expect("the window")
}

/// How many warnings on `root` say `key`.
pub(super) fn warned(app: &gpui::App, root: &Entity<ely_ui::Root>, key: &str) -> usize {
    let said = ely_office::text(app, key, &[]);
    root.read(app)
        .toasts(app)
        .iter()
        .filter(|(text, severity)| *severity == Some(Severity::Warning) && *text == said)
        .count()
}

#[test]
fn a_taken_table_name_is_refused_with_a_toast() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((window, book)) = book(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let root = rooted(&mut cx, window, &book);
    let refusals = |app: &gpui::App| warned(app, &root, "table.tables.refused");
    blank(&mut cx, &book);
    update(&mut cx, &book, |book, cx| {
        for (cell, text) in [
            ("A1", "Item"),
            ("A2", "Pen"),
            ("D1", "City"),
            ("D2", "Oslo"),
        ] {
            book.run_active("cell.goto", &[cell], cx);
            book.run_active("cell.enter", &[text], cx);
        }
    });
    format(&mut cx, &book, "A1", "Sales");
    assert_eq!(listed(&mut cx, &book), ["Sales"]);
    update(&mut cx, &book, |book, _| book.dialog = None);
    assert_eq!(cx.update(|app| refusals(app)), 0);

    // Taken, in another case.
    format(&mut cx, &book, "D1", "SALES");
    settle(&cx, |app| refusals(app) == 1);
    assert_eq!(listed(&mut cx, &book), ["Sales"], "no table was added");
    update(&mut cx, &book, |book, _| book.dialog = None);

    format(&mut cx, &book, "D1", "Towns");
    let names = listed(&mut cx, &book);
    assert_eq!(names.len(), 2, "{names:?}");
    // Rename the first table as the other.
    let (first, other) = (names[0].clone(), names[1].clone());
    update(&mut cx, &book, |book, cx| {
        let Some(Dialog::Tables { fields, .. }) = &book.dialog else {
            panic!("the dialog closed");
        };
        let name = fields.name.clone();
        assert_eq!(name.read(cx).text(), first);
        name.update(cx, |name, cx| name.set_text(other, cx));
        book.rename_table(cx);
    });
    settle(&cx, |app| {
        refusals(app) == 2 && book.read(app).dialog.is_none()
    });
    assert_eq!(listed(&mut cx, &book), names, "nothing was renamed");
}
