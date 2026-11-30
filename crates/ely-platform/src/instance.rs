//! One running copy per app; two would wipe shared data.

mod door;

use std::{
    fs::File,
    io,
    path::{Path, PathBuf},
    sync::OnceLock,
    time::Duration,
};

pub use door::Door;

use crate::AppId;

/// The lock this process holds while it runs.
static HELD: OnceLock<File> = OnceLock::new();

/// How long a second copy waits for the door.
const WAIT: Duration = Duration::from_secs(10);

/// What a start asks: files, maybe a new window.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Launch {
    pub files: Vec<PathBuf>,
    pub new_window: bool,
}

/// What starting a copy found.
pub enum Start {
    /// This copy runs; its door takes later copies' files.
    First(Door),
    /// A running copy took the files; this one ends.
    Handed,
}

/// Takes `app`'s lock, or hands `files` to its holder.
pub fn hold(app: AppId, launch: &Launch) -> io::Result<Start> {
    let dir = crate::data_dir(app).map_err(io::Error::other)?;
    std::fs::create_dir_all(&dir)?;
    start(app, &dir, launch)
}

/// A held headless lock and door; drop cleans up.
pub struct Headless {
    door: Option<Door>,
    active: Option<door::InFlight>,
    dir: PathBuf,
    _lock: File,
}

impl Headless {
    /// Serves headless requests; keep `self` alive until shutdown.
    pub fn serve(
        &mut self,
        reply: impl Fn(String) -> Result<String, String> + Send + Sync + 'static,
    ) -> io::Result<()> {
        let door = self.door.take().ok_or_else(|| io::Error::other("headless door already served"))?;
        self.active = Some(door.serve_tracked(|_| false, reply)?);
        Ok(())
    }

    /// Waits for active request replies to finish writing.
    pub fn drain(&self, timeout: Duration) {
        if let Some(active) = &self.active {
            active.drain(timeout);
        }
    }
}

impl Drop for Headless {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(self.dir.join("instance.door"));
    }
}

/// The headless daemon's folder under `app`'s data directory.
pub fn headless_dir(app: AppId) -> io::Result<PathBuf> {
    Ok(crate::data_dir(app).map_err(io::Error::other)?.join("headless"))
}

/// Takes `app`'s headless lock, or None if already running.
pub fn hold_headless(app: AppId) -> io::Result<Option<Headless>> {
    hold_headless_in(app, &headless_dir(app)?)
}

/// Takes a headless lock in `dir`, or None if held.
pub fn hold_headless_in(app: AppId, dir: &Path) -> io::Result<Option<Headless>> {
    std::fs::create_dir_all(dir)?;
    let file = std::fs::OpenOptions::new().write(true).create(true).truncate(false).open(dir.join("instance.lock"))?;
    match lock(&file)? {
        None => Ok(Some(Headless { door: Some(Door::open(dir)?), active: None, dir: dir.to_path_buf(), _lock: file })),
        Some(holder) => {
            log::info!("{}: headless already running ({holder})", app.slug());
            Ok(None)
        }
    }
}

/// Sends `request` to `app`'s headless daemon; its answer.
pub fn ask_headless(app: AppId, request: &str) -> io::Result<String> {
    ask_headless_in(app, &headless_dir(app)?, request)
}

/// Sends `request` to a headless daemon in `dir`.
pub fn ask_headless_in(app: AppId, dir: &Path, request: &str) -> io::Result<String> {
    if !dir.join("instance.door").try_exists()? {
        return Err(io::Error::new(io::ErrorKind::NotFound, format!("{} headless is not running", app.name())));
    }
    door::ask_headless(dir, request)
}

/// Sends `request` to the running `app`; its answer.
pub fn ask(app: AppId, request: &str) -> io::Result<String> {
    door::ask(&running(app)?, request)
}

/// Sends `request` to a running door in `dir`.
pub fn ask_in(app: AppId, dir: &Path, request: &str) -> io::Result<String> {
    if !dir.join("instance.door").try_exists()? {
        return Err(io::Error::new(io::ErrorKind::NotFound, format!("{} is not running", app.name())));
    }
    door::ask(dir, request)
}

/// Whether `app`'s desktop copy currently holds its lock.
pub fn is_running(app: AppId) -> io::Result<bool> {
    is_running_in(&crate::data_dir(app).map_err(io::Error::other)?)
}

/// Whether another process holds `dir`'s instance lock.
pub fn is_running_in(dir: &Path) -> io::Result<bool> {
    let path = dir.join("instance.lock");
    let file = match std::fs::OpenOptions::new().write(true).open(&path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(io::Error::new(error.kind(), format!("{}: {error}", path.display()))),
    };
    Ok(lock(&file)?.is_some())
}

/// Hands `launch` to the running `app`, like a second start.
pub fn hand(app: AppId, launch: &Launch) -> io::Result<()> {
    door::hand(&running(app)?, launch, WAIT)
}

/// `app`'s data folder, if its door is there.
fn running(app: AppId) -> io::Result<PathBuf> {
    let dir = crate::data_dir(app).map_err(io::Error::other)?;
    if !dir.join("instance.door").try_exists()? {
        return Err(io::Error::new(io::ErrorKind::NotFound, format!("{} is not running", app.name())));
    }
    Ok(dir)
}

fn start(app: AppId, dir: &Path, launch: &Launch) -> io::Result<Start> {
    match take(app, dir) {
        Ok(()) => Ok(Start::First(Door::open(dir)?)),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => match door::hand(dir, launch, WAIT) {
            Ok(()) => Ok(Start::Handed),
            Err(handing) => Err(io::Error::new(handing.kind(), format!("{error} and did not take the files: {handing}"))),
        },
        Err(error) => Err(error),
    }
}

fn take(app: AppId, dir: &Path) -> io::Result<()> {
    let file = std::fs::OpenOptions::new().write(true).create(true).truncate(false).open(dir.join("instance.lock"))?;
    match lock(&file)? {
        None => HELD.set(file).map_err(|_| io::Error::other("this process took its instance lock twice")),
        Some(holder) => Err(io::Error::new(io::ErrorKind::AlreadyExists, format!("{} is already running ({holder})", app.name()))),
    }
}

/// Every app's lock under `root`, or the first app running.
pub(crate) fn closed(root: &Path) -> io::Result<Result<Vec<File>, AppId>> {
    let mut held = Vec::new();
    for app in AppId::ALL {
        let dir = root.join(app.slug());
        if !dir.try_exists()? {
            continue;
        }
        let file = std::fs::OpenOptions::new().write(true).create(true).truncate(false).open(dir.join("instance.lock"))?;
        if lock(&file)?.is_some() {
            return Ok(Err(app));
        }
        held.push(file);
    }
    Ok(Ok(held))
}

/// The apps besides `me` running now.
pub fn open_besides(me: AppId) -> io::Result<Vec<AppId>> {
    open_in(&crate::root().map_err(io::Error::other)?, me)
}

fn open_in(root: &Path, me: AppId) -> io::Result<Vec<AppId>> {
    let mut open = Vec::new();
    // Our own lock: probing it would drop it.
    for app in AppId::ALL.into_iter().filter(|app| *app != me) {
        if is_running_in(&root.join(app.slug()))? {
            open.push(app);
        }
    }
    Ok(open)
}

/// Locks `file`, or names its holder as the OS reports.
#[cfg(unix)]
fn lock(file: &File) -> io::Result<Option<String>> {
    use std::os::unix::io::AsRawFd;
    let fd = file.as_raw_fd();
    loop {
        let mut want: libc::flock = unsafe { std::mem::zeroed() };
        want.l_type = libc::F_WRLCK as _;
        want.l_whence = libc::SEEK_SET as _;
        if unsafe { libc::fcntl(fd, libc::F_SETLK, &want) } == 0 {
            return Ok(None);
        }
        let error = io::Error::last_os_error();
        if !matches!(error.raw_os_error(), Some(libc::EACCES | libc::EAGAIN)) {
            return Err(error);
        }
        let mut held = want;
        if unsafe { libc::fcntl(fd, libc::F_GETLK, &mut held) } != 0 {
            return Err(io::Error::last_os_error());
        }
        // Let go between the two calls: try again.
        if i64::from(held.l_type) != i64::from(libc::F_UNLCK) {
            return Ok(Some(format!("process {}", held.l_pid)));
        }
    }
}

/// Windows names no holder; the lock alone refuses.
#[cfg(windows)]
fn lock(file: &File) -> io::Result<Option<String>> {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Storage::FileSystem::{LOCKFILE_EXCLUSIVE_LOCK, LOCKFILE_FAIL_IMMEDIATELY, LockFileEx};
    const ERROR_LOCK_VIOLATION: i32 = 33;
    let flags = LOCKFILE_EXCLUSIVE_LOCK | LOCKFILE_FAIL_IMMEDIATELY;
    let mut overlapped = unsafe { std::mem::zeroed() };
    match unsafe { LockFileEx(file.as_raw_handle(), flags, 0, u32::MAX, u32::MAX, &mut overlapped) } {
        0 if io::Error::last_os_error().raw_os_error() == Some(ERROR_LOCK_VIOLATION) => Ok(Some("another copy holds its lock".into())),
        0 => Err(io::Error::last_os_error()),
        _ => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copies_started_together_name_the_one_holder() {
        let dir = tempfile::tempdir().expect("a temp dir");
        let exe = std::env::current_exe().expect("this test");
        let copies: Vec<_> = (0..6)
            .map(|_| {
                std::process::Command::new(&exe)
                    .args(["--exact", "instance::tests::one_copy", "--nocapture"])
                    .env("ELY_INSTANCE_DIR", dir.path())
                    .stdout(std::process::Stdio::piped())
                    .spawn()
                    .expect("a copy")
            })
            .collect();
        let said: Vec<String> = copies
            .into_iter()
            .map(|copy| String::from_utf8_lossy(&copy.wait_with_output().expect("ends").stdout).into_owned())
            .collect();
        let holders: Vec<&String> = said.iter().filter(|out| out.contains("HELD")).collect();
        assert_eq!(holders.len(), 1, "{said:?}");
        let holder = holders[0].split("HELD ").nth(1).and_then(|rest| rest.split_whitespace().next()).expect("its pid");
        let refused: Vec<&String> = said.iter().filter(|out| out.contains("REFUSED")).collect();
        assert_eq!(refused.len(), 5, "{said:?}");
        // Unix names the holder; Windows cannot ask.
        let named = if cfg!(unix) { format!("(process {holder})") } else { "(another copy holds its lock)".into() };
        for out in refused {
            assert!(out.contains(&named), "{out}");
        }
    }

    #[test]
    fn only_other_running_apps_count_as_open() {
        use std::io::BufRead;
        let root = tempfile::tempdir().expect("a temp dir");
        let doc = root.path().join(AppId::Doc.slug());
        std::fs::create_dir_all(&doc).expect("a folder");
        std::fs::create_dir_all(root.path().join(AppId::Table.slug())).expect("a folder");
        std::fs::write(root.path().join(AppId::Table.slug()).join("instance.lock"), "").expect("a free lock");
        let mut copy = std::process::Command::new(std::env::current_exe().expect("this test"))
            .args(["--exact", "instance::tests::one_copy", "--nocapture"])
            .env("ELY_INSTANCE_DIR", &doc)
            .stdout(std::process::Stdio::piped())
            .spawn()
            .expect("a copy");
        let mut said = std::io::BufReader::new(copy.stdout.take().expect("its output")).lines();
        assert!(said.any(|line| line.expect("a line").contains("HELD")), "the copy did not hold");
        assert_eq!(open_in(root.path(), AppId::Mark).expect("read"), vec![AppId::Doc]);
        assert_eq!(open_in(root.path(), AppId::Doc).expect("read"), vec![], "itself never counts");
        assert!(copy.wait().expect("ends").success());
        assert_eq!(open_in(root.path(), AppId::Mark).expect("read"), vec![], "a quit app is closed");
    }

    #[test]
    fn a_second_copy_hands_its_files_to_the_first() {
        use std::io::BufRead;
        let dir = tempfile::tempdir().expect("a temp dir");
        let exe = std::env::current_exe().expect("this test");
        let mut first = std::process::Command::new(&exe)
            .args(["--exact", "instance::tests::first_copy", "--nocapture"])
            .env("ELY_FIRST_DIR", dir.path())
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .spawn()
            .expect("the first copy");
        let mut said = std::io::BufReader::new(first.stdout.take().expect("its output")).lines().map(|line| line.expect("a line"));
        assert!(said.by_ref().any(|line| line.contains("HELD")), "the first copy did not start");
        let file = std::path::PathBuf::from("C:/notes/a b.md");
        let second = start(AppId::Doc, dir.path(), &Launch { files: vec![file.clone()], new_window: false }).expect("handed over");
        assert!(matches!(second, Start::Handed));
        // The receipt came; the first copy may end.
        drop(first.stdin.take());
        let got = said.find(|line| line.contains("GOT"));
        assert_eq!(got.as_deref().and_then(|line| line.split("GOT ").nth(1)), Some(file.to_str().expect("text")));
        assert!(first.wait().expect("ends").success());
    }

    #[test]
    fn a_request_gets_the_app_s_answer_or_its_refusal() {
        let dir = tempfile::tempdir().expect("a temp dir");
        let door = Door::open(dir.path()).expect("a door");
        let (sender, handed) = std::sync::mpsc::channel();
        let sender = std::sync::Mutex::new(sender);
        let reply = |request: String| match request.as_str() {
            "cell" => Ok("42".to_string()),
            "long" => Ok("汉".repeat(200_000)),
            other => Err(format!("{other} is unknown")),
        };
        door.serve(move |launch: Launch| sender.lock().expect("a sender").send(launch.files).is_ok(), reply).expect("served");
        assert_eq!(door::ask(dir.path(), "cell").expect("answered"), "42");
        assert_eq!(door::ask(dir.path(), "long").expect("a long answer").chars().count(), 200_000);
        assert_eq!(door::ask(dir.path(), &"x".repeat(300_000)).expect_err("echoed").to_string().len(), 300_011);
        let refused = door::ask(dir.path(), "save").expect_err("refused");
        assert_eq!(refused.to_string(), "save is unknown");
        let file = PathBuf::from("C:/a.xlsx");
        door::hand(dir.path(), &Launch { files: vec![file.clone()], new_window: false }, WAIT).expect("handed");
        assert_eq!(handed.recv().expect("files"), vec![file], "hand-overs still work");
    }

    #[test]
    fn headless_door_answers_and_cleans_up_on_drop() {
        let dir = tempfile::tempdir().expect("a temp dir");
        let mut held = hold_headless_in(AppId::Table, dir.path()).expect("locks").expect("first");
        held.serve(|req| Ok(format!("echo:{req}"))).expect("served");
        assert_eq!(ask_headless_in(AppId::Table, dir.path(), "docs").expect("answered"), "echo:docs");
        drop(held);
        assert!(!dir.path().join("instance.door").exists(), "door removed on drop");
        assert_eq!(
            ask_headless_in(AppId::Table, dir.path(), "docs").expect_err("gone").kind(),
            io::ErrorKind::NotFound,
        );
    }

    /// The first copy: holds, then reports one hand-over.
    #[test]
    fn first_copy() {
        let Ok(dir) = std::env::var("ELY_FIRST_DIR") else {
            return;
        };
        let Ok(Start::First(door)) = start(AppId::Doc, Path::new(&dir), &Launch::default()) else {
            panic!("the first copy did not hold");
        };
        let (sender, heard) = std::sync::mpsc::channel();
        let sender = std::sync::Mutex::new(sender);
        door.serve(move |launch: Launch| sender.lock().expect("a sender").send(launch.files).is_ok(), |_| Err("no requests".into())).expect("served");
        println!("HELD");
        let files = heard.recv_timeout(std::time::Duration::from_secs(20)).expect("a hand-over");
        println!("GOT {}", files[0].display());
        // Its door sends the receipt before this exits.
        std::io::Read::read_to_end(&mut std::io::stdin(), &mut Vec::new()).expect("the parent's word");
    }

    /// One copy, in a process of its own.
    #[test]
    fn one_copy() {
        let Ok(dir) = std::env::var("ELY_INSTANCE_DIR") else {
            return;
        };
        match take(AppId::Doc, Path::new(&dir)) {
            Ok(()) => {
                println!("HELD {} ", std::process::id());
                // Holds the instance while the other copy tries.
                std::thread::sleep(std::time::Duration::from_millis(1500));
            }
            Err(error) => println!("REFUSED {error}"),
        }
    }
}
