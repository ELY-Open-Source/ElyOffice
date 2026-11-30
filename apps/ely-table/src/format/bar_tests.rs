//! The formatting toolbar runs Calc commands end to end.

use ely_gpui_component::theme::Theme;
use ely_office::prelude::*;
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext};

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
        assert!(std::time::Instant::now() < deadline, "no {selector} in a minute");
    };
    shown.simulate_click(bounds.center(), Modifiers::none());
    shown.run_until_parked();
}

fn state(app: &gpui::App, book: &Entity<Book>, uno: &str) -> Option<String> {
    book.read(app).active_tab()?.view.read(app).state(uno).map(str::to_string)
}

fn number_code(app: &gpui::App, book: &Entity<Book>) -> Option<String> {
    book.read(app).panel.read(app).number.as_ref().map(|(code, _)| code.clone())
}

#[test]
fn the_toolbar_styles_aligns_decimals_and_undoes() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((_, book)) = book(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    update(&mut cx, &book, |book, cx| book.new_blank(cx));
    settle(&cx, |app| {
        book.read(app).active_tab().is_some_and(|tab| tab.view.read(app).settled() && !tab.extra.sheets.list.is_empty())
    });
    let mut shown = drawn(&mut cx, &book);
    shown.update(|window, app| {
        ely_lok::init(app);
        Theme::update(app, |theme| theme.reduced_motion = true);
        book.update(app, |book, cx| {
            book.own_window(window, cx);
            let focus = book.active_tab().expect("open").view.read(cx).focus_handle().clone();
            window.focus(&focus, cx);
        });
    });
    frames(&mut shown);
    assert!(shown.debug_bounds("table-bar-undo Nothing to undo").is_some(), "Undo says why it is grey");
    assert!(shown.debug_bounds("table-bar-redo Nothing to redo").is_some(), "Redo says why it is grey");
    update(&mut cx, &book, |book, cx| book.run_active("cell.enter", &["12.5"], cx));
    settle(&cx, |app| {
        book.read(app).active_tab().is_some_and(|tab| tab.view.read(app).settled() && tab.view.read(app).cell().formula == "12.5")
    });
    click(&mut shown, "table-bar format.bold");
    settle(&cx, |app| state(app, &book, ".uno:Bold").as_deref() == Some("true"));
    click(&mut shown, "table-bar format.italic");
    settle(&cx, |app| state(app, &book, ".uno:Italic").as_deref() == Some("true"));
    click(&mut shown, "table-bar align.center");
    settle(&cx, |app| state(app, &book, ".uno:AlignHorizontalCenter").as_deref() == Some("true"));
    click(&mut shown, "table-bar number.decimal");
    settle(&cx, |app| number_code(app, &book).is_some_and(|code| code.contains("0.00")));
    click(&mut shown, "table-bar number.inc_decimals");
    settle(&cx, |app| number_code(app, &book).is_some_and(|code| code.contains("0.000")));
    click(&mut shown, "table-bar number.dec_decimals");
    settle(&cx, |app| number_code(app, &book).is_some_and(|code| code.contains("0.00") && !code.contains("0.000")));
    click(&mut shown, "table-bar-undo Undo");
    settle(&cx, |app| number_code(app, &book).is_some_and(|code| code.contains("0.000")));
    click(&mut shown, "table-bar-redo Redo");
    settle(&cx, |app| number_code(app, &book).is_some_and(|code| code.contains("0.00") && !code.contains("0.000")));
    click(&mut shown, "table-bar format.clear");
    settle(&cx, |app| state(app, &book, ".uno:Bold").as_deref() == Some("false"));
}
