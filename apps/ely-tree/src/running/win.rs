//! Stopping Git on Windows, as Git for Windows does.

use std::{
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

use super::lineage::{Listed, descendants};

/// Git for Windows waits this long, then ends the tree.
const GRACE: Duration = Duration::from_secs(10);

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
struct Held {
    pid: u32,
    process: io::Result<OwnedHandle>,
    host: bool,
}

/// Stops Git, born at `born`; an error: one may remain.
pub fn stop(root: u32, born: u64) -> io::Result<()> {
    // All are opened first: an exit frees its number.
    let all = tree(root, born)?
        .into_iter()
        .map(|(pid, host)| Held {
            pid,
            process: open(pid),
            host,
        })
        .collect();
    ask(root, all)
}

/// Ctrl+C to each, then an end to those still there.
fn ask(root: u32, all: Vec<Held>) -> io::Result<()> {
    let routine = ctrl_routine()?;
    let (mut held, mut asked, mut left) = (Vec::new(), 0, None);
    for Held { pid, process, host } in all {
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
            match interrupt(&process, routine) {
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
        held.push(process);
    }
    log::info!("tree: git {root}: {asked} took ctrl-c, {} held", held.len());
    std::thread::spawn(move || end_after_grace(root, held));
    left.map_or(Ok(()), Err)
}

/// An exit code is set before the process is gone.
fn ending(process: &OwnedHandle) -> bool {
    let mut code = 0;
    let read = checked(unsafe { GetExitCodeProcess(process.as_raw_handle(), &mut code) });
    read.is_ok() && code != STILL_ACTIVE as u32
}

/// Git's exit can hang behind a blocked read.
fn end_after_grace(root: u32, held: Vec<OwnedHandle>) {
    let deadline = Instant::now() + GRACE;
    // A helper can outlive Git and hold its pipes.
    let ended = held.iter().all(|process| {
        let left = deadline
            .saturating_duration_since(Instant::now())
            .as_millis();
        let left = u32::try_from(left).unwrap_or(u32::MAX);
        let waited = unsafe { WaitForSingleObject(process.as_raw_handle(), left) };
        waited == WAIT_OBJECT_0
    });
    if ended {
        return;
    }
    log::warn!("tree: git {root}'s tree still runs after ctrl-c; ending it");
    for process in held.iter().rev() {
        let handle = process.as_raw_handle();
        if unsafe { WaitForSingleObject(handle, 0) } == WAIT_OBJECT_0 {
            continue;
        }
        if let Err(error) = checked(unsafe { TerminateProcess(handle, 130) }) {
            log::error!("tree: git {root} did not end: {error}");
        }
    }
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

/// `root` and what it started; true marks a console host.
fn tree(root: u32, born: u64) -> io::Result<Vec<(u32, bool)>> {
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
            created: created(pid),
            host: name.eq_ignore_ascii_case("conhost.exe"),
        });
        more = unsafe { Process32NextW(snapshot.as_raw_handle(), &mut entry) };
    }
    let last = io::Error::last_os_error();
    if last.raw_os_error() != Some(ERROR_NO_MORE_FILES as i32) {
        return Err(last);
    }
    let (found, unread) = descendants(root, born, &all);
    for pid in unread {
        log::warn!("tree: git {root}'s {pid} left out: a start time was unread");
    }
    Ok(found)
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

    /// `child`, held as `stop` holds Git's processes.
    fn held(
        child: &std::process::Child,
        process: std::io::Result<super::OwnedHandle>,
    ) -> super::Held {
        super::Held {
            pid: child.id(),
            process,
            host: false,
        }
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
        let all = [&first, &second].map(|child| held(child, super::open(child.id())));
        // Between the look and the Ctrl+C, as a helper may.
        first.kill().expect("ends");
        first.wait().expect("ended");
        let since = Instant::now();
        super::ask(0, all.into()).expect("an ended process is no failure");
        ends_by_ctrl_c(&mut second, since);
    }

    #[test]
    fn one_that_cannot_be_opened_is_told_and_spares_no_other() {
        let (mut first, mut shut, mut last) = (waiting(), waiting(), waiting());
        let refused = std::io::Error::from_raw_os_error(5);
        let all = vec![
            held(&first, super::open(first.id())),
            held(&shut, Err(refused)),
            held(&last, super::open(last.id())),
        ];
        let since = Instant::now();
        let error = super::ask(0, all).expect_err("one was not stopped");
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
        let all = [&deaf, &other].map(|child| held(child, super::open(child.id())));
        let since = Instant::now();
        let error = super::ask(0, all.into()).expect_err("one took no ctrl-c");
        assert!(error.to_string().contains("architecture"), "{error}");
        ends_by_ctrl_c(&mut other, since);
        deaf.wait().expect("ended");
        let took = since.elapsed().as_secs();
        assert!((10..15).contains(&took), "{took} s");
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
