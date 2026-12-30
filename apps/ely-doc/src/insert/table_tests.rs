//! Table Tools, Edit Header and Edit Footer (GitHub #290).

use ely_office::prelude::*;
use gpui::TestAppContext;

use super::{EditFooter, EditHeader, SplitTable, TableToTextTabs, Tables, TextToTableCommas};
use crate::docs::Docs;
use crate::props::bar_tests::{frames, typed};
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

/// A document whose header takes no typing.
const PROTECTED: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
 xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0"
 xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0"
 office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text">
 <office:automatic-styles><style:page-layout style:name="pm1"/></office:automatic-styles>
 <office:master-styles><style:master-page style:name="Standard" style:page-layout-name="pm1"><style:header><text:section text:name="Kept" text:protected="true"><text:p>Kept</text:p></text:section></style:header></style:master-page></office:master-styles>
 <office:body><office:text><text:p>Body</text:p></office:text></office:body>
</office:document>"#;

#[test]
fn a_header_that_takes_no_typing_is_told_and_left() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((docs, mut shown)) = typed(&mut cx, dir.path(), "Blank") else {
        return eprintln!("SKIP: no LOK build");
    };
    let root = crate::tests::words::rooted(&mut cx, &docs);
    let blank = cx.update(|app| docs.read(app).core.active());
    let path = dir.path().join("kept.fodt");
    std::fs::write(&path, PROTECTED).expect("the file writes");
    with_window(&mut cx, &docs, |docs, _, cx| docs.open_file(path, cx));
    settle(&cx, |app| {
        let docs = docs.read(app);
        let tab = docs.active_tab().filter(|tab| Some(tab.id) != blank);
        tab.is_some_and(|tab| tab.view.read(app).cursor().is_some())
    });
    settled(&cx, &docs);
    frames(&mut shown);
    let at = |app: &gpui::App| {
        let docs = docs.read(app);
        docs.active_tab()
            .and_then(|tab| tab.view.read(app).cursor())
    };
    let before = cx.update(|app| at(app));
    shown.dispatch_action(EditHeader);
    let told = cx.update(|app| Docs::text(app, "doc.header.unreached", &[]));
    settle(&cx, |app| {
        let toasts = root.read(app).toasts(app);
        toasts.iter().any(|(text, _)| *text == told)
    });
    assert_eq!(cx.update(|app| at(app)), before, "the cursor stays");
}
