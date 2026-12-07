//! Formula bar confirm, cancel and the name picker.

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
        assert!(
            std::time::Instant::now() < deadline,
            "no {selector} in a minute"
        );
    };
    shown.simulate_mouse_move(bounds.center(), None, Modifiers::none());
    shown.simulate_mouse_down(bounds.center(), MouseButton::Left, Modifiers::none());
    shown.simulate_mouse_up(bounds.center(), MouseButton::Left, Modifiers::none());
    shown.run_until_parked();
}

fn formula_text(app: &gpui::App, book: &Entity<Book>) -> String {
    book.read(app).bars.formula.read(app).text().to_string()
}

/// A blank book in a window, the UI in `locale`.
fn open_book(
    cx: &mut TestAppContext,
    dir: &std::path::Path,
    locale: &'static str,
) -> Option<(Entity<Book>, VisualTestContext)> {
    use gpui::AppContext as _;
    let install = ely_lok::test_install()?;
    let (worker, stop) = ely_office::lok::test_worker(&install);
    let work = dir.join("work");
    std::fs::create_dir_all(&work).expect("work dir");
    cx.update(|app| {
        ely_gpui_component::init_for_tests(app);
        ely_ui::settings::install_defaults(app);
        ely_ui::i18n::install_as(locale, app);
        ely_lok::init(app);
        super::bind_keys(app);
        Theme::update(app, |theme| theme.reduced_motion = true);
        ely_ui::set_document_menus(
            ely_platform::AppId::Table,
            &ely_ui::commands::FILE,
            Vec::new(),
            app,
        );
    });
    let mut handle = None;
    let window = cx.add_window(|window, app| {
        let book =
            app.new(|cx| Book::new(ely_office::Core::new(worker, stop, work, cx), window, cx));
        book.update(app, |book, cx| {
            book.core.window = Some(window.window_handle());
            book.own_window(window, cx);
        });
        ely_ui::tray::testing::opened(ely_platform::AppId::Table, window.window_handle(), app);
        handle = Some(book.clone());
        Whole(book)
    });
    let book = handle.expect("book");
    let mut shown = VisualTestContext::from_window(window.into(), cx);
    shown.update(|window, _| window.activate_window());
    update(cx, &book, |book, cx| book.new_blank(cx));
    settle(cx, |app| {
        book.read(app)
            .active_tab()
            .is_some_and(|tab| tab.view.read(app).settled() && !tab.extra.sheets.list.is_empty())
    });
    Some((book, shown))
}

/// Types `text` in the formula bar for `address` and confirms.
fn enter(
    cx: &mut TestAppContext,
    shown: &mut VisualTestContext,
    book: &Entity<Book>,
    address: &str,
    text: &str,
) {
    update(cx, book, |book, cx| {
        book.run_active("cell.goto", &[address], cx)
    });
    settle(cx, |app| {
        book.read(app).active_tab().is_some_and(|tab| {
            tab.view.read(app).settled() && tab.view.read(app).cell().address == address
        })
    });
    frames(shown);
    shown.update(|window, app| {
        let input = book.read(app).bars.formula.clone();
        let focus = input.read(app).focus().clone();
        window.focus(&focus, app);
        input.update(app, |input, cx| input.set_text(text, cx));
    });
    frames(shown);
    // Enter confirms, though the field is multi-line.
    shown.simulate_keystrokes("enter");
    settle(cx, |app| {
        !book.read(app).bars.is_formula_active()
            && book
                .read(app)
                .active_tab()
                .is_some_and(|tab| tab.view.read(app).settled())
    });
}

/// The shown value of `address`.
fn value(cx: &mut TestAppContext, book: &Entity<Book>, address: &str) -> String {
    update(cx, book, |book, cx| {
        book.run_active("cell.goto", &[address], cx)
    });
    settle(cx, |app| {
        book.read(app).active_tab().is_some_and(|tab| {
            tab.view.read(app).settled() && tab.view.read(app).cell().address == address
        })
    });
    cx.update(|app| {
        let book = book.read(app);
        let tab = book.active_tab().expect("open");
        let mut worker = book.core.worker.lock().expect("worker");
        tab.doc
            .selection_text(&mut worker)
            .expect("the text")
            .replace("\r\n", "\n")
    })
}

#[test]
fn formula_bar_confirms_cancels_and_picks_names() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((book, mut shown)) = open_book(&mut cx, dir.path(), "en-US") else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let sheet = cx.update(|app| {
        book.read(app).active_tab().expect("open").extra.sheets.list[0]
            .name
            .clone()
    });
    update(&mut cx, &book, |book, cx| {
        book.run_active(
            "names.define",
            &["Total", &format!("{sheet}!$B$2:$B$4"), ""],
            cx,
        );
        book.run_active("cell.goto", &["A1"], cx);
    });
    settle(&cx, |app| {
        book.read(app).active_tab().is_some_and(|tab| {
            tab.view.read(app).settled() && tab.view.read(app).cell().address == "A1"
        })
    });
    frames(&mut shown);
    // Focus formula bar, type a value, then confirm.
    shown.update(|window, app| {
        let input = book.read(app).bars.formula.clone();
        let focus = input.read(app).focus().clone();
        window.focus(&focus, app);
        input.update(app, |input, cx| input.set_text("42", cx));
    });
    frames(&mut shown);
    assert!(
        cx.update(|app| book.read(app).bars.is_formula_active()),
        "focusing formula activates bar"
    );
    assert_eq!(cx.update(|app| formula_text(app, &book)), "42");
    // Expanding and back keeps the draft and the edit.
    let rows =
        |cx: &mut TestAppContext| cx.update(|app| book.read(app).bars.formula.read(app).rows());
    click(&mut shown, "table-formula-expand");
    frames(&mut shown);
    assert_eq!(rows(&mut cx), Some((3, 6)), "the bar shows several lines");
    shown.dispatch_action(super::ToggleFormulaBar);
    frames(&mut shown);
    assert_eq!(
        rows(&mut cx),
        Some((1, 1)),
        "the shortcut's action returns to one row"
    );
    assert!(
        cx.update(|app| book.read(app).bars.is_formula_active()),
        "the edit goes on"
    );
    assert_eq!(cx.update(|app| formula_text(app, &book)), "42");
    click(&mut shown, "table-formula-confirm");
    frames(&mut shown);
    assert!(
        !cx.update(|app| book.read(app).bars.is_formula_active()),
        "confirming leaves bar"
    );
    settle(&cx, |app| {
        book.read(app).active_tab().is_some_and(|tab| {
            tab.view.read(app).settled() && tab.view.read(app).cell().formula == "42"
        })
    });
    // Cancel discards the draft and restores the cell formula.
    shown.update(|window, app| {
        let input = book.read(app).bars.formula.clone();
        let focus = input.read(app).focus().clone();
        window.focus(&focus, app);
        input.update(app, |input, cx| input.set_text("99", cx));
    });
    frames(&mut shown);
    click(&mut shown, "table-formula-cancel");
    frames(&mut shown);
    assert_eq!(cx.update(|app| formula_text(app, &book)), "42");
    // The grid takes focus: the draft goes unentered.
    shown.update(|window, app| {
        let input = book.read(app).bars.formula.clone();
        let focus = input.read(app).focus().clone();
        window.focus(&focus, app);
        input.update(app, |input, cx| input.set_text("=", cx));
    });
    frames(&mut shown);
    shown.update(|window, app| {
        let focus = book
            .read(app)
            .active_tab()
            .expect("open")
            .view
            .read(app)
            .focus_handle()
            .clone();
        window.focus(&focus, app);
    });
    frames(&mut shown);
    assert!(
        !cx.update(|app| book.read(app).bars.is_formula_active()),
        "the grid ends the edit"
    );
    assert_eq!(cx.update(|app| formula_text(app, &book)), "42");
    // Opening reads the names afresh; the list waits for it.
    click(&mut shown, "table-name-picker");
    settle(&cx, |app| {
        book.read(app)
            .bars
            .defined
            .as_ref()
            .is_some_and(|(_, names)| names.iter().any(|n| n.name == "Total"))
    });
    frames(&mut shown);
    click(&mut shown, "table-name-item Total");
    settle(&cx, |app| {
        book.read(app).active_tab().is_some_and(|tab| {
            let view = tab.view.read(app);
            view.settled() && view.cell().address != "A1"
        })
    });
    let selected = cx.update(|app| {
        let book = book.read(app);
        let tab = book.active_tab().expect("open");
        let mut worker = book.core.worker.lock().expect("worker");
        let json = worker
            .values(&tab.doc, ely_lok::sheet::SELECTED)
            .expect("selected");
        ely_lok::sheet::selected_range(&json)
            .expect("parses")
            .expect("one")
            .range
    });
    assert!(selected.ends_with("!$B$2:$B$4"), "got {selected}");
}

/// The functions the kernel offers to the bar's draft.
fn offered(app: &gpui::App, book: &Entity<Book>) -> Vec<String> {
    let tab = book.read(app).active_tab().expect("open");
    tab.view
        .read(app)
        .draft_functions()
        .iter()
        .map(|item| item.label.to_string())
        .collect()
}

#[test]
fn the_formula_bar_offers_the_kernel_s_functions_and_takes_one() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((book, mut shown)) = open_book(&mut cx, dir.path(), "en-US") else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    update(&mut cx, &book, |book, cx| {
        book.run_active("cell.goto", &["C3"], cx)
    });
    settle(&cx, |app| {
        book.read(app).active_tab().is_some_and(|tab| {
            tab.view.read(app).settled() && tab.view.read(app).cell().address == "C3"
        })
    });
    frames(&mut shown);
    shown.update(|window, app| {
        let input = book.read(app).bars.formula.clone();
        let focus = input.read(app).focus().clone();
        window.focus(&focus, app);
        input.update(app, |input, cx| input.set_text("=SU", cx));
    });
    settle(&cx, |app| {
        offered(app, &book).iter().any(|name| name == "SUMIF")
    });
    frames(&mut shown);
    let bar = shown.debug_bounds("table-formula").expect("the bar");
    let hints = shown
        .debug_bounds("table-formula-hints")
        .expect("the list shows");
    assert!(hints.top() >= bar.bottom(), "the list shows under the bar");
    let second = cx.update(|app| offered(app, &book)[1].clone());
    shown.simulate_keystrokes("down enter");
    frames(&mut shown);
    assert_eq!(
        cx.update(|app| formula_text(app, &book)),
        format!("={second}("),
        "Enter takes the second offer"
    );
    assert!(
        cx.update(|app| book.read(app).bars.is_formula_active()),
        "taking one keeps the bar's edit"
    );
    settle(&cx, |app| {
        book.read(app)
            .active_tab()
            .is_some_and(|tab| tab.view.read(app).draft_usage().is_some())
    });
    shown.simulate_keystrokes("escape");
    settle(&cx, |app| {
        !book.read(app).bars.is_formula_active()
            && book
                .read(app)
                .active_tab()
                .is_some_and(|tab| tab.view.read(app).settled())
    });
    assert_eq!(
        value(&mut cx, &book, "C3"),
        "",
        "a cancelled draft enters nothing"
    );
    let draft = |shown: &mut VisualTestContext, text: &'static str| {
        shown.update(|window, app| {
            let input = book.read(app).bars.formula.clone();
            let focus = input.read(app).focus().clone();
            window.focus(&focus, app);
            input.update(app, |input, cx| input.set_text(text, cx));
        });
    };
    // A list for an older draft takes no Enter.
    draft(&mut shown, "=SU");
    settle(&cx, |app| {
        offered(app, &book).iter().any(|name| name == "SUMIF")
    });
    frames(&mut shown);
    draft(&mut shown, "=1");
    shown.simulate_keystrokes("enter");
    settle(&cx, |app| {
        !book.read(app).bars.is_formula_active()
            && book
                .read(app)
                .active_tab()
                .is_some_and(|tab| tab.view.read(app).settled())
    });
    assert_eq!(
        value(&mut cx, &book, "C3"),
        "1",
        "Enter enters the current draft"
    );
    // A click takes a function; an older list's takes none.
    draft(&mut shown, "=SU");
    settle(&cx, |app| {
        offered(app, &book).iter().any(|name| name == "SUMIF")
    });
    frames(&mut shown);
    let (list, first) = (
        shown
            .debug_bounds("table-formula-hints")
            .expect("the list shows"),
        cx.update(|app| offered(app, &book)[0].clone()),
    );
    shown.simulate_click(
        list.origin + gpui::point(gpui::px(12.0), gpui::px(12.0)),
        Modifiers::none(),
    );
    assert_eq!(
        cx.update(|app| formula_text(app, &book)),
        format!("={first}("),
        "a click takes the first offer"
    );
    draft(&mut shown, "=SU");
    settle(&cx, |app| {
        offered(app, &book).iter().any(|name| name == "SUMIF")
    });
    draft(&mut shown, "=1");
    shown.update(|window, app| book.update(app, |book, cx| book.pick_offer(&first, window, cx)));
    assert_eq!(
        cx.update(|app| formula_text(app, &book)),
        "=1",
        "the old list's pick is refused"
    );
    shown.simulate_keystrokes("escape");
    settle(&cx, |app| {
        !book.read(app).bars.is_formula_active()
            && book
                .read(app)
                .active_tab()
                .is_some_and(|tab| tab.view.read(app).settled())
    });
    // A grid click mid-draft selects the cell.
    draft(&mut shown, "=SU");
    settle(&cx, |app| {
        offered(app, &book).iter().any(|name| name == "SUMIF")
    });
    frames(&mut shown);
    // A cell clear of the list.
    let hints = shown
        .debug_bounds("table-formula-hints")
        .expect("the list shows");
    let (column, at) = (1..12)
        .map(|column| {
            (
                column,
                crate::tests::menu::spot(&mut shown, &book, column, 7, None),
            )
        })
        .find(|(_, at)| !hints.contains(at))
        .expect("a cell beside the list");
    shown.simulate_click(at, Modifiers::none());
    let want = format!("{}8", char::from(b'A' + column as u8));
    settle(&cx, |app| {
        book.read(app).active_tab().is_some_and(|tab| {
            tab.view.read(app).settled() && tab.view.read(app).cell().address == want
        })
    });
    assert_eq!(
        value(&mut cx, &book, "C3"),
        "1",
        "the draft entered nothing"
    );
}

#[test]
fn a_name_s_range_says_its_sheet() {
    assert!(super::on_sheet("Sheet2!$B$2:$B$4", "Sheet2"));
    assert!(super::on_sheet("'Q4 ''Plan'''!$B$2", "Q4 'Plan'"));
    assert!(!super::on_sheet("Sheet1!$B$2", "Sheet2"));
    assert!(
        !super::on_sheet("$B$2", "Sheet2"),
        "a range without a sheet"
    );
}

#[test]
fn excel_formulas_enter_through_the_bar_in_a_chinese_ui() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((book, mut shown)) = open_book(&mut cx, dir.path(), "zh-CN") else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    for (address, number) in [("B1", "1"), ("B2", "2"), ("B3", "3")] {
        enter(&mut cx, &mut shown, &book, address, number);
    }
    // Full-width marks stay errors, never 504 or 509 (#187).
    let forms = [
        ("=SUM(B1:B3)", "6"),
        ("=SUM(B1,B2)", "3"),
        ("=SUM(B1;B2)", "3"),
        ("=VLOOKUP(2;B1:B3;1;0)", "2"),
        ("=VLOOKUP(2,B1:B3,1,0)", "2"),
        ("=SUMIFS(B1:B3,B1:B3,\">1\")", "5"),
        ("=SUM(B1，B2)", "Err:501"),
        ("=SUM(B1：B3)", "#NAME?"),
        ("=SUM（B1:B3）", "Err:501"),
    ];
    for (at, (form, _)) in forms.iter().enumerate() {
        enter(&mut cx, &mut shown, &book, &format!("C{}", at + 1), form);
    }
    for (at, (form, want)) in forms.iter().enumerate() {
        assert_eq!(
            value(&mut cx, &book, &format!("C{}", at + 1)),
            *want,
            "{form}"
        );
    }
}
