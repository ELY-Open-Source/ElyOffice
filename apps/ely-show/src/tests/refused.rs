//! Refused decks, and what a closed tab leaves behind (#236).

use std::path::{Path, PathBuf};

use ely_office::{
    files::odd::{Odd, package, parts},
    prelude::*,
};
use gpui::{Entity, TestAppContext};

use super::{quiet, settle, update};
use crate::deck::Deck;

fn sound(fixture: &str) -> Vec<(String, Vec<u8>)> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures")
        .join(fixture);
    parts(&std::fs::read(path).expect("reads"))
}

/// Asks for `path`; true once open, false once refused.
fn opens(cx: &mut TestAppContext, deck: &Entity<Deck>, path: &Path) -> bool {
    let tabs = cx.update(|app| deck.read(app).core.tabs.len());
    update(cx, deck, |deck, cx| {
        deck.open_with(path.to_path_buf(), String::new(), cx)
    });
    settle(cx, |app| deck.read(app).core.loading.is_empty());
    let open = cx.update(|app| deck.read(app).core.tabs.len()) > tabs;
    if open {
        quiet(cx, deck);
    }
    open
}

/// Files under `work`, by path from it.
fn left(work: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut folders = vec![work.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).expect("the folder lists") {
            let path = entry.expect("an entry").path();
            match path.is_dir() {
                true => folders.push(path),
                false => found.push(path),
            }
        }
    }
    found
}

#[test]
fn a_deck_the_kernel_refuses_leaves_nothing_behind() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(deck) = super::deck(&mut cx, dir.path()) else {
        return eprintln!("SKIP: no LOK build");
    };
    let path = dir.path().join("holes.pptx");
    let holes = Odd {
        between: 7,
        ..Odd::default()
    };
    let bytes = package(&sound("office/t.pptx"), holes);
    std::fs::write(&path, &bytes).expect("writes");
    assert!(!opens(&mut cx, &deck, &path), "it stays damaged");
    assert_eq!(left(&dir.path().join("work")), Vec::<PathBuf>::new());
    assert_eq!(std::fs::read(&path).expect("reads"), bytes, "untouched");
}

#[test]
fn a_saved_and_closed_deck_leaves_nothing_behind() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(deck) = super::deck(&mut cx, dir.path()) else {
        return eprintln!("SKIP: no LOK build");
    };
    let path = dir.path().join("deck.pptx");
    std::fs::write(&path, package(&sound("office/t.pptx"), Odd::default())).expect("writes");
    assert!(opens(&mut cx, &deck, &path));
    update(&mut cx, &deck, |deck, cx| {
        deck.run_active("slide.insert", &[], cx)
    });
    quiet(&cx, &deck);
    let words = serde_json::json!(["save", path.display().to_string()]);
    let (ask, answered) = ely_ui::Ask::for_tests(&words.to_string());
    update(&mut cx, &deck, |deck, cx| deck.answer_request(ask, cx));
    let said = std::cell::RefCell::new(None);
    settle(&cx, |_| {
        let mut said = said.borrow_mut();
        *said = said.take().or_else(|| answered.try_recv().ok());
        said.is_some()
    });
    assert!(
        matches!(&*said.borrow(), Some(Ok(_))),
        "{:?}",
        said.borrow()
    );
    let id = cx
        .update(|app| deck.read(app).core.active())
        .expect("a tab");
    update(&mut cx, &deck, |deck, cx| deck.close_tab(id, cx));
    settle(&cx, |_| left(&dir.path().join("work")).is_empty());
}
