//! Table, link and comment dialogs keep to their slide.

use ely_files::SaveState;
use ely_office::prelude::*;
use gpui::{Entity, TestAppContext};

use super::link::{kernel, on_title, root_for, rooted};
use super::remote::{DECK, ask};
use super::slides::type_in;
use super::{quiet, settle, undo_steps, update};
use crate::deck::Deck;
use crate::dialog::{Dialog, Seen};

const ADDRESS: &str = "https://example.com/plan";
const ESCAPE: i32 = 1281;

/// How often the window says the deck changed meanwhile.
fn changed(app: &gpui::App, root: &Entity<ely_ui::Root>) -> usize {
    let text = Deck::text(app, "office.error.changed", &[]);
    root.read(app)
        .toasts(app)
        .iter()
        .filter(|(said, _)| said.starts_with(text.as_ref()))
        .count()
}

/// The two-slide deck from disk, its window root and path.
fn opened(
    cx: &mut TestAppContext,
    dir: &std::path::Path,
) -> Option<(Entity<Deck>, Entity<ely_ui::Root>, String)> {
    let deck = super::deck(cx, dir)?;
    let path = dir.join("deck.fodp");
    std::fs::write(&path, DECK).expect("writes the deck");
    update(cx, &deck, |deck, cx| deck.open_file(path.clone(), cx));
    settle(cx, |app| {
        deck.read(app)
            .active_tab()
            .is_some_and(|tab| tab.extra.slides.list.len() == 2)
    });
    quiet(cx, &deck);
    let root = root_for(cx, &deck);
    Some((deck, root, path.display().to_string()))
}

/// Confirms with `send`; it must say so and write nothing.
fn refused(
    cx: &mut TestAppContext,
    (deck, root): (&Entity<Deck>, &Entity<ely_ui::Root>),
    send: impl FnOnce(&mut Deck, &mut gpui::Context<Deck>),
) {
    // Earlier notices gone: the one seen next is this refusal's.
    settle(cx, |app| changed(app, root) == 0);
    let steps = undo_steps(cx, deck);
    update(cx, deck, send);
    settle(cx, |app| changed(app, root) > 0);
    assert_eq!(undo_steps(cx, deck), steps, "nothing written");
}

/// Opens a comment's dialog; its tab and read.
pub(super) fn open_comment(
    cx: &mut TestAppContext,
    deck: &Entity<Deck>,
    edit: Option<String>,
) -> (u64, Seen) {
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
    settle(cx, |app| {
        deck.read(app)
            .active_tab()
            .is_some_and(|tab| tab.extra.slides.current == part)
    });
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
    settle(&cx, |app| {
        matches!(deck.read(app).dialog, Some(Dialog::Table { .. }))
    });
    assert_eq!(
        ask(&mut cx, &deck, &["slide.move", &file, "1", "2"]),
        Ok(String::new())
    );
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
    assert_eq!(
        ask(&mut cx, &deck, &["slide.delete", &file, "1"]),
        Ok(String::new())
    );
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
    assert_eq!(
        ask(&mut cx, &deck, &["slide.move", &file, "2", "1"]),
        Ok(String::new())
    );
    quiet(&cx, &deck);
    refused(&mut cx, (&deck, &root), |deck, cx| {
        deck.send_remark(seen, None, "Here", cx)
    });
    let remarks = cx.update(|app| {
        deck.read(app)
            .active_tab()
            .map_or(0, |tab| tab.extra.remarks.len())
    });
    assert_eq!(remarks, 1, "only the file's own comment");
}

#[test]
fn a_delete_from_a_lagging_column_refuses_a_comment_on_another_slide() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((deck, root, _)) = opened(&mut cx, dir.path()) else {
        return eprintln!("SKIP: no LOK build");
    };
    let remarks = |cx: &mut TestAppContext| {
        cx.update(|app| {
            deck.read(app)
                .active_tab()
                .map_or(Vec::new(), |tab| tab.extra.remarks.clone())
        })
    };
    // The comment sits on slide 2, shown and picked.
    let id = remarks(&mut cx)
        .first()
        .map(|remark| remark.id.clone())
        .expect("the file's comment");
    turn(&mut cx, &deck, 1);
    update(&mut cx, &deck, |deck, cx| {
        deck.pick_remark(&id.clone().into(), cx)
    });
    quiet(&cx, &deck);
    assert!(
        cx.update(|app| deck.read(app).shown_remark()).is_some(),
        "the column offers the delete"
    );
    // The kernel turns; the column has not caught up.
    refused(&mut cx, (&deck, &root), |deck, cx| {
        deck.active_tab()
            .expect("a tab")
            .view
            .update(cx, |view, _| view.show_part(0));
        assert!(deck.shown_remark().is_some(), "the column still offers it");
        deck.delete_remark(&id, cx);
    });
    quiet(&cx, &deck);
    assert_eq!(remarks(&mut cx).len(), 1, "the comment on slide 2 stays");
    // Under the masters, slide 2's number shows a master: refused.
    turn(&mut cx, &deck, 1);
    update(&mut cx, &deck, |deck, cx| deck.toggle_masters(cx));
    quiet(&cx, &deck);
    update(&mut cx, &deck, |deck, cx| {
        deck.design_command("master.insert", &[], cx)
    });
    settle(&cx, |app| {
        deck.read(app)
            .active_tab()
            .is_some_and(|tab| tab.extra.slides.list.len() == 2)
    });
    turn(&mut cx, &deck, 1);
    refused(&mut cx, (&deck, &root), |deck, cx| {
        deck.delete_remark(&id, cx)
    });
    update(&mut cx, &deck, |deck, cx| deck.toggle_masters(cx));
    quiet(&cx, &deck);
    turn(&mut cx, &deck, 1);
    // On its slide, it goes.
    update(&mut cx, &deck, |deck, cx| deck.delete_remark(&id, cx));
    settle(&cx, |app| {
        deck.read(app)
            .active_tab()
            .is_some_and(|tab| tab.extra.remarks.is_empty())
    });
}

#[test]
fn a_link_asked_in_text_refuses_once_the_slide_was_left_and_shown_again() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((deck, root)) = rooted(&mut cx, dir.path()) else {
        return eprintln!("SKIP: no LOK build");
    };
    update(&mut cx, &deck, |deck, cx| {
        deck.run_active("slide.insert", &[], cx)
    });
    settle(&cx, |app| {
        deck.read(app)
            .active_tab()
            .is_some_and(|tab| tab.extra.slides.list.len() == 2)
    });
    turn(&mut cx, &deck, 0);
    on_title(&mut cx, &deck, (7900, 0), "Plan ");
    let caret = |app: &gpui::App| {
        deck.read(app)
            .active_tab()
            .is_some_and(|tab| tab.view.read(app).caret())
    };
    settle(&cx, caret);
    quiet(&cx, &deck);
    open_link(&mut cx, &deck);
    // Same version, same slide; the text edit has ended.
    turn(&mut cx, &deck, 1);
    turn(&mut cx, &deck, 0);
    refused(&mut cx, (&deck, &root), |deck, cx| deck.link_asked(cx));
}

#[test]
fn a_refused_table_is_no_edit_of_a_saved_deck() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((deck, root, _)) = opened(&mut cx, dir.path()) else {
        return eprintln!("SKIP: no LOK build");
    };
    let id = cx
        .update(|app| deck.read(app).core.active())
        .expect("a tab");
    let state = |cx: &TestAppContext| {
        cx.update(|app| deck.read(app).tab(id).map(|tab| tab.session.state()))
    };
    assert_eq!(state(&cx), Some(SaveState::Saved), "opened from disk");
    update(&mut cx, &deck, |deck, cx| deck.ask_table(cx));
    settle(&cx, |app| {
        matches!(deck.read(app).dialog, Some(Dialog::Table { .. }))
    });
    // Escape moves the version but is no edit.
    kernel(&mut cx, &deck, |worker, doc| {
        worker.post_key(doc, 0, ESCAPE).expect("presses Escape")
    });
    let edits = |cx: &TestAppContext| {
        cx.update(|app| {
            deck.read(app)
                .tab(id)
                .map(|tab| (tab.view.read(app).edited(), tab.dirty(app)))
        })
    };
    let before = edits(&cx);
    assert_eq!(before.map(|(_, dirty)| dirty), Some(false), "clean before");
    refused(&mut cx, (&deck, &root), |deck, cx| deck.table_asked(cx));
    quiet(&cx, &deck);
    assert_eq!(edits(&cx), before, "a refusal is no edit");
    assert_eq!(state(&cx), Some(SaveState::Saved));
}

#[test]
fn a_failed_read_before_a_table_is_no_edit_of_a_saved_deck() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((deck, _root, _)) = opened(&mut cx, dir.path()) else {
        return eprintln!("SKIP: no LOK build");
    };
    let id = cx
        .update(|app| deck.read(app).core.active())
        .expect("a tab");
    update(&mut cx, &deck, |deck, cx| deck.ask_table(cx));
    settle(&cx, |app| {
        matches!(deck.read(app).dialog, Some(Dialog::Table { .. }))
    });
    let edits = |cx: &TestAppContext| {
        cx.update(|app| {
            deck.read(app)
                .tab(id)
                .map(|tab| (tab.view.read(app).edited(), tab.dirty(app)))
        })
    };
    let before = edits(&cx);
    assert_eq!(before.map(|(_, dirty)| dirty), Some(false), "clean before");
    // The worker drops the document: the check's read fails.
    kernel(&mut cx, &deck, |worker, doc| {
        worker.close_doc(doc.clone()).expect("closes")
    });
    update(&mut cx, &deck, |deck, cx| deck.table_asked(cx));
    settle(&cx, |app| {
        deck.read(app).dialog.is_none()
            && deck
                .read(app)
                .tab(id)
                .is_some_and(|tab| tab.view.read(app).settled())
    });
    assert_eq!(edits(&cx), before, "a failed read is no edit");
}

/// The file's comment, on slide 2; its id.
fn the_comment(cx: &mut TestAppContext, deck: &Entity<Deck>) -> String {
    let key = cx.update(|app| {
        deck.read(app)
            .active_tab()
            .and_then(|tab| tab.extra.remarks.first())
            .map(|remark| (remark.id.clone(), remark.part))
    });
    let (key, part) = key.expect("the file's comment");
    assert_eq!(part, 1, "on slide 2");
    key
}

#[test]
fn a_comment_edit_off_the_shown_slide_opens_nothing() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((deck, root, _)) = opened(&mut cx, dir.path()) else {
        return eprintln!("SKIP: no LOK build");
    };
    let key = the_comment(&mut cx, &deck);
    // Slide 1 shows; the edit names slide 2's comment.
    update(&mut cx, &deck, |deck, cx| deck.ask_remark(Some(key), cx));
    settle(&cx, |app| changed(app, &root) > 0);
    quiet(&cx, &deck);
    assert!(
        cx.update(|app| deck.read(app).dialog.is_none()),
        "no dialog"
    );
    let text = cx.update(|app| {
        deck.read(app)
            .active_tab()
            .map(|tab| tab.extra.remarks[0].text.clone())
    });
    assert_eq!(text.as_deref(), Some("cat in a comment"));
}

#[test]
fn no_comment_dialog_opens_in_the_master_view() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((deck, root, file)) = opened(&mut cx, dir.path()) else {
        return eprintln!("SKIP: no LOK build");
    };
    // The comment's slide goes first: master 1 shares its number.
    assert_eq!(
        ask(&mut cx, &deck, &["slide.move", &file, "2", "1"]),
        Ok(String::new())
    );
    quiet(&cx, &deck);
    let first = |app: &gpui::App| {
        deck.read(app)
            .active_tab()
            .and_then(|tab| tab.extra.remarks.first())
            .map(|remark| (remark.id.clone(), remark.part))
    };
    settle(&cx, |app| first(app).is_some_and(|(_, part)| part == 0));
    let key = cx.update(|app| first(app)).expect("the comment").0;
    update(&mut cx, &deck, |deck, cx| deck.toggle_masters(cx));
    settle(&cx, |app| {
        deck.read(app)
            .active_tab()
            .is_some_and(|tab| tab.extra.masters)
    });
    quiet(&cx, &deck);
    let told = |app: &gpui::App| {
        let text = Deck::text(app, "show.score.master", &[]);
        root.read(app)
            .toasts(app)
            .iter()
            .filter(|(said, _)| said.starts_with(text.as_ref()))
            .count()
    };
    // Editing the same-numbered slide's comment, then a new one.
    for edit in [Some(key), None] {
        // Toasts leave on the test clock: this ask's own.
        settle(&cx, |app| told(app) == 0);
        update(&mut cx, &deck, |deck, cx| deck.ask_remark(edit, cx));
        settle(&cx, |app| told(app) > 0);
        quiet(&cx, &deck);
        assert!(
            cx.update(|app| deck.read(app).dialog.is_none()),
            "no dialog"
        );
    }
}

#[test]
fn a_comment_edit_opens_with_the_kernels_text_and_writes_it() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((deck, _, _)) = opened(&mut cx, dir.path()) else {
        return eprintln!("SKIP: no LOK build");
    };
    let key = the_comment(&mut cx, &deck);
    turn(&mut cx, &deck, 1);
    let id = cx
        .update(|app| deck.read(app).core.active())
        .expect("a tab");
    // The column still shows an older text.
    update(&mut cx, &deck, |deck, _| {
        deck.tab_mut(id).expect("the tab").extra.remarks[0].text = "stale".into()
    });
    let seen = open_comment(&mut cx, &deck, Some(key.clone()));
    let text = cx.update(|app| match &deck.read(app).dialog {
        Some(Dialog::Remark { field, .. }) => field.read(app).text().to_string(),
        _ => unreachable!("a comment dialog"),
    });
    assert_eq!(text, "cat in a comment");
    update(&mut cx, &deck, |deck, cx| {
        deck.send_remark(seen, Some(key), "dog", cx)
    });
    let text = |app: &gpui::App| {
        deck.read(app)
            .active_tab()
            .and_then(|tab| tab.extra.remarks.first())
            .map(|remark| remark.text.clone())
    };
    settle(&cx, |app| text(app).as_deref() == Some("dog"));
}
