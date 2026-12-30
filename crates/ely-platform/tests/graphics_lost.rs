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

/// Reruns `test` on a private bus, `dir` first in PATH.
fn on_a_bus(test: &str, dir: &Path) -> String {
    let path = std::env::var("PATH").unwrap();
    let out = Command::new("dbus-run-session")
        .arg("--")
        .arg(std::env::current_exe().unwrap())
        .args(["--exact", test, "--nocapture"])
        .env("PATH", format!("{}:{path}", dir.display()))
        .env(DIR, dir)
        .env_remove("ELY_NO_DIALOG")
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(out.status.success(), "{said}");
    std::fs::read_to_string(dir.join("ely.log")).unwrap()
}

/// Loses the graphics in this process, logging into `dir`.
fn lose(dir: &Path) {
    logging::init_in(AppId::Doc, dir).unwrap();
    startup::guard(AppId::Doc);
    std::thread::spawn(gpu_recovery::gives_up)
        .join()
        .unwrap_err();
}

struct Desktop(Arc<Mutex<Vec<(String, String, i32)>>>);

#[zbus::interface(name = "org.freedesktop.Notifications")]
impl Desktop {
    #[allow(clippy::too_many_arguments)] // the desktop's own call
    fn notify(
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
        self.0.lock().unwrap().push((summary, body, expires));
        1
    }
}

#[test]
fn the_desktop_shows_why_and_the_log_keeps_the_cause() {
    let test = "the_desktop_shows_why_and_the_log_keeps_the_cause";
    if let Some(dir) = std::env::var_os(DIR).map(PathBuf::from) {
        let heard = Arc::new(Mutex::new(Vec::new()));
        let _desktop = futures::executor::block_on(async {
            zbus::connection::Builder::session()?
                .name("org.freedesktop.Notifications")?
                .serve_at("/org/freedesktop/Notifications", Desktop(heard.clone()))?
                .build()
                .await
        })
        .unwrap();
        lose(&dir);
        let heard = heard.lock().unwrap();
        let [(summary, body, 0)] = heard.as_slice() else {
            panic!("{heard:?}");
        };
        assert_eq!(summary, "ElyDoc");
        let log = dir.join("ely.log").display().to_string();
        assert!(body.contains(HEARD) && body.ends_with(&log), "{body}");
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let log = on_a_bus(test, dir.path());
    assert!(log.contains("the GPU was lost"), "{log}");
    assert!(!log.contains("cannot start"), "{log}");
}

#[test]
fn without_a_notifier_a_dialog_of_its_own_shows_why() {
    let test = "without_a_notifier_a_dialog_of_its_own_shows_why";
    if let Some(dir) = std::env::var_os(DIR).map(PathBuf::from) {
        return lose(&dir);
    }
    let dir = tempfile::tempdir().unwrap();
    let zenity = dir.path().join("zenity");
    let said = dir.path().join("said");
    let script = format!(
        "#!/bin/sh\nprintf '%s\\n' \"$@\" > '{0}.new'\nmv '{0}.new' '{0}'\n",
        said.display()
    );
    std::fs::write(&zenity, script).unwrap();
    std::fs::set_permissions(&zenity, std::fs::Permissions::from_mode(0o755)).unwrap();
    on_a_bus(test, dir.path());
    let began = std::time::Instant::now();
    while !said.exists() && began.elapsed().as_secs() < 20 {
        std::thread::yield_now();
    }
    let text = std::fs::read_to_string(&said).unwrap();
    assert!(
        text.starts_with("--error\n") && text.contains(HEARD),
        "{text}"
    );
}
