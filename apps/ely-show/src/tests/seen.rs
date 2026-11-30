//! Table, link and comment dialogs keep to their slide.

use ely_files::SaveState;
use ely_office::prelude::*;
use gpui::{Entity, TestAppContext};

use super::link::{kernel, root_for};
use super::remote::{DECK, ask};
use super::slides::type_in;
use super::{quiet, settle, undo_steps, update};
use crate::deck::Deck;
use crate::dialog::{Dialog, Seen};

const ADDRESS: &str = "https://example.com/plan";

/// Whether the window said the deck changed meanwhile.
fn changed(app: &gpui::App, root: &Entity<ely_ui::Root>) -> bool {
    let text = Deck::text(app, "office.error.changed", &[]);
    root.read(app).toasts(app).iter().any(|(said, _)| said.starts_with(text.as_ref()))
}

/// The two-slide deck from disk, its window root and path.
fn opened(cx: &mut TestAppContext, dir: &std::path::Path) -> Option<(Entity<Deck>, Entity<ely_ui::Root>, String)> {
    let deck = super::deck(cx, dir)?;
    let path = dir.join("deck.fodp");
    std::fs::write(&path, DECK).expect("writes the deck");
    update(cx, &deck, |deck, cx| deck.open_file(path.clone(), cx));
    settle(cx, |app| deck.read(app).active_tab().is_some_and(|tab| tab.extra.slides.list.len() == 2));
    quiet(cx, &deck);
    let root = root_for(cx, &deck);
    Some((deck, root, path.display().to_string()))
}

/// Confirms with `send`; it must say so and write nothing.
fn refused(cx: &mut TestAppContext, (deck, root): (&Entity<Deck>, &Entity<ely_ui::Root>), send: impl FnOnce(&mut Deck, &mut gpui::Context<Deck>)) {
    let steps = undo_steps(cx, deck);
    update(cx, deck, send);
    settle(cx, |app| changed(app, root));
    assert_eq!(undo_steps(cx, deck), steps, "nothing written");
}

/// Opens a comment's dialog; its tab and read.
pub(super) fn open_comment(cx: &mut TestAppContext, deck: &Entity<Deck>, edit: Option<String>) -> (u64, Seen) {
    update(cx, deck, |deck, cx| deck.ask_remark(edit, cx));
    let opened = |app: &gpui::App| match &deck.read(app).dialog {
        Some(Dialog::Remark { tab, seen, .. }) => Some((*tab, seen.clone())),
        _ => None,
    };
    settle(cx, |app| opened(app).is_some());
    cx.update(|app| opened(app)).expect("a comment dialog")
}

/// Opens the link dialog with `ADDRESS` typed.
fn open_link(cx: &mut TestAppContext, deck: &Entity<Deck>) {
    update(cx, deck, |deck, cx| deck.ask_link(cx));
    let url = |app: &gpui::App| match &deck.read(app).dialog {
        Some(Dialog::Link { url, .. }) => Some(url.clone()),
        _ => None,
    };
    settle(cx, |app| url(app).is_some());
    let field = cx.update(|app| url(app)).expect("the link dialog");
    type_in(cx, &field, ADDRESS);
}

/// Turns to slide `part` as a thumbnail click does.
fn turn(cx: &mut TestAppContext, deck: &Entity<Deck>, part: usize) {
    cx.update(|app| {
        let view = deck.read(app).active_tab().expect("a tab").view.clone();
        view.update(app, |view, _| view.show_part(part));
    });
    settle(cx, |app| deck.read(app).active_tab().is_some_and(|tab| tab.extra.slides.current == part));
    quiet(cx, deck);
}

#[test]
fn a_table_asked_across_a_slide_moved_from_outside_inserts_nothing() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((deck, root, file)) = opened(&mut cx, dir.path()) else {
        return eprintln!("SKIP: no LOK build");
    };
    update(&mut cx, &deck, |deck, cx| deck.ask_table(cx));
    settle(&cx, |app| matches!(deck.read(app).dialog, Some(Dialog::Table { .. })));
    assert_eq!(ask(&mut cx, &deck, &["slide.move", &file, "1", "2"]), Ok(String::new()));
    quiet(&cx, &deck);
    refused(&mut cx, (&deck, &root), |deck, cx| deck.table_asked(cx));
}

#[test]
fn a_link_asked_across_a_slide_deleted_from_outside_inserts_nothing() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((deck, root, file)) = opened(&mut cx, dir.path()) else {
        return eprintln!("SKIP: no LOK build");
    };
    turn(&mut cx, &deck, 1);
    open_link(&mut cx, &deck);
    assert_eq!(ask(&mut cx, &deck, &["slide.delete", &file, "1"]), Ok(String::new()));
    quiet(&cx, &deck);
    refused(&mut cx, (&deck, &root), |deck, cx| deck.link_asked(cx));
}

#[test]
fn a_comment_asked_across_a_slide_moved_from_outside_lands_nowhere() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((deck, root, file)) = opened(&mut cx, dir.path()) else {
        return eprintln!("SKIP: no LOK build");
    };
    let seen = open_comment(&mut cx, &deck, None);
    assert_eq!(ask(&mut cx, &deck, &["slide.move", &file, "2", "1"]), Ok(String::new()));
    quiet(&cx, &deck);
    refused(&mut cx, (&deck, &root), |deck, cx| deck.send_remark(seen, None, "Here", cx));
    let remarks = cx.update(|app| deck.read(app).active_tab().map_or(0, |tab| tab.extra.remarks.len()));
    assert_eq!(remarks, 1, "only the file's own comment");
}

#[test]
fn a_link_asked_in_text_refuses_once_the_slide_was_left_and_shown_again() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((deck, root, _)) = opened(&mut cx, dir.path()) else {
        return eprintln!("SKIP: no LOK build");
    };
    // A click puts the caret in slide 1's text.
    kernel(&mut cx, &deck, |worker, doc| {
        for kind in [0, 1] {
            let click = ely_lok::Mouse { kind, x: 4000, y: 1800, count: 1, buttons: 1, modifiers: 0 };
            worker.post_mouse(doc, click).expect("clicks");
        }
    });
    let caret = |app: &gpui::App| deck.read(app).active_tab().is_some_and(|tab| tab.view.read(app).caret());
    settle(&cx, caret);
    quiet(&cx, &deck);
    open_link(&mut cx, &deck);
    // Same version, same slide; the text edit has ended.
    turn(&mut cx, &deck, 1);
    turn(&mut cx, &deck, 0);
    refused(&mut cx, (&deck, &root), |deck, cx| deck.link_asked(cx));
}

#[test]
fn a_refused_table_leaves_a_saved_deck_saved() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((deck, root, _)) = opened(&mut cx, dir.path()) else {
        return eprintln!("SKIP: no LOK build");
    };
    let id = cx.update(|app| deck.read(app).core.active()).expect("a tab");
    let state = |cx: &TestAppContext| cx.update(|app| deck.read(app).tab(id).map(|tab| tab.session.state()));
    assert_eq!(state(&cx), Some(SaveState::Saved), "opened from disk");
    update(&mut cx, &deck, |deck, cx| deck.ask_table(cx));
    settle(&cx, |app| matches!(deck.read(app).dialog, Some(Dialog::Table { .. })));
    turn(&mut cx, &deck, 1);
    refused(&mut cx, (&deck, &root), |deck, cx| deck.table_asked(cx));
    quiet(&cx, &deck);
    assert_eq!(state(&cx), Some(SaveState::Saved), "a refusal is no edit");
}

#[test]
fn a_comment_edit_opens_with_the_kernels_text() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((deck, _, _)) = opened(&mut cx, dir.path()) else {
        return eprintln!("SKIP: no LOK build");
    };
    let id = cx.update(|app| deck.read(app).core.active()).expect("a tab");
    let key = cx.update(|app| deck.read(app).tab(id).and_then(|tab| tab.extra.remarks.first()).map(|remark| remark.id.clone()));
    let key = key.expect("the file's comment");
    // The column still shows an older text.
    update(&mut cx, &deck, |deck, _| deck.tab_mut(id).expect("the tab").extra.remarks[0].text = "stale".into());
    open_comment(&mut cx, &deck, Some(key));
    let text = cx.update(|app| match &deck.read(app).dialog {
        Some(Dialog::Remark { field, .. }) => field.read(app).text().to_string(),
        _ => unreachable!("a comment dialog"),
    });
    assert_eq!(text, "cat in a comment");
}
