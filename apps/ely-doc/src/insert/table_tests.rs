//! Table Tools, Edit Header and Edit Footer (GitHub #290).

use ely_office::prelude::*;
use gpui::TestAppContext;

use super::{EditFooter, EditHeader, SplitTable, TableToTextTabs, Tables, TextToTableCommas};
use crate::props::bar_tests::typed;
use crate::tests::{settle, settled, text_of, type_into, with_window, written};

/// What `flat` holds between `<tag>` and `</tag>`.
fn part<'a>(flat: &'a str, tag: &str) -> &'a str {
    let (_, rest) = flat.split_once(&format!("<{tag}>")).expect("it opens");
    rest.split_once(&format!("</{tag}>")).expect("it closes").0
}

#[test]
fn text_turns_into_a_table_and_typing_lands_in_header_and_footer() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((docs, mut shown)) = typed(&mut cx, dir.path(), "Name,City") else {
        return eprintln!("SKIP: no LOK build");
    };
    let id = cx.update(|app| docs.read(app).active_tab().expect("a tab").id);
    let offers = |app: &gpui::App, want: Tables| docs.read(app).menu_now(app).6 == want;
    settle(&cx, |app| offers(app, Tables::default()));
    with_window(&mut cx, &docs, |docs, _, cx| {
        docs.run_active("edit.select_all", &[], cx)
    });
    let text = Tables {
        from_text: true,
        ..Default::default()
    };
    settle(&cx, |app| offers(app, text));
    shown.dispatch_action(TextToTableCommas);
    settle(&cx, |app| docs.read(app).menu_now(app).6.to_text);

    for (part, words) in [("header", "HeaderTitle"), ("footer", "FooterNote")] {
        match part {
            "header" => shown.dispatch_action(EditHeader),
            _ => shown.dispatch_action(EditFooter),
        }
        settled(&cx, &docs);
        type_into(&mut cx, &docs, words);
        settled(&cx, &docs);
    }
    let path = dir.path().join("parts.docx");
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.write_as(id, path.clone(), None, window, cx)
    });
    written(&cx, &path, None);
    let flat = text_of(&mut cx, &docs, &path);
    assert!(part(&flat, "style:header").contains("HeaderTitle"));
    assert!(part(&flat, "style:footer").contains("FooterNote"));
    let body = part(&flat, "office:text");
    assert_eq!(body.matches("<table:table ").count(), 1, "one table");
    assert_eq!(body.matches("<table:table-cell").count(), 2, "two cells");
    assert!(!body.contains("HeaderTitle") && !body.contains("FooterNote"));
}

#[test]
fn a_table_splits_and_turns_back_into_text_from_the_menu() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((docs, mut shown)) = typed(&mut cx, dir.path(), "Name,City") else {
        return eprintln!("SKIP: no LOK build");
    };
    shown.simulate_keystrokes("enter");
    type_into(&mut cx, &docs, "Ada,London");
    with_window(&mut cx, &docs, |docs, _, cx| {
        docs.run_active("edit.select_all", &[], cx)
    });
    let tables = |app: &gpui::App| docs.read(app).menu_now(app).6;
    settle(&cx, |app| tables(app).from_text);
    shown.dispatch_action(TextToTableCommas);
    settle(&cx, |app| tables(app).to_text);
    // The heading row has nothing above to part from.
    settled(&cx, &docs);
    if !cx.update(|app| tables(app).split) {
        shown.simulate_keystrokes("down");
    }
    settle(&cx, |app| tables(app).split);
    shown.dispatch_action(SplitTable);
    settled(&cx, &docs);
    shown.dispatch_action(TableToTextTabs);
    settle(&cx, |app| !tables(app).to_text);
    let id = cx.update(|app| docs.read(app).active_tab().expect("a tab").id);
    let path = dir.path().join("split.docx");
    with_window(&mut cx, &docs, |docs, window, cx| {
        docs.write_as(id, path.clone(), None, window, cx)
    });
    written(&cx, &path, None);
    let flat = text_of(&mut cx, &docs, &path);
    let body = part(&flat, "office:text");
    assert_eq!(body.matches("<table:table ").count(), 1, "one is text now");
    assert!(body.contains("<text:tab/>"), "its cells part by tabs");
}
