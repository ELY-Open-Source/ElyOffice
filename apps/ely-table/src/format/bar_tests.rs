//! The formatting toolbar runs Calc commands end to end.

use ely_gpui_component::theme::Theme;
use ely_office::prelude::*;
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext, px, size};

use crate::book::Book;
use crate::tests::{book, drawn, settle, update};

fn frames(shown: &mut VisualTestContext) {
    for _ in 0..3 {
        shown.update(|window, _| window.refresh());
        shown.run_until_parked();
    }
}

/// Clicks `selector` once a frame draws it.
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
    shown.simulate_click(bounds.center(), Modifiers::none());
    shown.run_until_parked();
}

fn state(app: &gpui::App, book: &Entity<Book>, uno: &str) -> Option<String> {
    book.read(app)
        .active_tab()?
        .view
        .read(app)
        .state(uno)
        .map(str::to_string)
}

fn number_code(app: &gpui::App, book: &Entity<Book>) -> Option<String> {
    book.read(app)
        .panel
        .read(app)
        .number
        .as_ref()
        .map(|(code, _)| code.clone())
}

fn settled(app: &gpui::App, book: &Entity<Book>) -> bool {
    book.read(app)
        .active_tab()
        .is_some_and(|tab| tab.view.read(app).settled())
}

/// A blank workbook drawn with the sheet focused.
fn opened(
    cx: &mut TestAppContext,
    dir: &std::path::Path,
) -> Option<(Entity<Book>, VisualTestContext)> {
    let (_, book) = book(cx, dir)?;
    update(cx, &book, |book, cx| book.new_blank(cx));
    settle(cx, |app| {
        book.read(app)
            .active_tab()
            .is_some_and(|tab| tab.view.read(app).settled() && !tab.extra.sheets.list.is_empty())
    });
    let mut shown = drawn(cx, &book);
    shown.update(|window, app| {
        ely_lok::init(app);
        Theme::update(app, |theme| theme.reduced_motion = true);
        book.update(app, |book, cx| {
            book.own_window(window, cx);
            let focus = book
                .active_tab()
                .expect("open")
                .view
                .read(cx)
                .focus_handle()
                .clone();
            window.focus(&focus, cx);
        });
    });
    frames(&mut shown);
    Some((book, shown))
}

/// Goes to `range` and enters `text` there, if any.
fn put(
    cx: &mut TestAppContext,
    book: &Entity<Book>,
    range: &'static str,
    text: Option<&'static str>,
) {
    update(cx, book, |book, cx| {
        book.run_active("cell.goto", &[range], cx)
    });
    if let Some(text) = text {
        update(cx, book, |book, cx| {
            book.run_active("cell.enter", &[text], cx)
        });
    }
    settle(cx, |app| {
        settled(app, book)
            && book
                .read(app)
                .active_tab()
                .is_some_and(|tab| tab.view.read(app).cell().address == range)
    });
}

/// The panel's read, once it saw the current revision.
fn fresh(cx: &mut TestAppContext, book: &Entity<Book>) -> super::decimals::Shown {
    settle(cx, |app| {
        let panel = book.read(app).panel.read(app);
        let now = book
            .read(app)
            .active_tab()
            .map(|tab| tab.view.read(app).changes().0);
        settled(app, book)
            && !panel.reading
            && panel.read.as_ref().map(|(_, rev)| *rev) == now
            && panel.seen.is_some()
    });
    cx.update(|app| book.read(app).panel.read(app).seen.clone().expect("a read"))
}

#[test]
fn the_toolbar_styles_aligns_decimals_and_undoes() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((book, mut shown)) = opened(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    assert!(
        shown
            .debug_bounds("table-bar-undo Nothing to undo")
            .is_some(),
        "Undo says why it is grey"
    );
    assert!(
        shown
            .debug_bounds("table-bar-redo Nothing to redo")
            .is_some(),
        "Redo says why it is grey"
    );
    update(&mut cx, &book, |book, cx| {
        book.run_active("cell.enter", &["12.5"], cx)
    });
    settle(&cx, |app| {
        book.read(app).active_tab().is_some_and(|tab| {
            tab.view.read(app).settled() && tab.view.read(app).cell().formula == "12.5"
        })
    });
    click(&mut shown, "table-bar format.bold");
    settle(&cx, |app| {
        state(app, &book, ".uno:Bold").as_deref() == Some("true")
    });
    click(&mut shown, "table-bar format.italic");
    settle(&cx, |app| {
        state(app, &book, ".uno:Italic").as_deref() == Some("true")
    });
    click(&mut shown, "table-bar align.center");
    settle(&cx, |app| {
        state(app, &book, ".uno:AlignHorizontalCenter").as_deref() == Some("true")
    });
    click(&mut shown, "table-bar number.decimal");
    settle(&cx, |app| {
        number_code(app, &book).is_some_and(|code| code.contains("0.00"))
    });
    click(&mut shown, "table-bar number.inc_decimals");
    settle(&cx, |app| {
        number_code(app, &book).is_some_and(|code| code.contains("0.000"))
    });
    click(&mut shown, "table-bar number.dec_decimals");
    settle(&cx, |app| {
        number_code(app, &book).is_some_and(|code| code.contains("0.00") && !code.contains("0.000"))
    });
    click(&mut shown, "table-bar-undo Undo");
    settle(&cx, |app| {
        number_code(app, &book).is_some_and(|code| code.contains("0.000"))
    });
    click(&mut shown, "table-bar-redo Redo");
    settle(&cx, |app| {
        number_code(app, &book).is_some_and(|code| code.contains("0.00") && !code.contains("0.000"))
    });
    click(&mut shown, "table-bar format.clear");
    settle(&cx, |app| {
        state(app, &book, ".uno:Bold").as_deref() == Some("false")
    });
    // Two clicks before the state comes back flip twice.
    click(&mut shown, "table-bar cells.wrap");
    settle(&cx, |app| {
        settled(app, &book) && state(app, &book, ".uno:WrapText").as_deref() == Some("true")
    });
    let wrap = shown.debug_bounds("table-bar cells.wrap").expect("drawn");
    shown.simulate_click(wrap.center(), Modifiers::none());
    shown.simulate_click(wrap.center(), Modifiers::none());
    settle(&cx, |app| {
        settled(app, &book) && state(app, &book, ".uno:WrapText").as_deref() == Some("true")
    });
}

#[test]
fn decimal_steps_refuse_mixed_formats_and_formats_without_places() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((book, mut shown)) = opened(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let kind = |app: &gpui::App| {
        book.read(app)
            .panel
            .read(app)
            .number
            .as_ref()
            .map(|(_, kind)| kind.clone())
    };
    put(&mut cx, &book, "A1", Some("12.5"));
    put(&mut cx, &book, "A1", None);
    update(&mut cx, &book, |book, cx| {
        book.run_active("number.currency", &[], cx)
    });
    put(&mut cx, &book, "A2", Some("45000"));
    put(&mut cx, &book, "A2", None);
    update(&mut cx, &book, |book, cx| {
        book.run_active("number.date", &[], cx)
    });
    settle(&cx, |app| {
        settled(app, &book) && kind(app).as_deref() == Some("date")
    });
    let decimals = |app: &gpui::App| book.read(app).panel.read(app).decimals;
    assert_eq!(cx.update(|app| decimals(app)).map(|d| d.mixed), Some(false));
    // A date alone has no places to step.
    let seen = fresh(&mut cx, &book);
    update(&mut cx, &book, |book, cx| {
        book.step_decimals(true, seen, cx)
    });
    put(&mut cx, &book, "A1:A2", None);
    settle(&cx, |app| decimals(app).is_some_and(|d| d.mixed));
    frames(&mut shown);
    // A currency cell would turn the date into currency.
    let seen = fresh(&mut cx, &book);
    update(&mut cx, &book, |book, cx| {
        book.step_decimals(true, seen, cx)
    });
    put(&mut cx, &book, "A2", None);
    settle(&cx, |app| {
        kind(app).as_deref() == Some("date") && decimals(app).is_some_and(|d| !d.mixed)
    });
    let code = cx.update(|app| number_code(app, &book)).expect("read");
    assert!(
        !code.contains('$') && !code.contains(".0"),
        "the date keeps its format: {code}"
    );
}

#[test]
fn a_decimal_step_refuses_a_selection_it_did_not_show() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((book, mut shown)) = opened(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    for at in ["A1", "B1"] {
        put(&mut cx, &book, at, Some("12.5"));
        put(&mut cx, &book, at, None);
        update(&mut cx, &book, |book, cx| {
            book.run_active("number.decimal", &[], cx)
        });
    }
    put(&mut cx, &book, "A1", None);
    let shown_a1 = fresh(&mut cx, &book);
    put(&mut cx, &book, "B1", None);
    let path = dir.path().join("steps.xlsx");
    let id = cx.update(|app| book.read(app).core.tabs[0].id);
    shown.update(|window, app| {
        book.update(app, |book, cx| {
            book.write_as(id, path.clone(), None, window, cx)
        })
    });
    settle(&cx, |app| {
        !book.read(app).exporting(id) && !book.read(app).core.tabs[0].dirty(app)
    });
    fresh(&mut cx, &book);
    let code = cx.update(|app| number_code(app, &book)).expect("read");
    update(&mut cx, &book, |book, cx| {
        book.step_decimals(true, shown_a1, cx)
    });
    let after = fresh(&mut cx, &book);
    assert_eq!(
        cx.update(|app| number_code(app, &book)).expect("read"),
        code,
        "B1 keeps its places"
    );
    assert!(
        cx.update(|app| !book.read(app).core.tabs[0].dirty(app)),
        "the refusal left it saved"
    );
    // The fresh read steps; a refusal does not stick.
    update(&mut cx, &book, |book, cx| {
        book.step_decimals(true, after, cx)
    });
    settle(&cx, |app| {
        number_code(app, &book).is_some_and(|now| now != code)
    });
}

#[test]
fn a_decimal_step_refuses_another_sheet() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((book, _shown)) = opened(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    update(&mut cx, &book, |book, cx| {
        book.run_active("sheet.insert", &["Two", "2"], cx)
    });
    settle(&cx, |app| {
        settled(app, &book)
            && book
                .read(app)
                .active_tab()
                .is_some_and(|tab| tab.extra.sheets.list.len() == 2)
    });
    let show = |cx: &mut TestAppContext, index: usize| {
        update(cx, &book, |book, cx| book.show_sheet(index, cx));
        settle(cx, |app| {
            settled(app, &book)
                && book
                    .read(app)
                    .active_tab()
                    .is_some_and(|tab| tab.extra.sheets.current == index)
        });
    };
    for index in [1, 0] {
        show(&mut cx, index);
        put(&mut cx, &book, "A1", Some("12.5"));
        put(&mut cx, &book, "A1", None);
        update(&mut cx, &book, |book, cx| {
            book.run_active("number.decimal", &[], cx)
        });
    }
    let one = fresh(&mut cx, &book);
    // Showing a sheet moves no revision; the marks name it.
    show(&mut cx, 1);
    fresh(&mut cx, &book);
    let code = cx.update(|app| number_code(app, &book)).expect("read");
    update(&mut cx, &book, |book, cx| book.step_decimals(true, one, cx));
    fresh(&mut cx, &book);
    assert_eq!(
        cx.update(|app| number_code(app, &book)).expect("read"),
        code,
        "Two!A1 keeps its places"
    );
}

/// The control holding focus, and whether it shows whole.
fn focused(shown: &mut VisualTestContext, bar: &Entity<super::Bar>) -> Option<(String, bool)> {
    frames(shown);
    shown.update(|window, app| {
        bar.read(app)
            .follow
            .focused(window, app)
            .map(|(key, item, view)| {
                let whole =
                    item.left() >= view.left() - px(1.0) && item.right() <= view.right() + px(1.0);
                (key.to_string(), whole)
            })
    })
}

#[test]
fn a_focused_button_stays_whole_as_the_bar_narrows() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((book, mut shown)) = opened(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    cx.update(|app| ely_ui::settings::panels::show(false, false, app));
    shown.simulate_resize(size(px(1400.0), px(600.0)));
    shown.update(|window, _| window.activate_window());
    let bar = cx.update(|app| book.read(app).bar.clone());
    for _ in 0..80 {
        shown.update(|window, app| window.focus_next(app));
        if focused(&mut shown, &bar).is_some_and(|(key, _)| key == "clear") {
            break;
        }
    }
    assert_eq!(
        focused(&mut shown, &bar),
        Some(("clear".to_string(), true)),
        "Tab reaches Clear Formatting whole"
    );
    // A narrower window clips it unless the bar follows.
    shown.simulate_resize(size(px(420.0), px(600.0)));
    assert_eq!(
        focused(&mut shown, &bar),
        Some(("clear".to_string(), true)),
        "the window narrowed"
    );
    shown.simulate_resize(size(px(1100.0), px(600.0)));
    assert_eq!(
        focused(&mut shown, &bar),
        Some(("clear".to_string(), true)),
        "the window widened"
    );
    // The same window; the right panel takes room.
    let width = |shown: &mut VisualTestContext| {
        shown.update(|window, app| {
            bar.read(app)
                .follow
                .focused(window, app)
                .expect("a focused tool")
                .2
                .size
                .width
        })
    };
    let before = width(&mut shown);
    cx.update(|app| ely_ui::settings::panels::show(false, true, app));
    assert_eq!(
        focused(&mut shown, &bar),
        Some(("clear".to_string(), true)),
        "the right panel opened"
    );
    assert!(
        width(&mut shown) < before - px(100.0),
        "the panel narrowed the bar"
    );
}

#[test]
fn the_panel_merges_and_splits_a_range() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((book, mut shown)) = opened(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    cx.update(|app| ely_ui::settings::panels::show(false, true, app));
    settle(&cx, |app| {
        state(app, &book, ".uno:MergeCells").as_deref() == Some("disabled")
    });
    // The window's toasts live on its root.
    let root = shown.update(|window, app| {
        let root = ely_ui::document_root(
            ely_platform::AppId::Table,
            book.clone().into(),
            &ely_ui::commands::FILE,
            Vec::new(),
            window,
            app,
        );
        book.update(app, |book, _| book.core.root = root.downgrade());
        root
    });
    // One cell: a press reaching the merge would warn.
    click(&mut shown, "table-panel cells.merge off");
    put(&mut cx, &book, "E1:F1", None);
    assert!(
        cx.update(|app| root.read(app).toasts(app)).is_empty(),
        "a grey Merge does nothing"
    );
    settle(&cx, |app| {
        state(app, &book, ".uno:MergeCells").as_deref() == Some("enabled")
    });
    click(&mut shown, "table-panel cells.merge");
    settle(&cx, |app| {
        state(app, &book, ".uno:SplitCell").as_deref() == Some("enabled")
    });
    click(&mut shown, "table-panel cells.split");
    settle(&cx, |app| {
        state(app, &book, ".uno:SplitCell").as_deref() == Some("disabled")
    });
    // Two cells with data: the panel asks before merging.
    put(&mut cx, &book, "A1", Some("one"));
    put(&mut cx, &book, "B1", Some("two"));
    put(&mut cx, &book, "A1:B1", None);
    settle(&cx, |app| {
        state(app, &book, ".uno:MergeCells").as_deref() == Some("enabled")
    });
    click(&mut shown, "table-panel cells.merge");
    settle(&cx, |app| book.read(app).dialog.is_some());
    cx.update(|app| {
        assert_eq!(
            state(app, &book, ".uno:SplitCell").as_deref(),
            Some("disabled"),
            "nothing merged before the answer"
        );
    });
}

/// Clicks `selector`; waits for the kernel to report `uno`.
fn press(
    cx: &mut TestAppContext,
    shown: &mut VisualTestContext,
    book: &Entity<Book>,
    (selector, uno): (&'static str, &str),
) {
    let revision = |app: &gpui::App| {
        book.read(app)
            .active_tab()
            .map(|tab| tab.view.read(app).changes().0)
    };
    let before = cx.update(|app| revision(app));
    click(shown, selector);
    settle(cx, |app| {
        settled(app, book)
            && revision(app) != before
            && state(app, book, uno).as_deref() == Some("true")
    });
}

#[test]
fn an_excel_centered_cell_shows_middle_and_each_press_lights_its_own() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((book, mut shown)) = opened(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    // A copy: the kernel locks what it opens.
    let path = dir.path().join("centered.xlsx");
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/table/centered.xlsx");
    std::fs::copy(fixture, &path).expect("copies");
    update(&mut cx, &book, |book, cx| book.open_file(path.clone(), cx));
    settle(&cx, |app| {
        book.read(app)
            .active_tab()
            .is_some_and(|tab| tab.name.contains("centered") && tab.view.read(app).settled())
    });
    put(&mut cx, &book, "A1", None);
    settle(&cx, |app| {
        state(app, &book, ".uno:AlignVCenter").as_deref() == Some("true")
    });
    press(
        &mut cx,
        &mut shown,
        &book,
        ("table-bar align.top", ".uno:AlignTop"),
    );
    press(
        &mut cx,
        &mut shown,
        &book,
        ("table-bar align.bottom", ".uno:AlignBottom"),
    );
    settle(&cx, |app| {
        state(app, &book, ".uno:AlignTop").as_deref() == Some("false")
            && state(app, &book, ".uno:AlignVCenter").as_deref() == Some("false")
    });
    cx.update(|app| {
        assert_eq!(
            state(app, &book, ".uno:AlignHorizontalCenter").as_deref(),
            Some("true"),
            "left and right stay as Excel set them"
        );
    });
}

#[test]
fn tab_keeps_the_focused_button_in_a_narrow_bar() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((book, mut shown)) = opened(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    shown.simulate_resize(size(px(420.0), px(600.0)));
    // Focus events fire only in an active window.
    shown.update(|window, _| window.activate_window());
    frames(&mut shown);
    let bar = cx.update(|app| book.read(app).bar.clone());
    let focused = |shown: &mut VisualTestContext| focused(shown, &bar);
    let mut forth = Vec::new();
    for _ in 0..80 {
        shown.update(|window, app| window.focus_next(app));
        if let Some(hit) = focused(&mut shown) {
            forth.push(hit);
        }
        if forth.last().is_some_and(|(key, _)| *key == "clear") {
            break;
        }
    }
    assert!(
        forth.iter().any(|(key, _)| *key == "clear"),
        "Tab reaches Clear Formatting: {forth:?}"
    );
    assert!(
        forth.iter().all(|(_, whole)| *whole),
        "each focused control shows whole: {forth:?}"
    );
    let mut back = Vec::new();
    for _ in 0..80 {
        shown.update(|window, app| window.focus_prev(app));
        if let Some(hit) = focused(&mut shown) {
            back.push(hit);
        }
        if back.last().is_some_and(|(key, _)| *key == "font") {
            break;
        }
    }
    // Undo is grey on a new workbook.
    assert!(
        back.iter().any(|(key, _)| *key == "font"),
        "Shift+Tab reaches the font: {back:?}"
    );
    assert!(
        back.iter().all(|(_, whole)| *whole),
        "each control shows whole going back: {back:?}"
    );
}
