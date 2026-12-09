//! Dialogs confirmed after the sheet changed run nothing (R27.48).

use ely_gpui_component::forms::TextInput;
use ely_lok::{Request, sheet};

use super::data::{asked, cells, dropped, open, quiet, run};
use super::output::{read, type_in};
use super::*;

#[test]
fn a_dialog_confirmed_after_the_sheet_changed_runs_nothing() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((_window, book)) = book(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    open(&mut cx, &book);
    let sort = |cx: &mut TestAppContext| {
        run(cx, &book, "cell.goto", &["B3"]);
        update(cx, &book, |book, cx| {
            book.ask_data(crate::data::Asked::Sort, cx)
        });
        asked(cx, &book, |dialog| matches!(dialog, Dialog::Sort { .. }));
    };
    // The selection moved while the dialog asked.
    sort(&mut cx);
    run(&mut cx, &book, "cell.goto", &["E9"]);
    update(&mut cx, &book, |book, cx| book.data_asked(cx));
    quiet(&cx, &book);
    assert_eq!(
        cells(&mut cx, &book, "A2:A5"),
        "a
b
a
c",
        "a moved selection sorts nothing"
    );
    // A cell changed while the dialog asked.
    sort(&mut cx);
    cx.update(|app| {
        let book = book.read(app);
        let mut worker = book.core.worker.lock().expect("the worker lock");
        worker
            .run(&book.core.tabs[0].doc, "cell.set", &["S!C2", "z"])
            .expect("C2 set");
    });
    update(&mut cx, &book, |book, cx| book.data_asked(cx));
    quiet(&cx, &book);
    assert_eq!(
        cells(&mut cx, &book, "A2:A5"),
        "a
b
a
c",
        "an edited sheet sorts nothing"
    );
    // Unchanged, the same dialog sorts.
    sort(&mut cx);
    update(&mut cx, &book, |book, cx| book.data_asked(cx));
    quiet(&cx, &book);
    assert_eq!(
        cells(&mut cx, &book, "A2:A5"),
        "a
a
b
c",
        "an unchanged sheet sorts"
    );
}

#[test]
fn columns_and_a_column_filter_refuse_a_changed_sheet() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((_window, book)) = book(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    open(&mut cx, &book);
    // The selection moved while text to columns asked.
    for (at, text) in [("A7", "p;q;r"), ("D7", "x;y")] {
        run(&mut cx, &book, "cell.goto", &[at]);
        run(&mut cx, &book, "cell.enter", &[text]);
    }
    run(&mut cx, &book, "cell.goto", &["A7"]);
    update(&mut cx, &book, |book, cx| book.ask_columns(cx));
    asked(&cx, &book, |dialog| {
        matches!(dialog, Dialog::Columns { .. })
    });
    run(&mut cx, &book, "cell.goto", &["D7"]);
    update(&mut cx, &book, |book, cx| {
        if let Some(Dialog::Columns { separators, .. }) = &mut book.dialog {
            *separators = vec!["59".into()];
        }
        book.columns_asked(cx);
    });
    quiet(&cx, &book);
    assert_eq!(
        cells(&mut cx, &book, "D7:E7"),
        "x;y",
        "a moved selection splits nothing"
    );
    // A cell changed while a column button's menu asked.
    run(&mut cx, &book, "cell.goto", &["A1"]);
    run(&mut cx, &book, "data.autofilter", &[]);
    let id = cx.update(|app| book.read(app).core.active().expect("a tab"));
    update(&mut cx, &book, |book, cx| {
        book.ask_column(
            id,
            &Request::Filter {
                column: 0,
                row: 0,
                tab: 0,
            },
            cx,
        )
    });
    asked(&cx, &book, |dialog| matches!(dialog, Dialog::Column { .. }));
    cx.update(|app| {
        let book = book.read(app);
        let mut worker = book.core.worker.lock().expect("the worker lock");
        worker
            .run(&book.core.tabs[0].doc, "cell.set", &["S!C2", "z"])
            .expect("C2 set");
    });
    update(&mut cx, &book, |book, cx| {
        if let Some(Dialog::Column { picked, .. }) = &mut book.dialog {
            *picked = vec!["c".into()];
        }
        book.column_asked(None, cx);
    });
    assert!(
        dropped(&mut cx, &book, 0).is_empty(),
        "an edited sheet filters nothing"
    );
}

#[test]
fn a_protect_dialog_refuses_after_a_sheet_switch() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((_window, book)) = book(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    open(&mut cx, &book);
    run(&mut cx, &book, "sheet.insert", &["T", "2"]);
    settle(&cx, |app| sheet_names(app, &book) == ["S", "T"]);
    update(&mut cx, &book, |book, cx| book.show_sheet(0, cx));
    quiet(&cx, &book);
    update(&mut cx, &book, |book, cx| book.ask_protect(cx));
    asked(&cx, &book, |dialog| {
        matches!(dialog, Dialog::Protect { .. })
    });
    update(&mut cx, &book, |book, cx| book.show_sheet(1, cx));
    quiet(&cx, &book);
    let field = |pick: fn(&Dialog) -> &Entity<TextInput>| pick;
    type_in(
        &mut cx,
        &book,
        field(|dialog| match dialog {
            Dialog::Protect { protecting, .. } => &protecting.password,
            _ => unreachable!("a protect dialog"),
        }),
        "pw",
    );
    type_in(
        &mut cx,
        &book,
        field(|dialog| match dialog {
            Dialog::Protect { protecting, .. } => &protecting.confirm,
            _ => unreachable!("a protect dialog"),
        }),
        "pw",
    );
    update(&mut cx, &book, |book, cx| book.protect_asked(cx));
    quiet(&cx, &book);
    assert!(
        !read(&mut cx, &book, sheet::protection, sheet::PROTECTION).protected,
        "T stays open"
    );
    update(&mut cx, &book, |book, cx| book.show_sheet(0, cx));
    quiet(&cx, &book);
    assert!(
        !read(&mut cx, &book, sheet::protection, sheet::PROTECTION).protected,
        "S stays open"
    );
}

#[test]
fn a_csv_export_refuses_another_shown_sheet() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((_window, book)) = book(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    open(&mut cx, &book);
    run(&mut cx, &book, "sheet.insert", &["T", "2"]);
    settle(&cx, |app| sheet_names(app, &book) == ["S", "T"]);
    update(&mut cx, &book, |book, cx| book.show_sheet(1, cx));
    quiet(&cx, &book);
    let id = cx.update(|app| book.read(app).core.tabs[0].id);
    let path = dir.path().join("s.csv");
    let shown = dir.path().join("t.csv");
    update(&mut cx, &book, |book, cx| {
        book.export_to(
            id,
            (0, "S".into()),
            path.clone(),
            crate::output::Format::Csv,
            crate::output::Scope::Whole,
            cx,
        );
        // T now holds the number S had: still not S.
        book.export_to(
            id,
            (1, "S".into()),
            path.clone(),
            crate::output::Format::Csv,
            crate::output::Scope::Whole,
            cx,
        );
        // Queued second: its landing means the first ran.
        book.export_to(
            id,
            (1, "T".into()),
            shown.clone(),
            crate::output::Format::Csv,
            crate::output::Scope::Whole,
            cx,
        );
    });
    settle(&cx, |_| shown.exists());
    assert!(!path.exists(), "the dialog named S, T is shown");
}
