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
