//! Stopping Git on Windows, as Git for Windows does.

use std::{
    collections::HashSet,
    ffi::c_void,
    io,
    os::windows::io::{AsRawHandle, FromRawHandle as _, OwnedHandle},
    sync::OnceLock,
    time::{Duration, Instant},
};

use windows_sys::{
    Win32::{
        Foundation::{
            ERROR_INVALID_PARAMETER, ERROR_NO_MORE_FILES, FILETIME, INVALID_HANDLE_VALUE,
            STILL_ACTIVE, WAIT_OBJECT_0,
        },
        System::{
            Console::SetConsoleCtrlHandler,
            Diagnostics::ToolHelp::{
                CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
                TH32CS_SNAPPROCESS,
            },
            LibraryLoader::{GetModuleHandleW, GetProcAddress},
            Threading::{
                CreateRemoteThread, GetCurrentProcess, GetExitCodeProcess, GetProcessTimes,
                IsWow64Process, OpenProcess, PROCESS_CREATE_THREAD, PROCESS_QUERY_INFORMATION,
                PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE,
                PROCESS_VM_OPERATION, PROCESS_VM_READ, PROCESS_VM_WRITE, TerminateProcess,
                WaitForSingleObject,
            },
        },
    },
    core::BOOL,
};

use super::lineage::{Listed, Member, descendants, family};

/// Git for Windows waits this long, then ends the tree.
const GRACE: Duration = Duration::from_secs(10);

/// Between two looks for helpers born meanwhile.
const PAUSE: Duration = Duration::from_millis(20);

type Routine = unsafe extern "system" fn(*mut c_void) -> u32;

fn checked(done: BOOL) -> io::Result<()> {
    match done {
        0 => Err(io::Error::last_os_error()),
        _ => Ok(()),
    }
}

/// Git started after this hears Ctrl+C.
pub fn hear() -> io::Result<()> {
    static SET: OnceLock<Result<(), String>> = OnceLock::new();
    // A parent may have passed down "ignore Ctrl+C".
    SET.get_or_init(|| {
        checked(unsafe { SetConsoleCtrlHandler(None, 0) }).map_err(|e| e.to_string())
    })
    .clone()
    .map_err(io::Error::other)
}

/// One of Git's processes; `host` marks a console host.
struct Found {
    pid: u32,
    born: u64,
    host: bool,
    process: io::Result<OwnedHandle>,
}

/// One Git's stop: whom it met, whom it holds.
struct Hunt {
    root: u32,
    routine: Routine,
    /// By id and start; the dead count, for their helpers.
    known: Vec<(u32, u64)>,
    met: HashSet<u32>,
    held: Vec<OwnedHandle>,
}

/// Stops Git, born at `born`: whether any took it.
pub fn stop(root: u32, born: u64) -> io::Result<bool> {
    let mut hunt = Hunt::new(root, born)?;
    let (_, told) = hunt.look()?;
    std::thread::spawn(move || hunt.finish());
    told
}

impl Hunt {
    fn new(root: u32, born: u64) -> io::Result<Self> {
        Ok(Hunt {
            root,
            routine: ctrl_routine()?,
            known: vec![(root, born)],
            met: HashSet::new(),
            held: Vec::new(),
        })
    }

    /// Tells those not met before; whether any were.
    fn look(&mut self) -> io::Result<(bool, io::Result<bool>)> {
        let (found, unread) = tree(&self.known)?;
        for pid in unread {
            if self.met.insert(pid) {
                log::warn!(
                    "tree: git {}'s {pid} left out: a start time was unread",
                    self.root
                );
            }
        }
        // All are opened first: an exit frees its number.
        let new: Vec<Found> = found
            .into_iter()
            .filter(|(pid, ..)| !self.met.contains(pid))
            .map(|(pid, host, born)| Found {
                pid,
                born,
                host,
                process: open(pid),
            })
            .collect();
        Ok((!new.is_empty(), self.tell(new)))
    }

    /// Ctrl+C to each; an error: one did not take it.
    fn tell(&mut self, all: Vec<Found>) -> io::Result<bool> {
        let (root, mut asked, mut left) = (self.root, 0, None);
        for Found {
            pid,
            born,
            host,
            process,
        } in all
        {
            self.met.insert(pid);
            if pid != self.root {
                self.known.push((pid, born));
            }
            let process = match process {
                Ok(process) => process,
                Err(error) if error.raw_os_error() == Some(ERROR_INVALID_PARAMETER as i32) => {
                    log::info!("tree: git {root}'s {pid} had ended");
                    continue;
                }
                Err(error) => {
                    log::error!("tree: git {root}'s {pid} cannot be stopped: {error}");
                    left = left.or(Some(error));
                    continue;
                }
            };
            // Its console host is no Git.
            if !host {
                match interrupt(&process, self.routine) {
                    Ok(()) => asked += 1,
                    // An exiting Git takes no Ctrl+C; its helpers still do.
                    Err(error) if ending(&process) => {
                        log::info!("tree: git {root}'s {pid} was ending: {error}");
                    }
                    Err(error) => {
                        log::error!("tree: git {root}'s {pid} took no ctrl-c: {error}");
                        left = left.or(Some(error));
                    }
                }
            }
            self.held.push(process);
        }
        if asked > 0 {
            log::info!("tree: git {root}: {asked} took ctrl-c");
        }
        left.map_or(Ok(asked > 0), Err)
    }

    /// Whether a later look met anyone.
    fn met_more(&mut self) -> bool {
        match self.look() {
            // One not told is logged, and ended below.
            Ok((more, _)) => more,
            Err(error) => {
                log::error!("tree: git {}'s helpers unread: {error}", self.root);
                false
            }
        }
    }

    /// Git's exit can hang behind a blocked read.
    fn finish(mut self) {
        let deadline = Instant::now() + GRACE;
        while Instant::now() < deadline {
            // Once all ended, none can start another.
            let ended = self.held.iter().all(ended);
            if !self.met_more() && ended {
                return;
            }
            std::thread::sleep(PAUSE);
        }
        let root = self.root;
        log::warn!("tree: git {root}'s tree still runs after ctrl-c; ending it");
        loop {
            for process in self.held.iter().rev().filter(|process| !ended(process)) {
                if let Err(error) =
                    checked(unsafe { TerminateProcess(process.as_raw_handle(), 130) })
                {
                    log::error!("tree: git {root} did not end: {error}");
                }
            }
            if !self.met_more() {
                return;
            }
        }
    }
}

fn ended(process: &OwnedHandle) -> bool {
    unsafe { WaitForSingleObject(process.as_raw_handle(), 0) == WAIT_OBJECT_0 }
}

/// An exit code is set before the process is gone.
fn ending(process: &OwnedHandle) -> bool {
    let mut code = 0;
    let read = checked(unsafe { GetExitCodeProcess(process.as_raw_handle(), &mut code) });
    read.is_ok() && code != STILL_ACTIVE as u32
}

fn ctrl_routine() -> io::Result<Routine> {
    let name: Vec<u16> = "kernelbase\0".encode_utf16().collect();
    // SAFETY: both names end in NUL.
    unsafe {
        let module = GetModuleHandleW(name.as_ptr());
        if module.is_null() {
            return Err(io::Error::last_os_error());
        }
        let found = GetProcAddress(module, c"CtrlRoutine".as_ptr().cast())
            .ok_or_else(io::Error::last_os_error)?;
        Ok(std::mem::transmute::<
            unsafe extern "system" fn() -> isize,
            Routine,
        >(found))
    }
}

/// `known` and what they started, and those unread.
fn tree(known: &[(u32, u64)]) -> io::Result<(Vec<Member>, Vec<u32>)> {
    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
    if snapshot == INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error());
    }
    let snapshot = unsafe { OwnedHandle::from_raw_handle(snapshot) };
    let mut entry = PROCESSENTRY32W {
        dwSize: size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };
    let mut all = Vec::new();
    let mut more = unsafe { Process32FirstW(snapshot.as_raw_handle(), &mut entry) };
    while more != 0 {
        let end = entry
            .szExeFile
            .iter()
            .position(|&unit| unit == 0)
            .unwrap_or(260);
        let name = String::from_utf16_lossy(&entry.szExeFile[..end]);
        let pid = entry.th32ProcessID;
        all.push(Listed {
            pid,
            parent: entry.th32ParentProcessID,
            created: None,
            host: name.eq_ignore_ascii_case("conhost.exe"),
        });
        more = unsafe { Process32NextW(snapshot.as_raw_handle(), &mut entry) };
    }
    let last = io::Error::last_os_error();
    if last.raw_os_error() != Some(ERROR_NO_MORE_FILES as i32) {
        return Err(last);
    }
    // Only the family's start times: the look stays short.
    for listed in family(known, &mut all) {
        listed.created = created(listed.pid);
    }
    Ok(descendants(known, &all))
}

/// Start time in 100 ns ticks; readable after exit too.
pub fn born(process: &impl AsRawHandle) -> io::Result<u64> {
    let [mut born, mut ended, mut kernel, mut user] = [FILETIME::default(); 4];
    // SAFETY: an open handle and four FILETIMEs.
    checked(unsafe {
        GetProcessTimes(
            process.as_raw_handle(),
            &mut born,
            &mut ended,
            &mut kernel,
            &mut user,
        )
    })?;
    Ok((u64::from(born.dwHighDateTime) << 32) | u64::from(born.dwLowDateTime))
}

/// Start time by pid; None if gone or unopenable.
fn created(pid: u32) -> Option<u64> {
    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if process.is_null() {
        return None;
    }
    born(&unsafe { OwnedHandle::from_raw_handle(process) }).ok()
}

fn open(pid: u32) -> io::Result<OwnedHandle> {
    let rights = PROCESS_CREATE_THREAD
        | PROCESS_QUERY_INFORMATION
        | PROCESS_VM_OPERATION
        | PROCESS_VM_READ
        | PROCESS_VM_WRITE
        | PROCESS_TERMINATE
        | PROCESS_SYNCHRONIZE;
    let process = unsafe { OpenProcess(rights, 0, pid) };
    if process.is_null() {
        return Err(io::Error::last_os_error());
    }
    Ok(unsafe { OwnedHandle::from_raw_handle(process) })
}

/// Windows' own Ctrl+C: a thread at CtrlRoutine.
fn interrupt(process: &OwnedHandle, routine: Routine) -> io::Result<()> {
    let handle = process.as_raw_handle();
    let (mut ours, mut theirs) = (0, 0);
    // SAFETY: handles stay open across the calls.
    unsafe {
        checked(IsWow64Process(GetCurrentProcess(), &mut ours))?;
        checked(IsWow64Process(handle, &mut theirs))?;
        if ours != theirs {
            return Err(io::Error::other(
                "a Git of another architecture cannot be stopped",
            ));
        }
        // The argument is CTRL_C_EVENT, zero.
        let thread = CreateRemoteThread(
            handle,
            std::ptr::null(),
            0,
            Some(routine),
            std::ptr::null(),
            0,
            std::ptr::null_mut(),
        );
        if thread.is_null() {
            return Err(io::Error::last_os_error());
        }
        drop(OwnedHandle::from_raw_handle(thread));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use crate::tests::{committed, git, sh};

    /// Run by the test below as its helper.
    #[test]
    #[ignore = "a helper process"]
    fn deaf() {
        let Some(marker) = std::env::var_os("ELY_DEAF") else {
            return;
        };
        super::checked(unsafe { super::SetConsoleCtrlHandler(None, 1) }).expect("deaf");
        std::fs::write(marker, "").expect("marks");
        // Outlives the test, which kills this process.
        std::thread::sleep(Duration::from_secs(60));
    }

    /// A process of ours that waits until it is ended.
    fn waiting() -> std::process::Child {
        waiting_as("ping".as_ref())
    }

    fn waiting_as(ping: &std::path::Path) -> std::process::Child {
        super::hear().expect("as Git is started");
        std::process::Command::new(ping)
            .args(["-n", "60", "127.0.0.1"])
            .stdout(std::process::Stdio::null())
            .spawn()
            .expect("ping starts")
    }

    /// `child` as a look finds it.
    fn found(
        child: &std::process::Child,
        process: std::io::Result<super::OwnedHandle>,
    ) -> super::Found {
        super::Found {
            pid: child.id(),
            born: super::born(child).expect("a start time"),
            host: false,
            process,
        }
    }

    /// As `stop`, once it looked.
    fn ask(all: Vec<super::Found>) -> std::io::Result<bool> {
        let mut hunt = super::Hunt::new(all[0].pid, all[0].born).expect("a hunt");
        let told = hunt.tell(all);
        std::thread::spawn(move || hunt.finish());
        told
    }

    /// Long before the ten seconds: by Ctrl+C.
    fn ends_by_ctrl_c(child: &mut std::process::Child, since: Instant) {
        let status = child.wait().expect("it ends");
        let took = since.elapsed();
        assert!(!status.success(), "{status}");
        assert!(took < Duration::from_secs(8), "{took:?}");
    }

    #[test]
    fn one_that_ends_before_its_ctrl_c_spares_no_other() {
        let (mut first, mut second) = (waiting(), waiting());
        let all = [&first, &second].map(|child| found(child, super::open(child.id())));
        // Between the look and the Ctrl+C, as a helper may.
        first.kill().expect("ends");
        first.wait().expect("ended");
        let since = Instant::now();
        ask(all.into()).expect("an ended process is no failure");
        ends_by_ctrl_c(&mut second, since);
    }

    #[test]
    fn one_that_cannot_be_opened_is_told_and_spares_no_other() {
        let (mut first, mut shut, mut last) = (waiting(), waiting(), waiting());
        let refused = std::io::Error::from_raw_os_error(5);
        let all = vec![
            found(&first, super::open(first.id())),
            found(&shut, Err(refused)),
            found(&last, super::open(last.id())),
        ];
        let since = Instant::now();
        let error = ask(all).expect_err("one was not stopped");
        assert_eq!(error.raw_os_error(), Some(5));
        ends_by_ctrl_c(&mut first, since);
        ends_by_ctrl_c(&mut last, since);
        assert!(shut.try_wait().expect("reads").is_none(), "untouched");
        shut.kill().expect("ends");
        shut.wait().expect("ended");
    }

    #[test]
    fn one_that_takes_no_ctrl_c_is_told_and_ended_after_the_grace() {
        // A 32-bit process takes no thread of ours.
        let windows = std::env::var_os("SystemRoot").expect("Windows");
        let ping = std::path::Path::new(&windows).join("SysWOW64/ping.exe");
        let (mut deaf, mut other) = (waiting_as(&ping), waiting());
        let all = [&deaf, &other].map(|child| found(child, super::open(child.id())));
        let since = Instant::now();
        let error = ask(all.into()).expect_err("one took no ctrl-c");
        assert!(error.to_string().contains("architecture"), "{error}");
        ends_by_ctrl_c(&mut other, since);
        deaf.wait().expect("ended");
        let took = since.elapsed().as_secs();
        assert!((10..15).contains(&took), "{took} s");
    }

    /// Hears Ctrl+C, and goes on.
    unsafe extern "system" fn goes_on(_: u32) -> super::BOOL {
        1
    }

    /// Run by the test below: starts its helper when told.
    #[test]
    #[ignore = "a helper process"]
    fn late() {
        let Some(dir) = std::env::var_os("ELY_LATE").map(std::path::PathBuf::from) else {
            return;
        };
        super::checked(unsafe { super::SetConsoleCtrlHandler(Some(goes_on), 1) }).expect("hears");
        std::fs::write(dir.join("ready"), "").expect("marks");
        while !dir.join("go").exists() {
            std::thread::sleep(Duration::from_millis(5));
        }
        waiting().wait().expect("its helper ends");
    }

    #[test]
    fn a_helper_started_after_the_stop_is_stopped_too() {
        let dir = tempfile::tempdir().expect("a temp dir");
        super::hear().expect("as Git is started");
        let mut git = std::process::Command::new(std::env::current_exe().expect("this test"))
            .args(["--exact", "running::win::tests::late", "--ignored"])
            .env("ELY_LATE", dir.path())
            .stdout(std::process::Stdio::null())
            .spawn()
            .expect("starts");
        let start = Instant::now();
        while !dir.path().join("ready").exists() {
            assert!(start.elapsed() < Duration::from_secs(60), "never ready");
            std::thread::sleep(Duration::from_millis(5));
        }
        let since = Instant::now();
        super::stop(git.id(), super::born(&git).expect("a start time")).expect("told");
        std::fs::write(dir.path().join("go"), "").expect("marks");
        let status = git.wait().expect("it ends");
        let took = since.elapsed();
        assert!(status.success(), "its helper's end let it go on: {status}");
        assert!(took < Duration::from_secs(8), "{took:?}");
    }

    #[test]
    fn a_helper_that_outlives_git_is_ended_too() {
        let dir = tempfile::tempdir().expect("a temp dir");
        let root = committed(dir.path());
        let bare = dir.path().join("bare.git");
        sh(
            dir.path(),
            &["init", "-q", "--bare", &bare.to_string_lossy()],
        );
        let slash = |path: &std::path::Path| path.to_string_lossy().replace('\\', "/");
        let (marker, exe) = (
            dir.path().join("deaf"),
            std::env::current_exe().expect("this test"),
        );
        let hook = format!(
            "#!/bin/sh\nELY_DEAF='{}' '{}' --exact running::win::tests::deaf --ignored --nocapture\n",
            slash(&marker),
            slash(&exe)
        );
        std::fs::write(root.join(".git/hooks/pre-push"), hook).expect("a hook");
        let running = git()
            .start(&root, &["push", &bare.to_string_lossy(), "HEAD:main"])
            .expect("starts");
        let stop = running.stop();
        let (done, result) = std::sync::mpsc::channel();
        std::thread::spawn(move || done.send(running.follow(|_| {})));
        let start = Instant::now();
        while !marker.exists() {
            assert!(
                start.elapsed() < Duration::from_secs(60),
                "the helper never ran"
            );
            std::thread::sleep(Duration::from_millis(50));
        }
        stop.now().expect("asks");
        let ended = result
            .recv_timeout(super::GRACE + Duration::from_secs(10))
            .expect("the run ends though the helper ignores ctrl-c");
        assert!(ended.is_err(), "a stopped push fails: {ended:?}");
    }
}
