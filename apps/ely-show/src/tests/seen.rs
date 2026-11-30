//! Table, link and comment dialogs keep to their slide.

use ely_office::prelude::*;
use gpui::{Entity, TestAppContext};

use super::link::rooted;
use super::objects::objects;
use super::slides::type_in;
use super::{quiet, settle, update};
use crate::deck::Deck;
use crate::dialog::{Dialog, Seen};

const ADDRESS: &str = "https://example.com/plan";

/// Whether the window said the deck changed meanwhile.
fn changed(app: &gpui::App, root: &Entity<ely_ui::Root>) -> bool {
    let text = Deck::text(app, "office.error.changed", &[]);
    root.read(app).toasts(app).iter().any(|(said, _)| said.starts_with(text.as_ref()))
}

/// Opens a new comment's dialog; its tab and read.
pub(super) fn open_comment(cx: &mut TestAppContext, deck: &Entity<Deck>) -> (u64, Seen) {
    update(cx, deck, |deck, cx| deck.ask_remark(None, cx));
    let opened = |app: &gpui::App| match &deck.read(app).dialog {
        Some(Dialog::Remark { tab, seen, .. }) => Some((*tab, seen.clone())),
        _ => None,
    };
    settle(cx, |app| opened(app).is_some());
    cx.update(|app| opened(app)).expect("a comment dialog")
}

/// Shapes on the shown slide.
fn shapes(cx: &mut TestAppContext, deck: &Entity<Deck>) -> usize {
    cx.update(|app| objects(app, deck).map_or(0, |objects| objects.objects.len()))
}

#[test]
fn a_table_asked_after_a_slide_was_added_inserts_nothing() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((deck, root)) = rooted(&mut cx, dir.path()) else {
        return eprintln!("SKIP: no LOK build");
    };
    update(&mut cx, &deck, |deck, cx| deck.ask_table(cx));
    settle(&cx, |app| matches!(deck.read(app).dialog, Some(Dialog::Table { .. })));
    // A slide added from outside while the dialog is open.
    update(&mut cx, &deck, |deck, cx| deck.run_active("slide.insert", &[], cx));
    quiet(&cx, &deck);
    update(&mut cx, &deck, |deck, cx| deck.table_asked(cx));
    settle(&cx, |app| changed(app, &root));
    quiet(&cx, &deck);
    let tables = cx.update(|app| objects(app, &deck).map_or(0, |o| o.objects.iter().filter(|object| object.kind == "table").count()));
    assert_eq!(tables, 0, "no table on the new slide");
}

#[test]
fn a_link_asked_after_a_slide_was_added_inserts_nothing() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((deck, root)) = rooted(&mut cx, dir.path()) else {
        return eprintln!("SKIP: no LOK build");
    };
    update(&mut cx, &deck, |deck, cx| deck.ask_link(cx));
    let url = |app: &gpui::App| match &deck.read(app).dialog {
        Some(Dialog::Link { url, .. }) => Some(url.clone()),
        _ => None,
    };
    settle(&cx, |app| url(app).is_some());
    let field = cx.update(|app| url(app)).expect("the link dialog");
    type_in(&mut cx, &field, ADDRESS);
    update(&mut cx, &deck, |deck, cx| deck.run_active("slide.insert", &[], cx));
    quiet(&cx, &deck);
    let before = shapes(&mut cx, &deck);
    update(&mut cx, &deck, |deck, cx| deck.link_asked(cx));
    settle(&cx, |app| changed(app, &root));
    quiet(&cx, &deck);
    assert_eq!(shapes(&mut cx, &deck), before, "no link box on the new slide");
}

#[test]
fn a_comment_asked_before_a_slide_switch_lands_nowhere() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((deck, root)) = rooted(&mut cx, dir.path()) else {
        return eprintln!("SKIP: no LOK build");
    };
    let current = |app: &gpui::App| deck.read(app).active_tab().map(|tab| tab.extra.slides.current);
    update(&mut cx, &deck, |deck, cx| deck.run_active("slide.insert", &[], cx));
    settle(&cx, |app| current(app) == Some(1));
    quiet(&cx, &deck);
    let (tab, seen) = open_comment(&mut cx, &deck);
    assert_eq!(seen.1, 1, "opened over slide 2");
    // A thumbnail switch keeps the version; the slide still counts.
    cx.update(|app| {
        let view = deck.read(app).active_tab().expect("a tab").view.clone();
        view.update(app, |view, _| view.show_part(0));
    });
    settle(&cx, |app| current(app) == Some(0));
    quiet(&cx, &deck);
    update(&mut cx, &deck, |deck, cx| deck.send_remark((tab, seen), None, "Here", cx));
    settle(&cx, |app| changed(app, &root));
    quiet(&cx, &deck);
    let remarks = cx.update(|app| deck.read(app).active_tab().map_or(0, |tab| tab.extra.remarks.len()));
    assert_eq!(remarks, 0, "no comment on slide 1");
}
