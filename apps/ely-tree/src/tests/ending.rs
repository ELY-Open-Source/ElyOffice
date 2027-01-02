//! What a run's end shows, and leaves behind (R32.11, R32.12).

use gpui::TestAppContext;

use super::{
    committed,
    place_flows::GRACE,
    sh,
    stopping::{Stuck, stuck},
    window::{branch, settle_within, window},
};
use crate::{
    asks::Ask,
    running::{Act, Asked, Ended, Left},
    work::Write,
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

/// Another repository whose fetch waits too, now shown.
fn another(at: &mut Stuck<'_>, dir: &std::path::Path) -> std::net::TcpStream {
    let (first, root) = (at.id, committed(dir));
    let url = sh(&at.root, &["remote", "get-url", "origin"]);
    sh(&root, &["remote", "add", "origin", url.trim()]);
    at.update(|tree, cx| tree.open_path(root, cx));
    let tree = at.tree.clone();
    settle_within(at.cx, GRACE, |app| {
        let tree = tree.read(app);
        tree.active.is_some_and(|id| id != first) && branch(tree).is_some()
    });
    at.id = at.update(|tree, _| tree.active.expect("open"));
    at.run(|tree, cx| tree.fetch_one("origin", cx))
}

/// Ends both at once, one of them over a lock.
fn both_end(locked_first: bool) {
    let mut cx = TestAppContext::single();
    let mut at = stuck(&mut cx);
    let first = at.id;
    let _held = at.run(|tree, cx| tree.fetch_one("origin", cx));
    let dir = tempfile::tempdir().expect("a temp dir");
    let _held = another(&mut at, dir.path());
    let second = at.id;
    let mut stops = Vec::new();
    for (id, locks) in [(first, locked_first), (second, !locked_first)] {
        at.id = id;
        stops.push(at.stop());
        let error = match locks {
            true => format!(
                "fatal: Unable to create '{}': File exists.",
                at.locks().display()
            ),
            false => "git fetch: gone".into(),
        };
        at.end(Err(&error), false, Asked::Unsure);
    }
    for (id, locks) in [(first, locked_first), (second, !locked_first)] {
        at.cx.update(|window, _| window.refresh());
        at.cx.run_until_parked();
        at.update(|tree, cx| {
            assert_eq!(tree.active, Some(id), "on its tab");
            match (&tree.ask, locks) {
                (Some(Ask::Locked { repo, index, .. }), true) => {
                    assert_eq!(*repo, id);
                    assert!(index.is_some());
                }
                (Some(Ask::Failed { detail, .. }), false) => {
                    assert!(detail.contains("gone"), "{detail}")
                }
                _ => panic!("each end has its dialog, in turn"),
            }
            tree.ask = None;
            cx.notify();
        });
    }
    for stop in stops {
        stop.ask();
    }
}

#[test]
fn two_ends_at_once_each_keep_their_dialog() {
    both_end(true);
    both_end(false);
}

#[test]
fn a_close_drops_no_failure_unseen() {
    let mut cx = TestAppContext::single();
    let mut at = stuck(&mut cx);
    let id = at.id;
    let failed = |detail: &str| Ask::Failed {
        title: "".into(),
        detail: detail.to_string().into(),
    };
    at.update(|tree, cx| {
        tree.fails(id, failed("one"), cx);
        tree.fails(id, failed("two"), cx);
    });
    assert!(!at.close(), "another waits");
    at.cx.run_until_parked();
    assert_eq!(at.failed(), "two");
    assert!(at.close(), "all were shown");
}

/// Closes, or quits, and so waits for Git.
type Goes = fn(&mut Stuck<'_>);

const GOES: [Goes; 2] = [
    |at| assert!(!at.close(), "git is told first"),
    |at| at.cx.update(|_, app| ely_ui::commands::quit(app)),
];

fn open(at: &mut Stuck<'_>) -> bool {
    at.cx.run_until_parked();
    let app = at.cx.cx.clone();
    !app.update(|app| app.windows().is_empty())
}

#[test]
fn nothing_new_starts_once_the_window_is_leaving() {
    for goes in GOES {
        let mut cx = TestAppContext::single();
        let mut at = stuck(&mut cx);
        let id = at.id;
        let _held = at.run(|tree, cx| tree.fetch_one("origin", cx));
        at.act(Act::Swallow);
        let stop = at.stop();
        at.update(|tree, cx| tree.fetch_all(cx));
        goes(&mut at);
        let url = sh(&at.root, &["remote", "get-url", "origin"]);
        let into = at.root.with_file_name("late");
        at.update(|tree, cx| {
            assert!(tree.leaving.is_some(), "it waits for git");
            tree.start_clone(url.trim().into(), into.clone(), cx);
            tree.fetch_all(cx);
            // Git went well before the stop reached it.
            tree.ended(Some(id), plain(Ok(())), cx);
            assert!(tree.opened(id).expect("open").net.is_none());
            assert!(tree.released, "and the window goes");
            tree.start_clone(url.trim().into(), into, cx);
            tree.fetch_all(cx);
            assert!(tree.cloning.is_none(), "no clone starts");
            let opened = tree.opened(id).expect("open");
            assert!(opened.net.is_none() && opened.writes.is_empty());
        });
        stop.ask();
    }
}

/// An end no stop had a part in.
fn plain(done: Result<(), &str>) -> Ended {
    Ended {
        done: done.map_err(std::io::Error::other),
        stop: Asked::No,
        left: Left::default(),
    }
}

#[test]
fn a_failure_while_leaving_keeps_the_window() {
    for goes in GOES {
        let mut cx = TestAppContext::single();
        let mut at = stuck(&mut cx);
        let _held = at.run(|tree, cx| tree.fetch_one("origin", cx));
        at.act(Act::Miss);
        let stop = at.stop();
        goes(&mut at);
        at.end(Err("git fetch: gone"), false, Asked::No);
        assert!(open(&mut at), "the window stays to show it");
        assert!(at.update(|tree, _| tree.leaving.is_none()));
        assert_eq!(at.failed(), "git fetch: gone");
        assert!(at.close(), "asked again, it goes");
        stop.ask();
    }
}

#[test]
fn two_failures_while_leaving_are_each_shown() {
    for goes in GOES {
        let mut cx = TestAppContext::single();
        let mut at = stuck(&mut cx);
        let first = at.id;
        let _held = at.run(|tree, cx| tree.fetch_one("origin", cx));
        let dir = tempfile::tempdir().expect("a temp dir");
        let _held = another(&mut at, dir.path());
        let second = at.id;
        let mut stops = Vec::new();
        for id in [first, second] {
            at.id = id;
            at.act(Act::Miss);
            stops.push(at.stop());
        }
        goes(&mut at);
        for (id, said) in [(first, "one"), (second, "two")] {
            at.id = id;
            at.end(Err(said), false, Asked::No);
        }
        assert!(open(&mut at));
        assert_eq!(at.failed(), "one");
        assert!(!at.close(), "another waits");
        at.cx.run_until_parked();
        assert_eq!(at.failed(), "two");
        assert!(at.close(), "all were shown");
        for stop in stops {
            stop.ask();
        }
    }
}

#[test]
fn a_failure_stays_shown_though_another_run_stops_well() {
    let mut cx = TestAppContext::single();
    let mut at = stuck(&mut cx);
    let first = at.id;
    let _held = at.run(|tree, cx| tree.fetch_one("origin", cx));
    let dir = tempfile::tempdir().expect("a temp dir");
    let _held = another(&mut at, dir.path());
    let second = at.id;
    let mut stops = Vec::new();
    for id in [first, second] {
        at.id = id;
        at.act(Act::Swallow);
        stops.push(at.stop());
    }
    assert!(!at.close());
    at.id = first;
    at.end(Err("one"), false, Asked::No);
    at.id = second;
    at.end(Err("stopped"), false, Asked::Told);
    assert!(open(&mut at));
    assert_eq!(at.failed(), "one");
    for stop in stops {
        stop.ask();
    }
}

#[test]
fn a_failure_told_in_a_toast_keeps_the_window_too() {
    let mut cx = TestAppContext::single();
    let mut at = stuck(&mut cx);
    let _held = at.run(|tree, cx| tree.fetch_one("origin", cx));
    at.act(Act::Miss);
    let stop = at.stop();
    assert!(!at.close());
    at.end(Err("CONFLICT (content): a.txt"), true, Asked::No);
    assert!(open(&mut at) && at.says("tree.op.stopped", &[]));
    stop.ask();
    let url = sh(&at.root, &["remote", "get-url", "origin"]);
    let into = at.root.with_file_name("into");
    at.update(|tree, cx| tree.start_clone(url.trim().into(), into, cx));
    let stop = at.update(|tree, _| {
        let cloning = tree.cloning.as_ref();
        cloning.expect("a clone").run.stop.clone()
    });
    stop.act(Act::Miss);
    assert!(!at.close());
    at.update(|tree, cx| tree.ended(None, plain(Err("no clone")), cx));
    assert!(open(&mut at), "the clone's toast is seen");
    assert!(at.update(|tree, _| tree.leaving.is_none()));
    stop.ask();
}

#[test]
fn a_doubt_of_the_second_close_is_shown_first() {
    let mut cx = TestAppContext::single();
    let mut at = stuck(&mut cx);
    let id = at.id;
    let _held = at.run(|tree, cx| tree.fetch_one("origin", cx));
    at.act(Act::Swallow);
    at.update(|tree, cx| tree.activate(None, cx));
    assert!(!at.close());
    // Doubted as the second close comes.
    at.stop().doubt();
    at.update(|tree, _| {
        let net = tree.opened_mut(id).and_then(|one| one.net.as_mut());
        net.expect("a run").run.doubt();
    });
    assert!(!at.close(), "it is shown first");
    assert_eq!(at.update(|tree, _| tree.active), Some(id));
    assert!(at.close(), "it was shown");
    at.release();
}

/// As a running commit: a real one blocks this thread.
fn commits(at: &mut Stuck<'_>) {
    let id = at.id;
    at.update(|tree, _| tree.opened_mut(id).expect("open").writing = true);
}

/// As that commit ends well.
fn committed_well(
    tree: &mut crate::tree::Tree,
    id: u64,
    cx: &mut gpui::Context<crate::tree::Tree>,
) {
    tree.written(id, &Write::Git(vec!["commit".into()]), Ok(()), false, cx);
}

#[test]
fn a_commit_under_way_is_waited_for_and_starts_no_push() {
    for goes in GOES {
        let mut cx = TestAppContext::single();
        let mut at = stuck(&mut cx);
        let first = at.id;
        commits(&mut at);
        at.update(|tree, cx| {
            // A local write waits, a fetch, and one behind it.
            tree.write(first, Write::Git(vec!["version".into()]), cx);
            tree.fetch_one("origin", cx);
            tree.write(first, Write::Git(vec!["status".into()]), cx);
        });
        let dir = tempfile::tempdir().expect("a temp dir");
        let _held = another(&mut at, dir.path());
        at.act(Act::Swallow);
        let (second, stop) = (at.id, at.stop());
        goes(&mut at);
        at.update(|tree, cx| {
            let waits = &tree.opened(first).expect("open").writes;
            assert_eq!(waits.len(), 1, "the local one is kept");
            assert!(!waits[0].remote());
            tree.ended(Some(second), plain(Ok(())), cx);
            assert!(tree.leaving.is_some(), "the commit still runs");
            committed_well(tree, first, cx);
            let opened = tree.opened(first).expect("open");
            assert!(opened.net.is_none(), "no fetch starts");
            assert!(opened.writing && !tree.released, "the next one runs");
            committed_well(tree, first, cx);
            assert!(tree.released, "then the window goes");
        });
        stop.ask();
    }
}

#[test]
fn a_commit_alone_is_waited_for() {
    let mut cx = TestAppContext::single();
    let mut at = stuck(&mut cx);
    let id = at.id;
    commits(&mut at);
    assert!(!at.close(), "it runs");
    at.update(|tree, cx| {
        assert!(!tree.released);
        committed_well(tree, id, cx);
        assert!(tree.released);
    });
}

#[test]
fn a_window_that_stayed_starts_anew_but_not_what_it_dropped() {
    let mut cx = TestAppContext::single();
    let mut at = stuck(&mut cx);
    let id = at.id;
    let _held = at.run(|tree, cx| tree.fetch_one("origin", cx));
    at.act(Act::Miss);
    let stop = at.stop();
    at.update(|tree, cx| tree.fetch_all(cx));
    assert!(!at.close());
    at.end(Err("gone"), false, Asked::No);
    at.update(|tree, cx| {
        assert!(tree.opened(id).expect("open").net.is_none());
        tree.ask = None;
        tree.fetch_one("origin", cx);
        let opened = tree.opened(id).expect("open");
        assert!(opened.net.is_some() && opened.writes.is_empty());
    });
    at.release();
    stop.ask();
}
