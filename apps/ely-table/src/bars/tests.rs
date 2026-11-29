//! Formula bar expand, confirm, cancel, name picker and picking.

use ely_gpui_component::theme::Theme;
use ely_office::prelude::*;
use gpui::{Entity, Modifiers, MouseButton, TestAppContext, VisualTestContext};

use crate::book::Book;
use crate::tests::{Whole, settle, update};

fn frames(shown: &mut VisualTestContext) {
    for _ in 0..3 {
        shown.update(|window, _| window.refresh());
        shown.run_until_parked();
    }
}

#[track_caller]
fn click(shown: &mut VisualTestContext, selector: &'static str) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    let bounds = loop {
        frames(shown);
        if let Some(bounds) = shown.debug_bounds(selector) {
            break bounds;
        }
        assert!(std::time::Instant::now() < deadline, "no {selector} in a minute");
    };
    shown.simulate_mouse_move(bounds.center(), None, Modifiers::none());
    shown.simulate_mouse_down(bounds.center(), MouseButton::Left, Modifiers::none());
    shown.simulate_mouse_up(bounds.center(), MouseButton::Left, Modifiers::none());
    shown.run_until_parked();
}

fn formula_text(app: &gpui::App, book: &Entity<Book>) -> String {
    book.read(app).bars.active_formula().read(app).text().to_string()
}

#[test]
fn formula_bar_expands_confirms_cancels_and_picks_names() {
    use gpui::AppContext as _;
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(install) = ely_lok::test_install() else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let (worker, stop) = ely_office::lok::test_worker(&install);
    let work = dir.path().join("work");
    std::fs::create_dir_all(&work).expect("work dir");
    cx.update(|app| {
        ely_gpui_component::init_for_tests(app);
        ely_ui::settings::install_defaults(app);
        ely_ui::i18n::install_as("en-US", app);
        ely_lok::init(app);
        Theme::update(app, |theme| theme.reduced_motion = true);
        ely_ui::set_document_menus(ely_platform::AppId::Table, &ely_ui::commands::FILE, Vec::new(), app);
    });
    let mut handle = None;
    let window = cx.add_window(|window, app| {
        let book = app.new(|cx| Book::new(ely_office::Core::new(worker, stop, work, cx), window, cx));
        book.update(app, |book, cx| {
            book.core.window = Some(window.window_handle());
            book.own_window(window, cx);
        });
        ely_ui::tray::testing::opened(ely_platform::AppId::Table, window.window_handle(), app);
        handle = Some(book.clone());
        Whole(book)
    });
    let book = handle.expect("book");
    let mut shown = VisualTestContext::from_window(window.into(), &cx);
    shown.update(|window, _| window.activate_window());
    update(&mut cx, &book, |book, cx| book.new_blank(cx));
    settle(&cx, |app| {
        book.read(app).active_tab().is_some_and(|tab| tab.view.read(app).settled() && !tab.extra.sheets.list.is_empty())
    });
    let sheet = cx.update(|app| book.read(app).active_tab().expect("open").extra.sheets.list[0].name.clone());
    update(&mut cx, &book, |book, cx| {
        book.run_active("names.define", &["Total", &format!("{sheet}!$B$2:$B$4"), ""], cx);
        book.run_active("cell.goto", &["A1"], cx);
    });
    settle(&cx, |app| {
        book.read(app).active_tab().is_some_and(|tab| tab.view.read(app).settled() && tab.view.read(app).cell().address == "A1")
    });
    frames(&mut shown);
    // Focus formula bar, type a value, expand, then confirm.
    shown.update(|window, app| {
        let input = book.read(app).bars.formula.clone();
        let focus = input.read(app).focus().clone();
        window.focus(&focus, app);
        input.update(app, |input, cx| input.set_text("42", cx));
    });
    frames(&mut shown);
    assert!(cx.update(|app| book.read(app).bars.is_formula_active()), "focusing formula activates bar");
    assert!(!cx.update(|app| book.read(app).bars.expanded));
    click(&mut shown, "table-formula-expand");
    frames(&mut shown);
    assert!(cx.update(|app| book.read(app).bars.expanded));
    assert!(cx.update(|app| book.read(app).bars.is_formula_active()), "expanding keeps bar active");
    assert_eq!(cx.update(|app| formula_text(app, &book)), "42");
    click(&mut shown, "table-formula-confirm");
    frames(&mut shown);
    assert!(!cx.update(|app| book.read(app).bars.is_formula_active()), "confirming leaves bar");
    settle(&cx, |app| {
        book.read(app).active_tab().is_some_and(|tab| tab.view.read(app).settled() && tab.view.read(app).cell().formula == "42")
    });
    // Cancel discards the draft and restores the cell formula.
    shown.update(|window, app| {
        let input = book.read(app).bars.active_formula().clone();
        let focus = input.read(app).focus().clone();
        window.focus(&focus, app);
        input.update(app, |input, cx| input.set_text("99", cx));
    });
    frames(&mut shown);
    click(&mut shown, "table-formula-cancel");
    frames(&mut shown);
    assert_eq!(cx.update(|app| formula_text(app, &book)), "42");
    // Pick a cell reference while editing a formula in C1.
    update(&mut cx, &book, |book, cx| book.run_active("cell.goto", &["C1"], cx));
    settle(&cx, |app| {
        book.read(app).active_tab().is_some_and(|tab| tab.view.read(app).settled() && tab.view.read(app).cell().address == "C1")
    });
    frames(&mut shown);
    shown.update(|window, app| {
        let input = book.read(app).bars.active_formula().clone();
        let focus = input.read(app).focus().clone();
        window.focus(&focus, app);
        input.update(app, |input, cx| {
            input.set_text("=", cx);
            input.select(1..1, cx);
        });
    });
    frames(&mut shown);
    // Blurring to the grid enters reference picking.
    shown.update(|window, app| {
        let focus = book.read(app).active_tab().expect("open").view.read(app).focus_handle().clone();
        window.focus(&focus, app);
    });
    frames(&mut shown);
    update(&mut cx, &book, |book, cx| book.run_active("cell.goto", &["A1"], cx));
    settle(&cx, |app| formula_text(app, &book) == "=A1");
    click(&mut shown, "table-formula-confirm");
    settle(&cx, |app| {
        book.read(app).active_tab().is_some_and(|tab| {
            let view = tab.view.read(app);
            view.settled() && view.cell().address == "C1" && view.cell().formula == "=A1"
        })
    });
    // Load defined names and jump via the picker.
    update(&mut cx, &book, |book, cx| book.load_defined_names(cx));
    settle(&cx, |app| book.read(app).bars.defined.iter().any(|n| n.name == "Total"));
    click(&mut shown, "table-name-picker");
    click(&mut shown, "table-name-item Total");
    settle(&cx, |app| {
        book.read(app).active_tab().is_some_and(|tab| {
            let view = tab.view.read(app);
            view.settled() && view.cell().address != "C1"
        })
    });
    let selected = cx.update(|app| {
        let book = book.read(app);
        let tab = book.active_tab().expect("open");
        let mut worker = book.core.worker.lock().expect("worker");
        let json = worker.values(&tab.doc, ely_lok::sheet::SELECTED).expect("selected");
        ely_lok::sheet::selected_range(&json).expect("parses").expect("one").range
    });
    assert!(selected.ends_with("!$B$2:$B$4"), "got {selected}");
}
