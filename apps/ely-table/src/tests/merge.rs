//! Merging empty cells merges them (#12).

use super::*;

#[test]
fn empty_cells_merge() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((_window, book)) = book(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    blank(&mut cx, &book);
    update(&mut cx, &book, |book, cx| {
        book.run_active("cell.goto", &["E1:F1"], cx)
    });
    settle(&cx, |app| {
        book.read(app).active_tab().is_some_and(|tab| {
            tab.view.read(app).settled() && tab.view.read(app).cell().address == "E1:F1"
        })
    });
    update(&mut cx, &book, |book, cx| {
        book.merge(book.core.active(), cx)
    });
    let path = dir.path().join("merged.fods");
    // Saves until the merge shows in the file.
    settle(&cx, |app| {
        let book = book.read(app);
        let mut worker = book.core.worker.lock().expect("the worker lock");
        book.core.tabs[0]
            .doc
            .save_as(&mut worker, &ely_lok::file_url(&path), "fods")
            .expect("the save");
        let xml = std::fs::read_to_string(&path).expect("the saved file");
        xml.contains("table:number-columns-spanned=\"2\"")
    });
    assert!(
        cx.update(|app| book.read(app).dialog.is_none()),
        "nothing asks: no cell holds data"
    );
}

/// Goes to `range`; waits until the view shows it.
fn go(cx: &mut TestAppContext, book: &Entity<Book>, range: &'static str) {
    update(cx, book, |book, cx| {
        book.run_active("cell.goto", &[range], cx)
    });
    settle(cx, |app| {
        book.read(app).active_tab().is_some_and(|tab| {
            tab.view.read(app).settled() && tab.view.read(app).cell().address == range
        })
    });
}

/// The merges a save of the workbook shows.
fn spans(app: &gpui::App, book: &Entity<Book>, path: &std::path::Path) -> usize {
    let book = book.read(app);
    let mut worker = book.core.worker.lock().expect("the worker lock");
    book.core.tabs[0]
        .doc
        .save_as(&mut worker, &ely_lok::file_url(path), "fods")
        .expect("the save");
    std::fs::read_to_string(path)
        .expect("the saved file")
        .matches("table:number-columns-spanned=\"2\"")
        .count()
}

#[test]
fn a_merge_refuses_a_selection_that_moved() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((_window, book)) = book(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    blank(&mut cx, &book);
    let path = dir.path().join("moved.fods");
    let tab = cx.update(|app| book.read(app).core.active().expect("a tab"));
    // Moved before the read came back.
    go(&mut cx, &book, "E1:F1");
    let read = seen(&mut cx, &book);
    go(&mut cx, &book, "E3:F3");
    update(&mut cx, &book, |book, cx| {
        book.run_read(
            tab,
            read.clone(),
            vec![("cells.merge", vec!["false".into()])],
            cx,
        )
    });
    settle(&cx, |app| {
        book.read(app)
            .active_tab()
            .is_some_and(|tab| tab.view.read(app).settled())
    });
    assert_eq!(
        cx.update(|app| spans(app, &book, &path)),
        0,
        "neither E1:F1 nor E3:F3 merges"
    );
    // Moved while the dialog asked.
    for (at, text) in [("E5", "a"), ("F5", "b")] {
        go(&mut cx, &book, at);
        update(&mut cx, &book, |book, cx| {
            book.run_active("cell.enter", &[text], cx)
        });
    }
    go(&mut cx, &book, "E5:F5");
    update(&mut cx, &book, |book, cx| {
        book.merge(book.core.active(), cx)
    });
    let asked = dialog_read(&mut cx, &book);
    go(&mut cx, &book, "E7:F7");
    update(&mut cx, &book, |book, cx| {
        book.dialog = None;
        book.run_read(tab, asked, vec![("cells.merge", vec!["true".into()])], cx);
    });
    settle(&cx, |app| {
        book.read(app)
            .active_tab()
            .is_some_and(|tab| tab.view.read(app).settled())
    });
    assert_eq!(
        cx.update(|app| spans(app, &book, &path)),
        0,
        "the asked merge refuses E7:F7"
    );
    // A second-row edit leaves the selection's summary as it was.
    for (at, text) in [("E6", "1"), ("F6", "2")] {
        go(&mut cx, &book, at);
        update(&mut cx, &book, |book, cx| {
            book.run_active("cell.enter", &[text], cx)
        });
    }
    go(&mut cx, &book, "E5:F6");
    update(&mut cx, &book, |book, cx| {
        book.merge(book.core.active(), cx)
    });
    let asked = dialog_read(&mut cx, &book);
    cx.update(|app| {
        let book = book.read(app);
        let mut worker = book.core.worker.lock().expect("the worker lock");
        worker
            .run(&book.core.tabs[0].doc, "cell.set", &["Sheet1!F6", "3"])
            .expect("F6 set");
    });
    let edited = seen(&mut cx, &book);
    assert_eq!(edited.1, asked.1, "the summary cannot tell the edit");
    assert!(edited.0.newer_than(&asked.0), "the revision can");
    update(&mut cx, &book, |book, cx| {
        book.dialog = None;
        book.run_read(tab, asked, vec![("cells.merge", vec!["true".into()])], cx);
    });
    settle(&cx, |app| {
        book.read(app)
            .active_tab()
            .is_some_and(|tab| tab.view.read(app).settled())
    });
    assert_eq!(
        cx.update(|app| spans(app, &book, &path)),
        0,
        "the edited range does not merge"
    );
    // Unmoved and unedited, a fresh read merges.
    go(&mut cx, &book, "E1:F1");
    let read = seen(&mut cx, &book);
    update(&mut cx, &book, |book, cx| {
        book.run_read(tab, read, vec![("cells.merge", vec!["false".into()])], cx)
    });
    settle(&cx, |app| spans(app, &book, &path) == 1);
}

/// The revision and selection the worker shows now.
fn seen(cx: &mut TestAppContext, book: &Entity<Book>) -> crate::cells::Seen {
    cx.update(|app| {
        let book = book.read(app);
        let mut worker = book.core.worker.lock().expect("the worker lock");
        crate::cells::seen(&mut worker, &book.core.tabs[0].doc).expect("the read")
    })
}

/// What the open merge dialog read.
fn dialog_read(cx: &mut TestAppContext, book: &Entity<Book>) -> crate::cells::Seen {
    settle(cx, |app| {
        matches!(book.read(app).dialog, Some(Dialog::Merge { .. }))
    });
    cx.update(|app| match &book.read(app).dialog {
        Some(Dialog::Merge { read, .. }) => read.clone(),
        _ => unreachable!("the merge dialog"),
    })
}
