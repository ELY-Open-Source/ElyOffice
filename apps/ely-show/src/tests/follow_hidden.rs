//! Countdowns keep to their slide in hidden tabs and saves.

use std::path::{Path, PathBuf};
use std::time::Duration;

use ely_files::SaveState;
use ely_office::prelude::*;
use gpui::{Entity, TestAppContext};

use super::follow::{timed, timed_third};
use super::remote::{DECK, ask};
use super::slides::in_window;
use super::{quiet, settle, update};
use crate::deck::Deck;
use crate::slideshow::timer::{Alarm, Phase, Spot};

/// Saves the active tab as `name` in `dir`.
fn save_as(cx: &mut TestAppContext, deck: &Entity<Deck>, dir: &Path, name: &str) -> (u64, PathBuf) {
    let id = cx.update(|app| deck.read(app).core.active()).expect("a tab");
    let path = dir.join(name);
    let target = path.clone();
    in_window(cx, deck, |deck, window, cx| deck.write_as(id, target, None, window, cx));
    settle(cx, |app| deck.read(app).tab(id).is_some_and(|tab| tab.name == name && !tab.exporting));
    quiet(cx, deck);
    (id, path)
}

/// Closes every tab.
fn close_all(cx: &mut TestAppContext, deck: &Entity<Deck>) {
    let ids: Vec<u64> = cx.update(|app| deck.read(app).core.tabs.iter().map(|tab| tab.id).collect());
    update(cx, deck, |deck, cx| ids.into_iter().for_each(|id| deck.close_tab(id, cx)));
    settle(cx, |app| deck.read(app).core.tabs.is_empty());
}

/// A saved deck, countdown on slide 3, closed.
fn kept_file(cx: &mut TestAppContext, dir: &Path) -> Option<(Entity<Deck>, PathBuf)> {
    let (deck, _) = timed_third(cx, dir)?;
    let (_, path) = save_as(cx, &deck, dir, "kept.odp");
    close_all(cx, &deck);
    Some((deck, path))
}

/// Puts another deck in front.
fn cover(cx: &mut TestAppContext, deck: &Entity<Deck>, dir: &Path) {
    let other = dir.join("other.fodp");
    std::fs::write(&other, DECK).expect("writes the deck");
    update(cx, deck, |deck, cx| deck.open_file(other, cx));
    settle(cx, |app| deck.read(app).active_tab().is_some_and(|tab| tab.name == "other.fodp"));
    quiet(cx, deck);
}

/// Opens `kept` behind another deck; it waits unloaded.
fn behind(cx: &mut TestAppContext, deck: &Entity<Deck>, dir: &Path, kept: &Path) {
    // A waiting file's request comes back once it loads.
    let answers = deck.clone();
    cx.update(|app| ely_ui::on_ask(app, move |ask, cx| answers.update(cx, |deck, cx| deck.answer_request(ask, cx))));
    let other = dir.join("other.fodp");
    std::fs::write(&other, DECK).expect("writes the deck");
    update(cx, deck, |deck, cx| {
        deck.open_file(kept.to_path_buf(), cx);
        deck.open_file(other, cx);
    });
    settle(cx, |app| deck.read(app).active_tab().is_some_and(|tab| tab.name == "other.fodp"));
    quiet(cx, deck);
}

/// Which slides of `path`, opened again, hold a countdown.
fn reopened(cx: &mut TestAppContext, deck: &Entity<Deck>, path: &Path) -> Vec<bool> {
    close_all(cx, deck);
    update(cx, deck, |deck, cx| deck.open_with(path.to_path_buf(), String::new(), cx));
    settle(cx, |app| deck.read(app).active_tab().is_some_and(|tab| tab.extra.slide_ids.len() == 3));
    quiet(cx, deck);
    timed(cx, deck)
}

#[test]
fn a_hidden_tab_saved_from_the_command_line_keeps_its_countdown() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((deck, path)) = kept_file(&mut cx, dir.path()) else {
        return eprintln!("SKIP: no LOK build");
    };
    behind(&mut cx, &deck, dir.path(), &path);
    let before = std::fs::metadata(&path).and_then(|meta| meta.modified()).expect("a time");
    assert!(ask(&mut cx, &deck, &["save", &path.display().to_string()]).is_ok(), "saved");
    let after = std::fs::metadata(&path).and_then(|meta| meta.modified()).expect("a time");
    assert!(after > before, "the file was written again");
    assert_eq!(reopened(&mut cx, &deck, &path), [false, false, true]);
}

#[test]
fn a_hidden_tab_moved_then_saved_keeps_the_countdown_on_its_slide() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((deck, path)) = kept_file(&mut cx, dir.path()) else {
        return eprintln!("SKIP: no LOK build");
    };
    behind(&mut cx, &deck, dir.path(), &path);
    let file = path.display().to_string();
    assert_eq!(ask(&mut cx, &deck, &["slide.move", &file, "3", "1"]), Ok(String::new()));
    assert!(ask(&mut cx, &deck, &["save", &file]).is_ok(), "saved");
    assert_eq!(reopened(&mut cx, &deck, &path), [true, false, false]);
}

#[test]
fn a_move_saved_at_once_stays_saved_after_the_slides_are_read() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((deck, third)) = timed_third(&mut cx, dir.path()) else {
        return eprintln!("SKIP: no LOK build");
    };
    let id = cx.update(|app| deck.read(app).core.active()).expect("a tab");
    let path = dir.path().join("moved.odp");
    // Saved before the slide list is read again.
    in_window(&mut cx, &deck, |deck, window, cx| {
        deck.run_active("slide.first", &[], cx);
        deck.write_as(id, path, None, window, cx);
    });
    settle(&cx, |app| deck.read(app).tab(id).is_some_and(|tab| tab.name == "moved.odp" && !tab.exporting));
    settle(&cx, |app| deck.read(app).tab(id).is_some_and(|tab| tab.extra.slide_ids.first() == Some(&third)));
    quiet(&cx, &deck);
    let state = |cx: &TestAppContext| cx.update(|app| deck.read(app).tab(id).map(|tab| tab.session.state()));
    assert_eq!(state(&cx), Some(SaveState::Saved), "the move was saved");
    let second = cx.update(|app| deck.read(app).tab(id).expect("a tab").extra.slide_ids[1]);
    update(&mut cx, &deck, |deck, cx| {
        deck.set_timer(id, vec![second], Some(Duration::from_secs(30)), (Spot::Top, None, Alarm::QUIET), cx);
    });
    assert_ne!(state(&cx), Some(SaveState::Saved), "a new countdown is a change");
}

#[test]
fn deleting_a_hidden_tabs_timed_slide_stops_its_clock() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((deck, third)) = timed_third(&mut cx, dir.path()) else {
        return eprintln!("SKIP: no LOK build");
    };
    let (id, path) = save_as(&mut cx, &deck, dir.path(), "timed.odp");
    let (timer, clocks) = cx.update(|app| {
        let extra = &deck.read(app).tab(id).expect("a tab").extra;
        (extra.timers[&third], extra.clocks.clone().expect("clocks"))
    });
    let phase = |cx: &TestAppContext| cx.update(|app| clocks.read(app).face(&timer, app.background_executor().now()).phase);
    cx.update(|app| clocks.update(app, |clocks, cx| clocks.toggle(timer, cx)));
    assert_eq!(phase(&cx), Phase::Running, "started");
    cover(&mut cx, &deck, dir.path());
    let file = path.display().to_string();
    assert_eq!(ask(&mut cx, &deck, &["slide.delete", &file, "3"]), Ok(String::new()));
    // The tab stays hidden throughout.
    settle(&cx, |app| clocks.read(app).face(&timer, app.background_executor().now()).phase == Phase::Ready);
    assert_ne!(cx.update(|app| deck.read(app).core.active()), Some(id), "never shown");
    assert!(cx.update(|app| deck.read(app).tab(id).expect("a tab").extra.timers.is_empty()), "nothing kept");
}

#[test]
fn slide_ids_read_in_the_master_view_are_the_normal_slides() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((deck, _)) = timed_third(&mut cx, dir.path()) else {
        return eprintln!("SKIP: no LOK build");
    };
    let read = |cx: &TestAppContext| {
        cx.update(|app| {
            let (deck, tab) = (deck.read(app), deck.read(app).active_tab().expect("a tab"));
            let mut worker = deck.core.worker.lock().expect("the worker");
            tab.doc.slide_ids(&mut worker).expect("reads")
        })
    };
    let normal = read(&cx);
    assert_eq!(normal.len(), 3);
    update(&mut cx, &deck, |deck, cx| deck.toggle_masters(cx));
    settle(&cx, |app| deck.read(app).active_tab().is_some_and(|tab| tab.extra.masters));
    quiet(&cx, &deck);
    assert_eq!(read(&cx), normal, "masters shown, the slides listed");
}

#[test]
fn undoing_the_delete_of_a_saved_timed_slide_stays_unsaved() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((deck, _)) = timed_third(&mut cx, dir.path()) else {
        return eprintln!("SKIP: no LOK build");
    };
    let (id, _) = save_as(&mut cx, &deck, dir.path(), "kept.odp");
    update(&mut cx, &deck, |deck, cx| deck.run_active("slide.delete", &[], cx));
    settle(&cx, |app| deck.read(app).tab(id).is_some_and(|tab| tab.extra.slide_ids.len() == 2 && tab.extra.timers.is_empty()));
    quiet(&cx, &deck);
    update(&mut cx, &deck, |deck, cx| deck.run_active("edit.undo", &[], cx));
    settle(&cx, |app| deck.read(app).tab(id).is_some_and(|tab| tab.extra.slide_ids.len() == 3));
    quiet(&cx, &deck);
    let state = cx.update(|app| deck.read(app).tab(id).map(|tab| tab.session.state()));
    assert_ne!(state, Some(SaveState::Saved), "the file still holds the countdown");
}
