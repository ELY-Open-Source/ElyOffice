//! Headless document daemon: same CLI, no window.

pub mod lok;

use std::{
    io::{self, Write as _},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicU64, Ordering},
        mpsc,
    },
    time::Duration,
};

use ely_files::SaveError;
use ely_platform::{AppId, instance};

use crate::remote;

pub use lok::{LokHost, LokSpec};

/// One app's headless document host; runs on one thread.
pub trait Handler {
    fn docs(&self) -> Vec<String>;
    fn open(&mut self, path: &Path) -> Result<String, String>;
    fn new_file(&mut self, path: &Path) -> Result<String, String>;
    fn save(&mut self, path: &Path) -> Result<String, String>;
    fn export(&mut self, path: &Path, target: &Path) -> Result<String, String>;
    fn close(&mut self, path: &Path) -> Result<String, String>;
    fn command(&mut self, words: &[String]) -> Result<String, String>;
    fn shutdown(&mut self);
}

/// Runs `app`'s headless daemon until `stop`; returns exit code.
pub fn serve<H: Handler>(app: AppId, make: impl FnOnce() -> io::Result<H>) -> i32 {
    #[cfg(target_os = "linux")]
    if let Err(error) = ely_platform::apps::hold_mount_alone() {
        eprintln!("{}: the AppImage mount stays shared: {error}", app.slug());
        return 1;
    }
    if let Err(error) = ely_platform::logging::join(app) {
        eprintln!("{}: logging did not start: {error:#}", app.slug());
        return 1;
    }
    serve_in(app, None, make)
}

/// Runs a headless daemon in `dir` (or the app's own).
pub fn serve_in<H: Handler>(
    app: AppId,
    dir: Option<&Path>,
    make: impl FnOnce() -> io::Result<H>,
) -> i32 {
    let slug = app.slug();
    let held = match dir {
        Some(dir) => instance::hold_headless_in(app, dir),
        None => instance::hold_headless(app),
    };
    let mut held = match held {
        Ok(Some(held)) => held,
        Ok(None) => return 0,
        Err(error) => {
            log::error!("{slug}: headless lock failed: {error}");
            eprintln!("{slug}: headless did not start: {error}");
            return 1;
        }
    };
    let mut host = match make() {
        Ok(host) => host,
        Err(error) => {
            log::error!("{slug}: headless host failed: {error}");
            eprintln!("{slug}: headless did not start: {error}");
            return 1;
        }
    };
    let (tx, rx) = mpsc::channel::<(String, mpsc::Sender<Result<String, String>>)>();
    if let Err(error) = held.serve(move |request| {
        let (reply_tx, reply_rx) = mpsc::channel();
        tx.send((request, reply_tx))
            .map_err(|_| format!("{} headless is stopping", app.name()))?;
        reply_rx
            .recv()
            .map_err(|_| format!("{} headless stopped before answering", app.name()))?
    }) {
        log::error!("{slug}: headless door failed: {error}");
        eprintln!("{slug}: headless did not start: {error}");
        host.shutdown();
        return 1;
    }
    log::info!("{slug}: headless daemon listening");
    while let Ok((raw, reply)) = rx.recv() {
        let (answer, stop) = match serde_json::from_str::<Vec<String>>(&raw) {
            Ok(words) => dispatch(&mut host, &words),
            Err(error) => (Err(format!("not a request: {error}")), false),
        };
        let _ = reply.send(answer);
        if stop {
            log::info!("{slug}: headless daemon stopping on request");
            break;
        }
    }
    drop(rx);
    held.drain(Duration::from_secs(5));
    host.shutdown();
    drop(held);
    0
}

/// Runs one headless request; second value tells whether to stop.
pub fn dispatch(host: &mut impl Handler, words: &[String]) -> (Result<String, String>, bool) {
    match words.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["docs"] => (Ok(remote::files_json(&host.docs())), false),
        ["open", file] => (host.open(Path::new(file)), false),
        ["new", file] => (host.new_file(Path::new(file)), false),
        ["save", file] => (host.save(Path::new(file)), false),
        ["export", file, target] => (host.export(Path::new(file), Path::new(target)), false),
        ["close", file] => (host.close(Path::new(file)), false),
        ["stop"] => (Ok(String::new()), true),
        ["batch", payload] => run_batch(host, payload),
        _ => (host.command(words), false),
    }
}

/// Runs a JSON array of planned requests in order.
fn run_batch(host: &mut impl Handler, payload: &str) -> (Result<String, String>, bool) {
    let steps: Vec<Vec<String>> = match serde_json::from_str(payload) {
        Ok(steps) => steps,
        Err(error) => return (Err(format!("invalid batch JSON: {error}")), false),
    };
    if steps.is_empty() {
        return (Err("batch must contain at least one command".into()), false);
    }
    let mut results = Vec::with_capacity(steps.len());
    let mut stopping = false;
    for (index, step) in steps.iter().enumerate() {
        let verb = step.first().map_or("empty", String::as_str);
        if stopping {
            return (Err(format!("step {index} ({verb}): commands cannot follow stop")), true);
        }
        if verb == "batch" {
            return (Err(format!("step {index} (batch): nested batch is not allowed")), false);
        }
        let (outcome, stop) = dispatch(host, step);
        match outcome {
            Ok(answer) => {
                results.push(answer);
                stopping = stop;
            }
            Err(why) => return (Err(format!("step {index} ({verb}): {why}")), stopping),
        }
    }
    (Ok(serde_json::Value::from(results).to_string()), stopping)
}

/// Whether `app`'s desktop window currently holds `path`.
pub fn gui_holds(app: AppId, path: &Path) -> io::Result<bool> {
    let dir = ely_platform::data_dir(app).map_err(io::Error::other)?;
    gui_holds_in(app, &dir, path)
}

/// Checks a desktop door in `dir` for `path`.
pub(crate) fn gui_holds_in(app: AppId, dir: &Path, path: &Path) -> io::Result<bool> {
    if !instance::is_running_in(dir)? {
        return Ok(false);
    }
    let reply = match instance::ask_in(app, dir, r#"["docs"]"#) {
        Ok(reply) => reply,
        Err(error) if matches!(error.kind(), io::ErrorKind::NotFound | io::ErrorKind::ConnectionRefused) => {
            return Ok(false);
        }
        Err(error) => return Err(error),
    };
    let files: Vec<String> = serde_json::from_str(&reply)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, format!("unreadable docs list: {error}")))?;
    Ok(files.iter().any(|open| same_path(Path::new(open), path)))
}

/// Canonicalized path identity for matching open files.
pub fn identity(path: &Path) -> io::Result<PathBuf> {
    crate::save::identity(path)
}

/// Whether `a` and `b` refer to the same file.
pub fn same_path(a: &Path, b: &Path) -> bool {
    if a == b {
        return true;
    }
    if matches!(ely_files::same_file(a, b), Ok(true)) {
        return true;
    }
    matches!((identity(a), identity(b)), (Ok(a), Ok(b)) if a == b)
}

/// Writes `blanks`' matching template to a new `file`.
pub fn write_blank(file: &Path, blanks: &[(&str, &[u8])]) -> Result<(), String> {
    let ext = file
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or_default()
        .to_lowercase();
    let Some((_, blank)) = blanks.iter().find(|(each, _)| *each == ext) else {
        let supported = blanks.iter().map(|(ext, _)| format!(".{ext}")).collect::<Vec<_>>().join(", ");
        return Err(format!("{}: cannot create this type (supported: {supported})", file.display()));
    };
    let made = std::fs::OpenOptions::new().write(true).create_new(true).open(file);
    let mut out = match made {
        Ok(out) => out,
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
            return Err(format!("{}: file already exists", file.display()));
        }
        Err(error) => return Err(format!("could not open {}: {error}", file.display())),
    };
    out.write_all(blank)
        .and_then(|()| out.sync_all())
        .map_err(|error| format!("could not open {}: {error}", file.display()))
}

static SCRATCH: AtomicU64 = AtomicU64::new(1);

/// A temporary work folder removed when dropped.
pub struct Scratch(PathBuf);

impl Scratch {
    /// Creates an exclusive temporary work folder.
    pub fn new() -> io::Result<Self> {
        let base = std::env::temp_dir();
        let pid = std::process::id();
        loop {
            let seq = SCRATCH.fetch_add(1, Ordering::Relaxed);
            let dir = base.join(format!("ely-headless-{pid}-{seq}"));
            match std::fs::create_dir(&dir) {
                Ok(()) => return Ok(Self(dir)),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error),
            }
        }
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Human-readable reason a headless save failed.
pub fn save_error(path: &Path, error: SaveError) -> String {
    match error {
        SaveError::Conflict => {
            format!("{}: changed on disk since open; close and reopen or export to a new file", path.display())
        }
        SaveError::Refused(state) => format!("{}: cannot save ({state})", path.display()),
        SaveError::Io(error) => error.to_string(),
    }
}

#[cfg(test)]
mod tests;
