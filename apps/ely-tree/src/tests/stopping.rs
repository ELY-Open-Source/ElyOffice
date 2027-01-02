//! What a stop says, and what leaving waits for (R32.6).

use std::net::{TcpListener, TcpStream};

use ely_ui::i18n;
use gpui::{Entity, SharedString, TestAppContext, VisualTestContext};

use super::{
    committed, connected,
    place_flows::GRACE,
    sh,
    window::{branch, settle, settle_within, window},
};
use crate::{
    asks::Ask,
    leaving::Leave,
    running::{Act, Asked, Ended, Left, Stop},
    tree::Tree,
};

type Toasts = Box<dyn Fn(&mut VisualTestContext) -> Vec<SharedString>>;

/// A window on a repository whose remote never answers.
pub(super) struct Stuck<'a> {
    pub(super) tree: Entity<Tree>,
    pub(super) toasts: Toasts,
    pub(super) cx: &'a mut VisualTestContext,
    pub(super) root: std::path::PathBuf,
    pub(super) id: u64,
    silent: TcpListener,
    _dir: tempfile::TempDir,
}

pub(super) fn stuck(cx: &mut TestAppContext) -> Stuck<'_> {
    let dir = tempfile::tempdir().expect("a temp dir");
    let root = committed(dir.path());
    let silent = TcpListener::bind("127.0.0.1:0").expect("a port");
    let url = format!("git://{}/nothing", silent.local_addr().expect("an address"));
    sh(&root, &["remote", "add", "origin", &url]);
    let (tree, cx) = window(cx, dir.path());
    // The window's toasts live on its root.
    let shell = cx.update(|window, app| {
        let app_id = ely_platform::AppId::Tree;
        let shell = ely_ui::tool_root(app_id, tree.clone().into(), Vec::new(), window, app);
        tree.update(app, |tree, _| tree.root = shell.downgrade());
        crate::leaving::guard(&tree, window, app);
        shell
    });
    cx.update(|_, app| tree.update(app, |tree, cx| tree.open_path(root.clone(), cx)));
    settle(cx, |app| branch(tree.read(app)).is_some());
    let id = cx.update(|_, app| tree.read(app).active.expect("open"));
    Stuck {
        tree,
        toasts: Box::new(move |cx| {
            let all = cx.update(|_, app| shell.read(app).toasts(app));
            all.into_iter().map(|(text, _)| text).collect()
        }),
        cx,
        root,
        id,
        silent,
        _dir: dir,
    }
}

impl Stuck<'_> {
    /// Runs `start`; the connection keeps it waiting.
    pub(super) fn run(
        &mut self,
        start: impl FnOnce(&mut Tree, &mut gpui::Context<Tree>),
    ) -> TcpStream {
        self.update(start);
        let (tree, id) = (self.tree.clone(), self.id);
        settle(self.cx, |app| {
            tree.read(app)
                .opened(id)
                .is_some_and(|one| one.net.is_some())
        });
        connected(&self.silent)
    }

    pub(super) fn update<T>(
        &mut self,
        act: impl FnOnce(&mut Tree, &mut gpui::Context<Tree>) -> T,
    ) -> T {
        let tree = self.tree.clone();
        self.cx.update(|_, app| tree.update(app, act))
    }

    /// How the run's next stop goes.
    pub(super) fn act(&mut self, act: Act) {
        self.stop().act(act);
    }

    pub(super) fn stop(&mut self) -> Stop {
        let id = self.id;
        self.update(|tree, _| {
            let net = tree.opened(id).and_then(|one| one.net.as_ref());
            net.expect("a run").run.stop.clone()
        })
    }

    /// Ends a run that a test kept from its stop.
    pub(super) fn release(&mut self) {
        let id = self.id;
        // Its watch may have ended it by now.
        if self.update(|tree, _| tree.opened(id).is_some_and(|one| one.net.is_some())) {
            self.stop().ask();
            self.ends();
        }
    }

    pub(super) fn close(&mut self) -> bool {
        let here = self.cx.update(|window, _| window.window_handle());
        self.update(|tree, cx| tree.leave(Leave::Close(here), cx))
    }

    /// Whether it was told to stop, and is in doubt.
    pub(super) fn asked(&mut self) -> (bool, bool) {
        let id = self.id;
        self.update(|tree, _| {
            let net = tree.opened(id).and_then(|one| one.net.as_ref());
            let run = &net.expect("a run").run;
            (run.asked(), run.unsure())
        })
    }

    /// The button and the sentence beside it.
    pub(super) fn shown(&mut self) -> (SharedString, SharedString) {
        let id = self.id;
        self.update(|tree, cx| {
            let net = tree.opened(id).and_then(|one| one.net.as_ref());
            let (key, _, said) = net.expect("a run").shown(cx);
            (i18n::text(cx, key, &[]), said)
        })
    }

    /// Makes a stop leave an index lock in place.
    pub(super) fn locks(&mut self) -> std::path::PathBuf {
        let id = self.id;
        let lock = self.update(|tree, _| {
            let repo = &tree.opened(id).expect("open").repo;
            repo.git_dir.join("index.lock")
        });
        std::fs::write(&lock, "").expect("writes");
        lock
    }

    /// Git's failure, as its dialog shows it.
    pub(super) fn failed(&mut self) -> SharedString {
        self.update(|tree, _| match &tree.ask {
            Some(Ask::Failed { detail, .. }) => detail.clone(),
            _ => panic!("git's failure is shown"),
        })
    }

    pub(super) fn words(&mut self, key: &str, args: &[(&str, &str)]) -> SharedString {
        self.cx.update(|_, app| i18n::text(app, key, args))
    }

    pub(super) fn ends(&mut self) {
        let (tree, id) = (self.tree.clone(), self.id);
        settle_within(self.cx, GRACE, |app| {
            tree.read(app)
                .opened(id)
                .is_some_and(|one| one.net.is_none())
        });
    }

    pub(super) fn says(&mut self, key: &str, args: &[(&str, &str)]) -> bool {
        let words = self.cx.update(|_, app| i18n::text(app, key, args));
        (self.toasts)(self.cx).contains(&words)
    }

    /// As the run's own thread reports its end.
    pub(super) fn end(&mut self, done: Result<(), &str>, conflict: bool, stop: Asked) {
        let id = self.id;
        self.update(|tree, cx| {
            let lock = tree
                .opened(id)
                .expect("open")
                .repo
                .git_dir
                .join("index.lock");
            let ended = Ended {
                done: done.map_err(std::io::Error::other),
                stop,
                left: Left {
                    conflict,
                    lock: Some(lock).filter(|lock| lock.exists()),
                },
            };
            tree.ended(Some(id), ended, cx);
        });
    }
}

#[test]
fn a_stop_that_fails_is_shown_in_place_and_never_claimed_later() {
    let mut cx = TestAppContext::single();
    let mut at = stuck(&mut cx);
    let id = at.id;
    let _held = at.run(|tree, cx| tree.fetch_one("origin", cx));
    at.act(Act::Refuse);
    at.update(|tree, cx| tree.stop_remote(id, cx));
    assert_eq!(at.asked(), (true, true));
    let (button, said) = at.shown();
    assert_eq!(button, "Stop Again");
    assert_eq!(said, "Some Git processes may still be running");
    assert!((at.toasts)(at.cx).is_empty(), "the alert says it");
    assert!(at.update(|tree, _| tree.ask.is_none()), "no dialog either");
    // Again, and this time all of Git hears it.
    at.update(|tree, cx| tree.stop_remote(id, cx));
    at.ends();
    assert!(!at.says("tree.net.stopped", &[]), "no stop is claimed");
    assert!(
        at.update(|tree, _| matches!(tree.ask, Some(Ask::Failed { .. }))),
        "the fetch says why it failed"
    );
}

#[test]
fn closing_waits_in_the_window_until_git_ended() {
    let mut cx = TestAppContext::single();
    let mut at = stuck(&mut cx);
    let _held = at.run(|tree, cx| tree.fetch_one("origin", cx));
    assert!(!at.cx.simulate_close(), "git is told first");
    assert!(
        at.cx.update(|_, app| crate::leaving::waits(app)),
        "a quit waits"
    );
    // The window goes, so the app alone is asked.
    let app = at.cx.cx.clone();
    let start = std::time::Instant::now();
    while !app.update(|app| app.windows().is_empty()) {
        assert!(start.elapsed() < GRACE, "it never closed");
        std::thread::sleep(std::time::Duration::from_millis(20));
        app.run_until_parked();
    }
}

#[test]
fn a_doubt_that_comes_late_keeps_the_window() {
    let mut cx = TestAppContext::single();
    let mut at = stuck(&mut cx);
    let id = at.id;
    let _held = at.run(|tree, cx| tree.fetch_one("origin", cx));
    at.act(Act::Swallow);
    at.update(|tree, cx| tree.activate(None, cx));
    assert!(!at.close());
    assert_eq!(at.asked(), (true, false), "it said all were told");
    at.stop().doubt();
    let tree = at.tree.clone();
    settle(at.cx, |app| tree.read(app).leaving.is_none());
    assert_eq!(at.asked(), (true, true));
    assert_eq!(
        at.update(|tree, _| tree.active),
        Some(id),
        "and shows which"
    );
    assert!(at.close(), "it was shown");
    at.release();
}

#[test]
fn closing_again_waits_no_more() {
    let mut cx = TestAppContext::single();
    let mut at = stuck(&mut cx);
    let _held = at.run(|tree, cx| tree.fetch_one("origin", cx));
    at.act(Act::Swallow);
    assert!(!at.close());
    assert!(at.close(), "the quit still waits, for a time");
    at.release();
}

#[test]
fn two_doubts_are_shown_one_by_one() {
    let mut cx = TestAppContext::single();
    let mut at = stuck(&mut cx);
    let (first, root) = (at.id, at.root.clone());
    let _held = at.run(|tree, cx| tree.fetch_one("origin", cx));
    at.act(Act::Refuse);
    let other = tempfile::tempdir().expect("a temp dir");
    let second = committed(other.path());
    let url = sh(&root, &["remote", "get-url", "origin"]);
    sh(&second, &["remote", "add", "origin", url.trim()]);
    at.update(|tree, cx| tree.open_path(second.clone(), cx));
    let tree = at.tree.clone();
    settle(at.cx, |app| {
        tree.read(app).active.is_some_and(|id| id != first) && branch(tree.read(app)).is_some()
    });
    at.id = at.update(|tree, _| tree.active.expect("open"));
    let second = at.id;
    let _held = at.run(|tree, cx| tree.fetch_one("origin", cx));
    at.act(Act::Refuse);
    // Both fail in one closing; each is shown once.
    assert!(!at.close());
    assert_eq!(at.update(|tree, _| tree.active), Some(first));
    for id in [first, second] {
        at.id = id;
        at.act(Act::Refuse);
    }
    assert!(!at.close(), "the second is news");
    assert_eq!(at.update(|tree, _| tree.active), Some(second));
    for id in [first, second] {
        at.id = id;
        at.act(Act::Refuse);
    }
    assert!(at.close(), "both were shown");
    for id in [first, second] {
        at.id = id;
        at.release();
    }
}

#[test]
fn quit_goes_through_the_same_stop() {
    let mut cx = TestAppContext::single();
    let mut at = stuck(&mut cx);
    let _held = at.run(|tree, cx| tree.fetch_one("origin", cx));
    at.act(Act::Refuse);
    at.cx.update(|_, app| ely_ui::commands::quit(app));
    assert_eq!(at.asked(), (true, true), "it asked, and stayed");
    at.release();
}

#[test]
fn a_conflict_does_not_hide_a_doubt_or_a_lock() {
    let mut cx = TestAppContext::single();
    let mut at = stuck(&mut cx);
    let _held = at.run(|tree, cx| tree.fetch_one("origin", cx));
    let lock = at.locks();
    let stop = at.stop();
    at.end(Err("CONFLICT (content): a.txt"), true, Asked::Unsure);
    let (unsure, path) = (
        at.words("tree.stop.unsure", &[]),
        lock.display().to_string(),
    );
    let left = at.words("tree.lock.index", &[("path", &path)]);
    let detail = at.failed();
    for part in ["CONFLICT (content)", &*unsure, &*left] {
        assert!(detail.contains(part), "{part}: {detail}");
    }
    stop.ask();
}

#[test]
fn a_stopped_push_does_not_vouch_for_the_remote() {
    let mut cx = TestAppContext::single();
    let mut at = stuck(&mut cx);
    let id = at.id;
    let name = at.update(|tree, _| branch(tree).expect("a branch"));
    let _held = at.run(|tree, cx| tree.publish(id, &name, "origin", cx));
    at.update(|tree, cx| tree.stop_remote(id, cx));
    at.ends();
    assert!(at.says("tree.net.stopped_push", &[]));
    assert!(!at.says("tree.net.stopped", &[]));
}

#[test]
fn a_lock_in_place_after_a_stopped_push_is_named_beside_the_remote() {
    let mut cx = TestAppContext::single();
    let mut at = stuck(&mut cx);
    let id = at.id;
    let name = at.update(|tree, _| branch(tree).expect("a branch"));
    let _held = at.run(|tree, cx| tree.publish(id, &name, "origin", cx));
    let lock = at.locks();
    at.update(|tree, cx| tree.stop_remote(id, cx));
    at.ends();
    let path = lock.display().to_string();
    let (push, left) = (
        at.words("tree.net.stopped_push", &[]),
        at.words("tree.lock.index", &[("path", &path)]),
    );
    let toasts = (at.toasts)(at.cx);
    assert!(
        toasts
            .iter()
            .any(|said| said.contains(&*push) && said.contains(&*left)),
        "{toasts:?}"
    );
    assert!(lock.exists(), "Ely deletes no lock");
}

#[test]
fn a_lock_in_place_after_an_unsure_stop_stands_by_git_s_own_words() {
    let mut cx = TestAppContext::single();
    let mut at = stuck(&mut cx);
    let id = at.id;
    let _held = at.run(|tree, cx| tree.fetch_one("origin", cx));
    let lock = at.locks();
    at.act(Act::Refuse);
    at.update(|tree, cx| tree.stop_remote(id, cx));
    at.update(|tree, cx| tree.stop_remote(id, cx));
    at.ends();
    let path = lock.display().to_string();
    let left = at.words("tree.lock.index", &[("path", &path)]);
    let detail = at.failed();
    assert!(detail.starts_with("git fetch"), "{detail}");
    assert!(detail.contains(&*left), "{detail}");
    assert!(lock.exists(), "Ely deletes no lock");
}
