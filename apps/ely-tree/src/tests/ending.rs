//! What a run's end shows, and leaves behind (R32.11, R32.12).

use gpui::TestAppContext;

use super::{
    committed,
    place_flows::GRACE,
    sh,
    stopping::{Stuck, stuck},
    window::{settle_within, window},
};
use crate::{
    asks::Ask,
    running::{Act, Asked, Ended, Left},
};

/// Sends the repository's `origin` to a folder beside it.
fn origin(at: &mut Stuck<'_>, folder: &str) {
    sh(&at.root, &["remote", "set-url", "origin", folder]);
}

/// Fetches; the run is let go once it ended.
fn fetched(at: &mut Stuck<'_>) {
    at.update(|tree, cx| tree.fetch_one("origin", cx));
    let kept = at.stop().kept();
    at.ends();
    settle_within(at.cx, GRACE, |_| !kept());
}

#[test]
fn a_fetch_that_ended_is_let_go() {
    let mut cx = TestAppContext::single();
    let mut at = stuck(&mut cx);
    sh(&at.root, &["clone", "-q", "--bare", ".", "../bare.git"]);
    origin(&mut at, "../bare.git");
    fetched(&mut at);
    assert!(at.update(|tree, _| tree.ask.is_none()), "it went well");
}

#[test]
fn a_fetch_that_failed_is_let_go() {
    let mut cx = TestAppContext::single();
    let mut at = stuck(&mut cx);
    origin(&mut at, "../nothing.git");
    fetched(&mut at);
    assert!(at.failed().contains("nothing.git"));
}

#[test]
fn a_stopped_fetch_is_let_go() {
    let mut cx = TestAppContext::single();
    let mut at = stuck(&mut cx);
    let id = at.id;
    let _held = at.run(|tree, cx| tree.fetch_one("origin", cx));
    let kept = at.stop().kept();
    at.update(|tree, cx| tree.stop_remote(id, cx));
    at.ends();
    settle_within(at.cx, GRACE, |_| !kept());
}

#[test]
fn a_clone_that_ended_is_let_go() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let source = committed(dir.path());
    let into = dir.path().join("into");
    let mut cx = TestAppContext::single();
    let (tree, cx) = window(&mut cx, dir.path());
    let url = source.to_str().expect("utf-8").to_string();
    cx.update(|_, app| tree.update(app, |tree, cx| tree.start_clone(url, into.clone(), cx)));
    let kept = cx.update(|_, app| {
        let cloning = tree.read(app).cloning.as_ref();
        cloning.expect("a clone").run.stop.kept()
    });
    settle_within(cx, GRACE, |app| tree.read(app).cloning.is_none());
    settle_within(cx, GRACE, |_| !kept());
    assert!(into.join("a.txt").is_file());
}

#[test]
fn a_doubt_that_comes_with_the_end_keeps_the_window() {
    let mut cx = TestAppContext::single();
    let mut at = stuck(&mut cx);
    let id = at.id;
    let _held = at.run(|tree, cx| tree.fetch_one("origin", cx));
    at.act(Act::Swallow);
    at.update(|tree, cx| tree.activate(None, cx));
    assert!(!at.close(), "git is told first");
    let stop = at.stop();
    at.end(Err("git fetch: gone"), false, Asked::Unsure);
    let app = at.cx.cx.clone();
    assert!(
        !app.update(|app| app.windows().is_empty()),
        "the window stays to say so"
    );
    assert!(at.update(|tree, _| tree.leaving.is_none()));
    assert_eq!(at.update(|tree, _| tree.active), Some(id), "on its tab");
    let (said, unsure) = (at.failed(), at.words("tree.stop.unsure", &[]));
    assert!(
        said.contains("git fetch: gone") && said.contains(&*unsure),
        "{said}"
    );
    stop.ask();
}

#[test]
fn a_success_does_not_hide_a_doubt() {
    let mut cx = TestAppContext::single();
    let mut at = stuck(&mut cx);
    let _held = at.run(|tree, cx| tree.fetch_one("origin", cx));
    let stop = at.stop();
    at.end(Ok(()), false, Asked::Unsure);
    assert!(at.says("tree.stop.unsure", &[]));
    assert!(at.update(|tree, _| tree.ask.is_none()), "no failure either");
    stop.ask();
}

#[test]
fn a_stop_that_found_no_git_leaves_git_its_own_words() {
    let mut cx = TestAppContext::single();
    let mut at = stuck(&mut cx);
    let id = at.id;
    let held = at.run(|tree, cx| tree.fetch_one("origin", cx));
    at.act(Act::Miss);
    at.update(|tree, cx| tree.stop_remote(id, cx));
    // The server hangs up: Git fails by itself.
    drop(held);
    at.ends();
    assert!(!at.says("tree.net.stopped", &[]), "nothing stopped it");
    assert!(at.failed().starts_with("git fetch"));
}

#[test]
fn a_lock_git_could_not_make_keeps_its_remedy() {
    let mut cx = TestAppContext::single();
    let mut at = stuck(&mut cx);
    let _held = at.run(|tree, cx| tree.fetch_one("origin", cx));
    let (stop, path) = (at.stop(), at.locks().display().to_string());
    at.end(
        Err(&format!(
            "fatal: Unable to create '{path}': No space left on device"
        )),
        false,
        Asked::Unsure,
    );
    let (said, left) = (at.failed(), at.words("tree.lock.index", &[("path", &path)]));
    assert_eq!(said.matches(&*left).count(), 1, "{said}");
    stop.ask();
}

#[test]
fn a_lock_git_met_is_explained_once_in_its_dialog() {
    let mut cx = TestAppContext::single();
    let mut at = stuck(&mut cx);
    let _held = at.run(|tree, cx| tree.fetch_one("origin", cx));
    let (stop, lock) = (at.stop(), at.locks());
    let path = lock.display().to_string();
    at.end(
        Err(&format!("fatal: Unable to create '{path}': File exists.")),
        false,
        Asked::Unsure,
    );
    let left = at.words("tree.lock.index", &[("path", &path)]);
    at.update(|tree, _| match &tree.ask {
        Some(Ask::Locked { detail, index, .. }) => {
            assert!(!detail.contains(&*left), "the dialog adds it: {detail}");
            assert_eq!(index.as_ref(), Some(&lock));
        }
        _ => panic!("the lock has its dialog"),
    });
    stop.ask();
}

#[test]
fn another_lock_s_dialog_still_tells_of_the_index_s() {
    let mut cx = TestAppContext::single();
    let mut at = stuck(&mut cx);
    let _held = at.run(|tree, cx| tree.fetch_one("origin", cx));
    let (stop, path) = (at.stop(), at.locks().display().to_string());
    at.end(
        Err("error: could not lock config file .git/config: File exists"),
        false,
        Asked::Unsure,
    );
    let left = at.words("tree.lock.index", &[("path", &path)]);
    at.update(|tree, _| match &tree.ask {
        Some(Ask::Locked { detail, index, .. }) => {
            assert_eq!(detail.matches(&*left).count(), 1, "{detail}");
            assert!(index.is_none(), "the dialog adds no second one");
        }
        _ => panic!("the lock has its dialog"),
    });
    stop.ask();
}

/// What a failure says with an index lock in place.
fn said_beside_a_lock(stops: bool) -> (String, String) {
    let mut cx = TestAppContext::single();
    let mut at = stuck(&mut cx);
    let id = at.id;
    let held = at.run(|tree, cx| tree.fetch_one("origin", cx));
    let path = at.locks().display().to_string();
    if stops {
        at.act(Act::Miss);
        at.update(|tree, cx| tree.stop_remote(id, cx));
    }
    drop(held);
    at.ends();
    let left = at.words("tree.lock.index", &[("path", &path)]);
    (at.failed().to_string(), left.to_string())
}

#[test]
fn a_lock_is_told_of_only_once_a_stop_was_asked() {
    let (said, left) = said_beside_a_lock(true);
    assert!(said.contains(&left), "{said}");
    let (said, left) = said_beside_a_lock(false);
    assert!(!said.contains(&left), "no stop, no note: {said}");
}

#[test]
fn a_clone_that_went_well_does_not_hide_a_doubt() {
    let mut cx = TestAppContext::single();
    let mut at = stuck(&mut cx);
    let url = at.root.to_str().expect("utf-8").to_string();
    let into = at.root.with_file_name("into");
    at.update(|tree, cx| tree.start_clone(url, into.clone(), cx));
    let ended = Ended {
        done: Ok(()),
        stop: Asked::Unsure,
        left: Left::default(),
    };
    at.update(|tree, cx| tree.ended(None, ended, cx));
    assert!(at.says("tree.stop.unsure", &[]));
    settle_within(at.cx, GRACE, |_| into.join("a.txt").is_file());
}

#[test]
fn a_second_clone_waits_for_the_first() {
    let mut cx = TestAppContext::single();
    let mut at = stuck(&mut cx);
    let url = sh(&at.root, &["remote", "get-url", "origin"]);
    let (first, second) = (
        at.root.with_file_name("first"),
        at.root.with_file_name("second"),
    );
    for into in [&first, &second] {
        let (url, into) = (url.trim().to_string(), into.clone());
        at.update(|tree, cx| tree.start_clone(url, into, cx));
    }
    assert!(at.says("tree.clone.busy", &[]));
    let under_way = at.update(|tree, _| tree.cloning.as_ref().map(|one| one.into.clone()));
    assert_eq!(under_way, Some(first));
    at.update(|tree, cx| tree.stop_clone(cx));
    settle_within(at.cx, GRACE, |app| at.tree.read(app).cloning.is_none());
    assert!(!second.exists());
}
