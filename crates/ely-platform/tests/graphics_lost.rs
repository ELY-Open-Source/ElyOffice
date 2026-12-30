//! What the user hears as graphics go.
#![cfg(target_os = "linux")]

use std::{
    collections::HashMap,
    os::unix::fs::PermissionsExt as _,
    path::{Path, PathBuf},
    process::Command,
    sync::{Arc, Mutex},
};

use ely_platform::{AppId, logging, startup};
use zbus::zvariant::OwnedValue;

#[path = "graphics_lost/gpu_recovery.rs"]
mod gpu_recovery;

const DIR: &str = "ELY_GRAPHICS_LOST_DIR";
const HEARD: &str = "Graphics stopped responding, so ElyDoc could not restore";

/// Reruns `test` on a private bus, only `dir` in PATH.
fn on_a_bus(test: &str, dir: &Path) -> Command {
    let mut run = Command::new("dbus-run-session");
    run.args(["--", "env"])
        .arg(format!("PATH={}", dir.display()))
        .arg(std::env::current_exe().unwrap())
        .args(["--exact", test, "--nocapture"])
        .env(DIR, dir)
        .env_remove("ELY_NO_DIALOG");
    run
}

/// The log, once `run` ends well.
fn ended(mut run: Command, dir: &Path) -> String {
    let out = run.output().unwrap();
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{said}");
    std::fs::read_to_string(dir.join("ely.log")).unwrap()
}

/// `program` in `dir`, writing down what it shows.
fn stand_in(program: &str, dir: &Path) {
    let script = "#!/bin/sh\nPATH=/usr/bin:/bin\nd=$(dirname \"$0\")\nprintf '%s\\n' \"$@\" > \"$d/new\"\nmv \"$d/new\" \"$d/said\"\n";
    std::fs::write(dir.join(program), script).unwrap();
    let runs = std::fs::Permissions::from_mode(0o755);
    std::fs::set_permissions(dir.join(program), runs).unwrap();
}

/// What the stand-in showed, once it did.
fn shown(dir: &Path) -> String {
    let began = std::time::Instant::now();
    while !dir.join("said").exists() && began.elapsed().as_secs() < 20 {
        std::thread::yield_now();
    }
    let text = std::fs::read_to_string(dir.join("said")).unwrap();
    assert!(text.contains("--error\n") && text.contains(HEARD), "{text}");
    text
}

/// Loses the graphics in this process, logging into `dir`.
fn lose(dir: &Path) {
    logging::init_in(AppId::Doc, dir).unwrap();
    startup::guard(AppId::Doc);
    std::thread::spawn(gpu_recovery::gives_up)
        .join()
        .unwrap_err();
}

type Heard = Arc<Mutex<Vec<(String, String, i32)>>>;

struct Desktop {
    heard: Heard,
    answers: bool,
}

#[zbus::interface(name = "org.freedesktop.Notifications")]
impl Desktop {
    #[allow(clippy::too_many_arguments)] // the desktop's own call
    async fn notify(
        &self,
        _name: &str,
        _replaces: u32,
        _icon: &str,
        summary: String,
        body: String,
        _actions: Vec<String>,
        _hints: HashMap<String, OwnedValue>,
        expires: i32,
    ) -> u32 {
        self.heard.lock().unwrap().push((summary, body, expires));
        if !self.answers {
            futures::future::pending::<()>().await;
        }
        1
    }
}

/// A desktop on this bus.
fn desktop(answers: bool) -> (Heard, zbus::Connection) {
    let heard = Heard::default();
    let desktop = Desktop {
        heard: heard.clone(),
        answers,
    };
    let bus = futures::executor::block_on(async {
        zbus::connection::Builder::session()?
            .name("org.freedesktop.Notifications")?
            .serve_at("/org/freedesktop/Notifications", desktop)?
            .build()
            .await
    });
    (heard, bus.unwrap())
}

#[test]
fn without_a_dialog_the_desktop_shows_why() {
    let test = "without_a_dialog_the_desktop_shows_why";
    if let Some(dir) = std::env::var_os(DIR).map(PathBuf::from) {
        let (heard, _bus) = desktop(true);
        lose(&dir);
        let heard = heard.lock().unwrap();
        let [(summary, body, 0)] = heard.as_slice() else {
            panic!("{heard:?}");
        };
        // Alone where a desktop shows no body.
        assert!(
            summary.ends_with("ElyDoc closed: graphics stopped responding"),
            "{summary}"
        );
        assert!(body.contains(HEARD) && !body.contains("ely.log"), "{body}");
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let log = ended(on_a_bus(test, dir.path()), dir.path());
    assert!(log.contains("the GPU was lost"), "{log}");
    assert!(!log.contains("cannot start"), "{log}");
}

#[test]
fn a_dialog_shows_why_and_the_log() {
    let test = "a_dialog_shows_why_and_the_log";
    if let Some(dir) = std::env::var_os(DIR).map(PathBuf::from) {
        return lose(&dir);
    }
    let parent = tempfile::tempdir().unwrap();
    let dir = parent.path().join("A&B <b>");
    std::fs::create_dir(&dir).unwrap();
    stand_in("zenity", &dir);
    ended(on_a_bus(test, &dir), &dir);
    let text = shown(&dir);
    let log = dir.join("ely.log").display().to_string();
    assert!(text.trim_end().ends_with(&log), "{text}");
}

#[test]
fn a_dialog_is_enough() {
    let test = "a_dialog_is_enough";
    if let Some(dir) = std::env::var_os(DIR).map(PathBuf::from) {
        let (heard, _bus) = desktop(true);
        lose(&dir);
        assert!(heard.lock().unwrap().is_empty());
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    stand_in("kdialog", dir.path());
    ended(on_a_bus(test, dir.path()), dir.path());
    shown(dir.path());
}

#[test]
fn a_desktop_that_never_answers_does_not_hold_the_log_back() {
    let test = "a_desktop_that_never_answers_does_not_hold_the_log_back";
    if let Some(dir) = std::env::var_os(DIR).map(PathBuf::from) {
        let (heard, _bus) = desktop(false);
        lose(&dir);
        assert_eq!(heard.lock().unwrap().len(), 1);
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let log = ended(on_a_bus(test, dir.path()), dir.path());
    assert!(log.contains("nothing showed why graphics ended"), "{log}");
    assert!(log.contains("the GPU was lost"), "{log}");
}

#[test]
fn a_full_stderr_keeps_neither_the_dialog_nor_the_log_back() {
    let test = "a_full_stderr_keeps_neither_the_dialog_nor_the_log_back";
    if let Some(dir) = std::env::var_os(DIR).map(PathBuf::from) {
        // The last hook blocks on stderr.
        std::thread::spawn(|| {
            // GPUI's own limit for the hook.
            std::thread::sleep(std::time::Duration::from_secs(5));
            std::process::abort();
        });
        fill_stderr();
        return lose(&dir);
    }
    let dir = tempfile::tempdir().unwrap();
    stand_in("zenity", dir.path());
    let mut run = on_a_bus(test, dir.path());
    let mut child = run.stderr(std::process::Stdio::piped()).spawn().unwrap();
    // Open and unread until the child ends.
    let _unread = child.stderr.take();
    shown(dir.path());
    assert!(!child.wait().unwrap().success(), "it ends blocked");
    let log = std::fs::read_to_string(dir.path().join("ely.log")).unwrap();
    assert!(log.contains("the GPU was lost"), "{log}");
}

fn fill_stderr() {
    // SAFETY: only this process's own stderr and its flags.
    unsafe {
        let flags = libc::fcntl(2, libc::F_GETFL);
        libc::fcntl(2, libc::F_SETFL, flags | libc::O_NONBLOCK);
        while libc::write(2, [b'x'; 4096].as_ptr().cast(), 4096) > 0 {}
        while libc::write(2, b"x".as_ptr().cast(), 1) > 0 {}
        libc::fcntl(2, libc::F_SETFL, flags);
    }
}
