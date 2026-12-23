//! R27.35: export and print send one explicit range.

use super::*;
use crate::output::{Format, Scope};

/// Pages in a written PDF.
fn pages(path: &std::path::Path) -> usize {
    let text = String::from_utf8_lossy(&std::fs::read(path).expect("pdf bytes")).into_owned();
    text.matches("/Type/Page").count() + text.matches("/Type /Page").count()
        - text.matches("/Type/Pages").count()
        - text.matches("/Type /Pages").count()
}

#[test]
fn a_selection_sends_its_one_range_on_any_sheet() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    cx.update(ely_gpui_component::init_for_tests);
    let Some((_window, book)) = book(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    update(&mut cx, &book, |book, cx| book.new_blank(cx));
    settle(&cx, |app| {
        book.read(app)
            .active_tab()
            .is_some_and(|tab| tab.view.read(app).settled() && !tab.extra.sheets.list.is_empty())
    });
    update(&mut cx, &book, |book, cx| {
        book.run_active("sheet.insert", &["Sales at Home", "2"], cx)
    });
    settle(&cx, |app| {
        let book = book.read(app);
        let tab = book.active_tab().expect("a tab");
        let mut worker = book.core.worker.lock().expect("the worker lock");
        tab.doc.sheets(&mut worker).expect("the sheets").list.len() == 2
    });
    update(&mut cx, &book, |book, cx| {
        book.run_active("cell.goto", &["A1"], cx);
        book.run_active("cell.enter", &["first"], cx);
        book.show_sheet(1, cx);
        for (at, text) in [("B2", "here"), ("B400", "deep"), ("F2", "apart")] {
            book.run_active("cell.goto", &[at], cx);
            book.run_active("cell.enter", &[text], cx);
        }
    });
    settle(&cx, |app| {
        book.read(app)
            .active_tab()
            .is_some_and(|tab| tab.view.read(app).settled() && tab.extra.sheets.current == 1)
    });
    let tab = cx.update(|app| book.read(app).core.tabs[0].id);
    let sheet = (1, "Sales at Home".to_string());
    let path = |name: &str| dir.path().join(name);
    // One range, a lone cell, the whole workbook.
    update(&mut cx, &book, |book, cx| {
        book.export_to(
            tab,
            sheet.clone(),
            path("whole.pdf"),
            Format::Pdf,
            Scope::Whole,
            cx,
        );
        book.run_active("cell.goto", &["B2:B3"], cx);
        book.export_to(
            tab,
            sheet.clone(),
            path("range.pdf"),
            Format::Pdf,
            Scope::Selection,
            cx,
        );
        book.run_active("cell.goto", &["C5"], cx);
        book.export_to(
            tab,
            sheet.clone(),
            path("cell.pdf"),
            Format::Pdf,
            Scope::Selection,
            cx,
        );
    });
    let written = |name: &str| std::fs::metadata(path(name)).is_ok_and(|file| file.len() > 100);
    settle(&cx, |_| {
        ["range.pdf", "cell.pdf", "whole.pdf"]
            .into_iter()
            .all(written)
    });
    assert_eq!(pages(&path("range.pdf")), 1, "the range is one page");
    assert_eq!(
        pages(&path("cell.pdf")),
        1,
        "a lone cell is itself, not every sheet"
    );
    let whole = pages(&path("whole.pdf"));
    assert!(whole > 1, "every sheet prints: {whole} pages");
    // macOS prints only on the main thread.
    #[cfg(target_os = "linux")]
    let printed = path("printed.pdf");
    #[cfg(target_os = "linux")]
    unsafe {
        std::env::set_var("ELY_PRINT_TO", &printed)
    };
    #[cfg(not(target_os = "macos"))]
    update(&mut cx, &book, |book, cx| {
        book.run_active("cell.goto", &["B2:B3"], cx);
        book.print(tab, Scope::Selection, cx);
    });
    #[cfg(windows)]
    settle(
        &cx,
        |app| matches!(&book.read(app).core.dialog, Some(ely_office::Dialog::Print { panel }) if panel.read(app).picked(app).len() == 1),
    );
    #[cfg(target_os = "linux")]
    {
        settle(&cx, |_| {
            printed.metadata().is_ok_and(|file| file.len() > 100)
        });
        assert_eq!(pages(&printed), 1, "the printed job is the one range");
        unsafe { std::env::remove_var("ELY_PRINT_TO") };
    }
}

#[test]
fn two_marked_ranges_export_nothing() {
    use gpui::Modifiers;
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((book, mut shown)) = super::edges::shown(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    // A click, then a second range by the add key.
    let add = if cfg!(target_os = "macos") {
        Modifiers::command()
    } else {
        Modifiers::control()
    };
    let (first, second) = (
        super::menu::spot(&mut shown, &book, 0, 1, None),
        super::menu::spot(&mut shown, &book, 2, 3, None),
    );
    shown.simulate_click(first, Modifiers::none());
    super::data::quiet(&cx, &book);
    shown.simulate_click(second, add);
    super::data::quiet(&cx, &book);
    let marked = cx.update(|app| {
        let book = book.read(app);
        let tab = book.active_tab().expect("a tab");
        let mut worker = book.core.worker.lock().expect("the worker lock");
        ely_lok::sheet::marked_ranges(
            &worker
                .values(&tab.doc, ely_lok::sheet::MARKED)
                .expect("the read"),
        )
        .expect("parses")
    });
    assert_eq!(marked.ranges.len(), 2, "two ranges marked: {marked:?}");
    let tab = cx.update(|app| book.read(app).core.tabs[0].id);
    let (two, after) = (dir.path().join("two.pdf"), dir.path().join("after.pdf"));
    update(&mut cx, &book, |book, cx| {
        book.export_to(
            tab,
            (0, "S".into()),
            two.clone(),
            Format::Pdf,
            Scope::Selection,
            cx,
        );
        book.export_to(
            tab,
            (0, "S".into()),
            after.clone(),
            Format::Pdf,
            Scope::Whole,
            cx,
        );
    });
    // The later export landing means the first one ran.
    settle(&cx, |_| after.metadata().is_ok_and(|file| file.len() > 100));
    assert!(!two.exists(), "two ranges write nothing");
}
