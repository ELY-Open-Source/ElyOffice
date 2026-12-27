use super::data::run;
use super::*;

/// The open wizard's functions, once it opened.
fn wizard(cx: &mut TestAppContext, book: &Entity<Book>) {
    update(cx, book, |book, cx| book.ask_wizard(cx));
    settle(cx, |app| {
        matches!(book.read(app).dialog, Some(Dialog::Wizard { .. }))
    });
}

/// Picks `name` in the wizard and waits for its parameters.
fn choose(cx: &mut TestAppContext, book: &Entity<Book>, name: &str) {
    update(cx, book, |book, cx| book.choose_function(name, cx));
    settle(cx, |app| {
        matches!(
            &book.read(app).dialog,
            Some(Dialog::Wizard { chosen, detail: Some(_), .. }) if chosen == name
        )
    });
}

#[test]
fn the_function_wizard_inserts_sum() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((_window, book)) = book(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    blank(&mut cx, &book);
    run(&mut cx, &book, "cell.enter", &["2"]);
    run(&mut cx, &book, "cell.goto", &["B1"]);
    wizard(&mut cx, &book);
    choose(&mut cx, &book, "SUM");
    update(&mut cx, &book, |book, cx| {
        let Some(Dialog::Wizard { args, .. }) = &book.dialog else {
            panic!("the wizard closed");
        };
        args[0].update(cx, |field, cx| field.set_text("A1", cx));
        book.insert_function(cx);
        assert!(book.dialog.is_none(), "inserting closes the wizard");
    });
    run(&mut cx, &book, "cell.goto", &["A1"]);
    run(&mut cx, &book, "cell.goto", &["B1"]);
    settle(&cx, |app| {
        let book = book.read(app);
        let cell = book.active_tab().expect("a tab").view.read(app).cell();
        cell.address == "B1" && cell.formula == "=SUM(A1)"
    });
}

#[test]
fn evaluate_formula_steps_the_cursor_cell_and_leaves_it() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((_window, book)) = book(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    blank(&mut cx, &book);
    run(&mut cx, &book, "cell.enter", &["2"]);
    run(&mut cx, &book, "cell.goto", &["B1"]);
    run(&mut cx, &book, "cell.enter", &["=A1+1"]);
    run(&mut cx, &book, "cell.goto", &["B1"]);
    update(&mut cx, &book, |book, cx| book.ask_evaluate(cx));
    let shows = |app: &gpui::App, formula: &str, next: &str, done: bool| {
        matches!(
            &book.read(app).dialog,
            Some(Dialog::Evaluate { step, .. })
                if step.formula == formula && step.next == next && step.done == done
        )
    };
    settle(&cx, |app| shows(app, "=A1+1", "A1", false));
    update(&mut cx, &book, |book, cx| book.step_formula(cx));
    settle(&cx, |app| shows(app, "=2+1", "2+1", false));
    update(&mut cx, &book, |book, cx| book.step_formula(cx));
    settle(&cx, |app| shows(app, "=3", "", true));
    let cell = cx.update(|app| {
        let tab = book.read(app).active_tab().expect("a tab");
        tab.view.read(app).cell().formula.clone()
    });
    assert_eq!(cell, "=A1+1", "the cell keeps its formula");
}

#[test]
fn the_formula_and_table_dialogs_draw() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((_window, book)) = book(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    blank(&mut cx, &book);
    let mut shown = drawn(&mut cx, &book);
    menu::frames(&mut shown);
    run(&mut cx, &book, "cell.enter", &["Item"]);
    run(&mut cx, &book, "cell.goto", &["A2"]);
    run(&mut cx, &book, "cell.enter", &["=1+2"]);
    run(&mut cx, &book, "cell.goto", &["A2"]);
    update(&mut cx, &book, |book, cx| book.ask_evaluate(cx));
    settle(&cx, |app| {
        matches!(book.read(app).dialog, Some(Dialog::Evaluate { .. }))
    });
    menu::frames(&mut shown);
    update(&mut cx, &book, |book, _| book.dialog = None);
    wizard(&mut cx, &book);
    menu::frames(&mut shown);
    choose(&mut cx, &book, "SUM");
    menu::frames(&mut shown);
    update(&mut cx, &book, |book, _| book.dialog = None);
    update(&mut cx, &book, |book, cx| book.ask_table_style(cx));
    settle(&cx, |app| {
        matches!(book.read(app).dialog, Some(Dialog::TableStyle { .. }))
    });
    menu::frames(&mut shown);
    update(&mut cx, &book, |book, cx| book.table_style_asked(cx));
    fresh(&cx, &book);
    update(&mut cx, &book, |book, cx| book.ask_tables(cx));
    settle(&cx, |app| {
        matches!(book.read(app).dialog, Some(Dialog::Tables { .. }))
    });
    menu::frames(&mut shown);
}

/// Two blank workbooks, the first one active.
fn two(cx: &mut TestAppContext, book: &Entity<Book>) {
    for _ in 0..2 {
        update(cx, book, |book, cx| book.new_blank(cx));
    }
    settle(cx, |app| {
        let tabs = &book.read(app).core.tabs;
        tabs.len() == 2
            && tabs
                .iter()
                .all(|tab| tab.extra.sheets.list.len() == 1 && tab.view.read(app).settled())
    });
    update(cx, book, |book, _| {
        book.core.set_active(Some(book.core.tabs[0].id))
    });
}

#[test]
fn a_dialog_asked_for_never_opens_on_another_workbook() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((_window, book)) = book(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    two(&mut cx, &book);
    let asks: [fn(&mut Book, &mut gpui::Context<Book>); 4] = [
        Book::ask_wizard,
        Book::ask_evaluate,
        Book::ask_page,
        Book::ask_protect,
    ];
    for (at, ask) in asks.into_iter().enumerate() {
        update(&mut cx, &book, |book, cx| {
            book.core.set_active(Some(book.core.tabs[0].id));
            // Queued input: the question waits for it.
            book.run_active("cell.enter", &["=1+2"], cx);
            ask(book, cx);
            book.core.set_active(Some(book.core.tabs[1].id));
        });
        settle(&cx, |app| {
            let tabs = &book.read(app).core.tabs;
            tabs.iter().all(|tab| tab.view.read(app).settled())
        });
        // The first workbook answers once its reads are done.
        let read = std::rc::Rc::new(std::cell::Cell::new(false));
        let done = read.clone();
        update(&mut cx, &book, |book, cx| {
            book.read_in(
                book.core.tabs[0].id,
                |_, _| Ok(()),
                move |_, _, _, _| done.set(true),
                cx,
            )
        });
        settle(&cx, |_| read.get());
        assert!(
            cx.update(|app| book.read(app).dialog.is_none()),
            "question {at} opened on the other workbook"
        );
    }
}

#[test]
fn a_late_step_leaves_a_newer_evaluation_alone() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((_window, book)) = book(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    blank(&mut cx, &book);
    run(&mut cx, &book, "cell.enter", &["=1+2"]);
    run(&mut cx, &book, "cell.goto", &["A1"]);
    update(&mut cx, &book, |book, cx| book.ask_evaluate(cx));
    settle(&cx, |app| {
        matches!(book.read(app).dialog, Some(Dialog::Evaluate { .. }))
    });
    // Another cell's evaluation opens before the step answers.
    update(&mut cx, &book, |book, cx| {
        book.step_formula(cx);
        let Some(Dialog::Evaluate { address, step, .. }) = &mut book.dialog else {
            unreachable!("the evaluation is open")
        };
        *address = "Sheet1!B1".into();
        step.formula = "=4+5".into();
    });
    let read = std::rc::Rc::new(std::cell::Cell::new(false));
    let done = read.clone();
    update(&mut cx, &book, |book, cx| {
        let id = book.core.active().expect("a tab");
        book.read_in(id, |_, _| Ok(()), move |_, _, _, _| done.set(true), cx)
    });
    settle(&cx, |_| read.get());
    cx.update(|app| {
        let Some(Dialog::Evaluate { address, step, .. }) = &book.read(app).dialog else {
            panic!("the newer evaluation closed");
        };
        assert_eq!(
            (address.as_str(), step.formula.as_str()),
            ("Sheet1!B1", "=4+5")
        );
    });
}
