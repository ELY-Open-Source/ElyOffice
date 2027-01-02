//! What a stop says, when it stops all and when not (R32.6).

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
    running::{Asked, Stop},
    tree::Tree,
};

/// A process no stop of ours reaches.
#[cfg(unix)]
fn unstoppable() -> Stop {
    // Outside its own session, where a group stop finds none.
    let child = std::process::Command::new(&super::git().path)
        .args(["cat-file", "--batch"])
        .stdin(std::process::Stdio::piped())
        .spawn();
    Stop::over(child.expect("Git starts"))
}

/// A process no stop of ours reaches.
#[cfg(windows)]
fn unstoppable() -> Stop {
    // A 32-bit process takes no Ctrl+C of ours.
    let windows = std::env::var_os("SystemRoot").expect("Windows");
    let child =
        std::process::Command::new(std::path::Path::new(&windows).join("SysWOW64/ping.exe"))
            .args(["-n", "60", "127.0.0.1"])
            .stdout(std::process::Stdio::null())
            .spawn();
    Stop::over(child.expect("ping starts"))
}

type Toasts = Box<dyn Fn(&mut VisualTestContext) -> Vec<SharedString>>;

/// A window on a repository whose remote never answers.
struct Stuck<'a> {
    tree: Entity<Tree>,
    toasts: Toasts,
    cx: &'a mut VisualTestContext,
    root: std::path::PathBuf,
    id: u64,
    silent: TcpListener,
    _dir: tempfile::TempDir,
}

fn stuck(cx: &mut TestAppContext) -> Stuck<'_> {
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
    fn run(&mut self, start: impl FnOnce(&mut Tree, &mut gpui::Context<Tree>)) -> TcpStream {
        self.update(start);
        let (tree, id) = (self.tree.clone(), self.id);
        settle(self.cx, |app| {
            tree.read(app)
                .opened(id)
                .is_some_and(|one| one.net.is_some())
        });
        connected(&self.silent)
    }

    fn update<T>(&mut self, act: impl FnOnce(&mut Tree, &mut gpui::Context<Tree>) -> T) -> T {
        let tree = self.tree.clone();
        self.cx.update(|_, app| tree.update(app, act))
    }

    /// The run's stop becomes `stop`; the one it had.
    fn swap(&mut self, stop: Stop) -> Stop {
        let id = self.id;
        self.update(|tree, _| {
            let net = tree.opened_mut(id).and_then(|one| one.net.as_mut());
            std::mem::replace(&mut net.expect("a run").stop, stop)
        })
    }

    fn asked(&mut self) -> Asked {
        let id = self.id;
        self.update(|tree, _| {
            tree.opened(id)
                .and_then(|one| one.net.as_ref())
                .expect("a run")
                .asked
        })
    }

    fn ends(&mut self) {
        let (tree, id) = (self.tree.clone(), self.id);
        settle_within(self.cx, GRACE, |app| {
            tree.read(app)
                .opened(id)
                .is_some_and(|one| one.net.is_none())
        });
    }

    fn says(&mut self, key: &str, args: &[(&str, &str)]) -> bool {
        let words = self.cx.update(|_, app| i18n::text(app, key, args));
        (self.toasts)(self.cx).contains(&words)
    }
}

#[test]
fn a_stop_that_fails_is_shown_in_place_and_never_claimed_later() {
    let mut cx = TestAppContext::single();
    let mut at = stuck(&mut cx);
    let id = at.id;
    let _held = at.run(|tree, cx| tree.fetch_one("origin", cx));
    let real = at.swap(unstoppable());
    at.update(|tree, cx| tree.stop_remote(id, cx));
    assert_eq!(at.asked(), Asked::Unsure);
    assert!((at.toasts)(at.cx).is_empty(), "the alert says it");
    assert!(at.update(|tree, _| tree.ask.is_none()), "no dialog either");
    // Again, and this time all of Git hears it.
    at.swap(real);
    at.update(|tree, cx| tree.stop_remote(id, cx));
    at.ends();
    assert!(!at.says("tree.net.stopped", &[]), "no stop is claimed");
    assert!(
        at.update(|tree, _| matches!(tree.ask, Some(Ask::Failed { .. }))),
        "the fetch says why it failed"
    );
}

#[test]
fn a_window_stays_once_to_show_that_git_may_run_on() {
    let mut cx = TestAppContext::single();
    let mut at = stuck(&mut cx);
    let id = at.id;
    let _held = at.run(|tree, cx| tree.fetch_one("origin", cx));
    let real = at.swap(unstoppable());
    at.update(|tree, cx| tree.activate(None, cx));
    assert!(!at.update(|tree, cx| tree.leave(cx)), "it stays");
    assert_eq!(
        at.update(|tree, _| tree.active),
        Some(id),
        "and shows which"
    );
    assert!(at.update(|tree, cx| tree.leave(cx)), "it was shown");
    at.swap(real);
    at.update(|tree, cx| tree.stop_remote(id, cx));
    at.ends();
}

#[test]
fn a_quit_waits_for_the_git_it_stopped() {
    let mut cx = TestAppContext::single();
    let mut at = stuck(&mut cx);
    let _held = at.run(|tree, cx| tree.fetch_one("origin", cx));
    assert!(at.update(|tree, cx| tree.leave(cx)), "all were told");
    assert!(at.cx.update(|_, app| crate::leaving::waits(app)));
    at.ends();
    settle(at.cx, |app| !crate::leaving::waits(app));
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
fn a_lock_a_stopped_git_left_is_named_and_kept() {
    let mut cx = TestAppContext::single();
    let mut at = stuck(&mut cx);
    let id = at.id;
    let _held = at.run(|tree, cx| tree.fetch_one("origin", cx));
    let lock = at.update(|tree, _| {
        let repo = &tree.opened(id).expect("open").repo;
        repo.git_dir.join("index.lock")
    });
    std::fs::write(&lock, "").expect("writes");
    at.update(|tree, cx| tree.stop_remote(id, cx));
    at.ends();
    let path = lock.display().to_string();
    assert!(at.says("tree.net.stopped_lock", &[("path", &path)]));
    assert!(lock.exists(), "Ely deletes no lock");
    assert!(at.root.join(".git").exists());
}
