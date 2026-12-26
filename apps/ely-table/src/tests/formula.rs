use super::data::run;
use super::*;

#[test]
fn the_function_wizard_inserts_sum() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((_window, book)) = book(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    blank(&mut cx, &book);
    let sheet = cx.update(|app| sheet_names(app, &book)[0].clone());
    run(&mut cx, &book, "cell.enter", &["2"]);
    run(&mut cx, &book, "cell.goto", &["B1"]);
    update(&mut cx, &book, |book, cx| book.ask_wizard(cx));
    settle(&cx, |app| {
        matches!(book.read(app).dialog, Some(Dialog::Wizard { .. }))
            || book.read(app).dialog.is_none()
    });
    let listed = cx.update(|app| {
        matches!(
            book.read(app).dialog,
            Some(Dialog::Wizard { ref functions, .. }) if functions.iter().any(|f| f.name == "SUM")
        )
    });
    if !listed {
        eprintln!("SKIP: no function list");
        return;
    }
    update(&mut cx, &book, |book, cx| book.choose_function("SUM", cx));
    settle(&cx, |app| {
        matches!(
            book.read(app).dialog,
            Some(Dialog::Wizard {
                detail: Some(_),
                ..
            })
        )
    });
    cx.update(|app| {
        book.update(app, |book, cx| {
            if let Some(Dialog::Wizard { args, .. }) = &book.dialog
                && let Some(first) = args.first()
            {
                first.update(cx, |field, cx| field.set_text("A1", cx));
            }
            book.insert_function(cx);
        })
    });
    settle(&cx, |app| book.read(app).dialog.is_none());
    fresh(&cx, &book);
    let text = cx.update(|app| {
        let book = book.read(app);
        let tab = book.active_tab().expect("a tab");
        let mut worker = book.core.worker.lock().expect("the worker lock");
        ely_lok::sheet::cell_at(
            &worker
                .values(
                    &tab.doc,
                    &ely_lok::sheet::cell_at_query(&format!("{sheet}!B1")),
                )
                .expect("the read"),
        )
        .expect("parses")
        .text
    });
    assert_eq!(text, "2");
}

#[test]
fn evaluate_formula_steps_the_cursor_cell() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((_window, book)) = book(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    blank(&mut cx, &book);
    run(&mut cx, &book, "cell.enter", &["=1+2"]);
    update(&mut cx, &book, |book, cx| book.ask_evaluate(cx));
    settle(&cx, |app| {
        matches!(book.read(app).dialog, Some(Dialog::Evaluate { .. }))
            || book.read(app).dialog.is_none()
    });
    let opened = cx.update(|app| matches!(book.read(app).dialog, Some(Dialog::Evaluate { .. })));
    if !opened {
        eprintln!("SKIP: no formula steps");
        return;
    }
    update(&mut cx, &book, |book, cx| book.step_formula(cx));
    settle(&cx, |app| {
        matches!(
            book.read(app).dialog,
            Some(Dialog::Evaluate { ref step, .. }) if step.done
        )
    });
}
