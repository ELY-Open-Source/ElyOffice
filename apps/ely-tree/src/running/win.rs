//! Stopping Git on Windows, as Git for Windows does.

use std::{
    collections::{HashMap, HashSet},
    ffi::c_void,
    io,
    os::windows::{
        io::{AsRawHandle as _, FromRawHandle as _, OwnedHandle},
        process::CommandExt as _,
    },
    process::{Child, Command},
    sync::{Arc, OnceLock},
    time::{Duration, Instant},
};

use windows_sys::{
    Win32::{
        Foundation::{
            ERROR_INVALID_PARAMETER, ERROR_MORE_DATA, HANDLE, INVALID_HANDLE_VALUE, STILL_ACTIVE,
        },
        System::{
            Console::SetConsoleCtrlHandler,
            Diagnostics::ToolHelp::{
                CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First,
                Thread32Next,
            },
            JobObjects::{
                AssignProcessToJobObject, CreateJobObjectW, IsProcessInJob,
                JobObjectBasicProcessIdList, QueryInformationJobObject, TerminateJobObject,
            },
            LibraryLoader::{GetModuleHandleW, GetProcAddress},
            Threading::{
                CREATE_NO_WINDOW, CREATE_SUSPENDED, CreateRemoteThread, GetCurrentProcess,
                GetExitCodeProcess, IsWow64Process, OpenProcess, OpenThread, PROCESS_CREATE_THREAD,
                PROCESS_QUERY_INFORMATION, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE,
                PROCESS_VM_OPERATION, PROCESS_VM_READ, PROCESS_VM_WRITE,
                QueryFullProcessImageNameW, ResumeThread, THREAD_SUSPEND_RESUME,
            },
        },
    },
    core::BOOL,
};

/// Git for Windows waits this long, then ends the tree.
const GRACE: Duration = Duration::from_secs(10);

/// An ended tree is gone well within this.
const LAST: Duration = Duration::from_secs(2);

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

fn owned(handle: HANDLE) -> io::Result<OwnedHandle> {
    if handle.is_null() || handle == INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: a fresh handle nothing else owns.
    Ok(unsafe { OwnedHandle::from_raw_handle(handle) })
}

/// Git and all it starts; closing it ends none.
pub struct Job(OwnedHandle);

/// Starts suspended, joins a job, then runs.
pub fn start(command: &mut Command) -> io::Result<(Child, Job)> {
    hear()?;
    // SAFETY: no name, default security.
    let job = Job(owned(unsafe {
        CreateJobObjectW(std::ptr::null(), std::ptr::null())
    })?);
    command.creation_flags(CREATE_NO_WINDOW | CREATE_SUSPENDED);
    let mut child = command.spawn()?;
    match job.admit(&child).and_then(|()| resume(&child)) {
        Ok(()) => Ok((child, job)),
        Err(error) => {
            child.kill()?;
            child.wait()?;
            Err(error)
        }
    }
}

/// Runs a process started suspended: it has one thread.
fn resume(child: &Child) -> io::Result<()> {
    let thread = owned(unsafe { OpenThread(THREAD_SUSPEND_RESUME, 0, first_thread(child.id())?) })?;
    // SAFETY: the thread handle is open.
    match unsafe { ResumeThread(thread.as_raw_handle()) } {
        u32::MAX => Err(io::Error::last_os_error()),
        _ => Ok(()),
    }
}

fn first_thread(pid: u32) -> io::Result<u32> {
    // SAFETY: a snapshot of all threads.
    let snapshot = owned(unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0) })?;
    let mut entry = THREADENTRY32 {
        dwSize: size_of::<THREADENTRY32>() as u32,
        ..Default::default()
    };
    // SAFETY: the entry outlives each call.
    let mut more = unsafe { Thread32First(snapshot.as_raw_handle(), &mut entry) };
    while more != 0 {
        if entry.th32OwnerProcessID == pid {
            return Ok(entry.th32ThreadID);
        }
        more = unsafe { Thread32Next(snapshot.as_raw_handle(), &mut entry) };
    }
    Err(io::Error::other(format!("no thread of process {pid}")))
}

impl Job {
    fn admit(&self, child: &Child) -> io::Result<()> {
        // SAFETY: both handles are open.
        checked(unsafe { AssignProcessToJobObject(self.0.as_raw_handle(), child.as_raw_handle()) })
    }

    /// The ids of those running in it.
    pub fn members(&self) -> io::Result<Vec<u32>> {
        let mut room = 64;
        loop {
            // Two counts, one word in all, then the ids.
            let mut list = vec![0usize; room + 1];
            let bytes = (list.len() * size_of::<usize>()) as u32;
            // SAFETY: `bytes` is the list's size.
            let read = checked(unsafe {
                QueryInformationJobObject(
                    self.0.as_raw_handle(),
                    JobObjectBasicProcessIdList,
                    list.as_mut_ptr().cast(),
                    bytes,
                    std::ptr::null_mut(),
                )
            });
            match read {
                Ok(()) => {
                    let listed = list[0] >> 32;
                    return Ok(list[1..=listed].iter().map(|&id| id as u32).collect());
                }
                Err(error) if error.raw_os_error() == Some(ERROR_MORE_DATA as i32) => room *= 2,
                Err(error) => return Err(error),
            }
        }
    }

    /// Whether `process` is in it; ids are reused.
    fn holds(&self, process: &OwnedHandle) -> io::Result<bool> {
        let mut inside = 0;
        // SAFETY: both handles are open.
        checked(unsafe {
            IsProcessInJob(process.as_raw_handle(), self.0.as_raw_handle(), &mut inside)
        })?;
        Ok(inside != 0)
    }

    fn end(&self) -> io::Result<()> {
        // SAFETY: the job handle is open.
        checked(unsafe { TerminateJobObject(self.0.as_raw_handle(), 130) })
    }
}

/// How a process is opened; tests refuse some.
type Open = fn(u32) -> io::Result<OwnedHandle>;

/// What a process is; tests say it of any.
type Is = fn(&OwnedHandle) -> bool;

/// One stop of a job, and whom it saw to.
pub struct Hunt {
    job: Arc<Job>,
    /// Git itself, or the launcher that waits for it.
    git: u32,
    routine: Routine,
    pub(super) open: Open,
    pub(super) host: Is,
    ending: Is,
    /// Held open, so that no id here is another's.
    seen: HashMap<u32, OwnedHandle>,
    refused: HashSet<u32>,
}

impl Hunt {
    /// `git` is the first process of `job`, held open.
    pub fn new(job: Arc<Job>, git: u32) -> io::Result<Self> {
        Ok(Hunt {
            job,
            git,
            routine: ctrl_routine()?,
            open,
            host,
            ending,
            seen: HashMap::new(),
            refused: HashSet::new(),
        })
    }

    /// Ctrl+C to those not seen; whether Git itself took it.
    pub fn look(&mut self) -> io::Result<bool> {
        let (mut left, mut took) = (None, false);
        // All are opened first: an exit frees its number.
        let new: Vec<_> = self
            .job
            .members()?
            .into_iter()
            .filter(|pid| !self.seen.contains_key(pid))
            .map(|pid| (pid, (self.open)(pid)))
            .collect();
        for (pid, process) in new {
            let told = match process {
                Err(error) if error.raw_os_error() == Some(ERROR_INVALID_PARAMETER as i32) => {
                    log::info!("tree: git's {pid} had ended");
                    continue;
                }
                process => process.and_then(|process| self.tell(pid, process)),
            };
            match told {
                Ok(told) => took |= told && pid == self.git,
                Err(error) => {
                    // Tried again at each look, logged once.
                    if self.refused.insert(pid) {
                        log::error!("tree: git's {pid} took no ctrl-c: {error}");
                    }
                    left = left.or(Some(error));
                }
            }
        }
        left.map_or(Ok(took), Err)
    }

    /// Whether this one took a Ctrl+C.
    fn tell(&mut self, pid: u32, process: OwnedHandle) -> io::Result<bool> {
        if !self.job.holds(&process)? {
            log::info!("tree: git's {pid} had ended; its number is another's");
            return Ok(false);
        }
        // Its console host is no Git.
        let told = match (self.host)(&process) {
            true => false,
            false => match interrupt(&process, self.routine) {
                Ok(()) => true,
                // An exiting Git takes no Ctrl+C; its helpers still do.
                Err(error) if (self.ending)(&process) => {
                    log::info!("tree: git's {pid} was ending: {error}");
                    false
                }
                Err(error) => return Err(error),
            },
        };
        log::info!("tree: git's {pid} seen, told to stop: {told}");
        self.seen.insert(pid, process);
        Ok(told)
    }

    /// Looks on until none is left; the grace ends them.
    pub fn finish(mut self, doubt: impl Fn()) {
        let began = Instant::now();
        let mut ended = false;
        loop {
            match self.job.members() {
                Ok(left) if left.is_empty() => return,
                Ok(_) => {}
                Err(error) => {
                    log::error!("tree: git's processes unread: {error}");
                    doubt();
                }
            }
            if !ended && began.elapsed() >= GRACE {
                log::warn!("tree: git still runs after ctrl-c; ending it");
                // All at once: none can start another meanwhile.
                if let Err(error) = self.job.end() {
                    log::error!("tree: git did not end: {error}");
                }
                ended = true;
            }
            if began.elapsed() >= GRACE + LAST {
                log::error!("tree: git runs on though ended");
                return doubt();
            }
            if !ended && self.look().is_err() {
                doubt();
            }
            std::thread::sleep(PAUSE);
        }
    }
}

fn host(process: &OwnedHandle) -> bool {
    let (mut name, mut len) = ([0u16; 1024], 1024);
    // SAFETY: `len` is the buffer's length.
    let read = checked(unsafe {
        QueryFullProcessImageNameW(process.as_raw_handle(), 0, name.as_mut_ptr(), &mut len)
    });
    let name = String::from_utf16_lossy(&name[..len as usize]);
    read.is_ok() && name.to_ascii_lowercase().ends_with(r"\conhost.exe")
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
    use std::{
        path::{Path, PathBuf},
        process::{Child, Command, Stdio},
        sync::{
            Arc,
            atomic::{AtomicBool, AtomicU32, Ordering},
        },
        time::{Duration, Instant},
    };

    use super::{Hunt, Job};
    use crate::{
        running::{Asked, Running},
        tests::{committed, git, sh},
    };

    /// Run by the tests below as a helper.
    #[test]
    #[ignore = "a helper process"]
    fn deaf() {
        let Some(marker) = std::env::var_os("ELY_DEAF") else {
            return;
        };
        super::checked(unsafe { super::SetConsoleCtrlHandler(None, 1) }).expect("deaf");
        std::fs::write(marker, "").expect("marks");
        // Outlives the test, which ends this process.
        std::thread::sleep(Duration::from_secs(60));
    }

    /// Hears Ctrl+C, and goes on.
    unsafe extern "system" fn goes_on(_: u32) -> super::BOOL {
        1
    }

    /// Run by the tests below: starts helpers once told.
    #[test]
    #[ignore = "a helper process"]
    fn late() {
        let Some(dir) = std::env::var_os("ELY_LATE").map(PathBuf::from) else {
            return;
        };
        super::checked(unsafe { super::SetConsoleCtrlHandler(Some(goes_on), 1) }).expect("hears");
        std::fs::write(dir.join("ready"), "").expect("marks");
        wait(|| dir.join("go").exists());
        let helper = std::env::var_os("ELY_LATE_HELPER").expect("a helper");
        loop {
            // Told while it is being made, its start is refused.
            match pinging(Path::new(&helper)).spawn() {
                Ok(mut ping) => drop(ping.wait().expect("its helper ends")),
                Err(error) => assert_eq!(error.raw_os_error(), Some(5), "{error}"),
            }
            if std::env::var_os("ELY_LATE_ON").is_none() {
                return;
            }
        }
    }

    fn wait(done: impl Fn() -> bool) {
        let start = Instant::now();
        while !done() {
            assert!(start.elapsed() < Duration::from_secs(60), "never came");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// A ping that waits until it is ended.
    fn pinging(ping: &Path) -> Command {
        let mut command = Command::new(ping);
        command.args(["-n", "60", "127.0.0.1"]);
        command.stdout(Stdio::null());
        command
    }

    /// A 32-bit process takes no thread of ours.
    fn thirty_two_bit() -> PathBuf {
        let windows = std::env::var_os("SystemRoot").expect("Windows");
        Path::new(&windows).join("SysWOW64/ping.exe")
    }

    /// All in one job: Git first, then its helpers.
    fn in_a_job<const N: usize>(pings: [&Path; N]) -> ([Child; N], Hunt) {
        let mut job = None;
        let children = pings.map(|ping| match &job {
            None => {
                let (child, made) = super::start(&mut pinging(ping)).expect("starts");
                job = Some(made);
                child
            }
            Some(job) => {
                let child = pinging(ping).spawn().expect("starts");
                Job::admit(job, &child).expect("joins");
                child
            }
        });
        let job = Arc::new(job.expect("one at least"));
        let hunt = Hunt::new(job, children[0].id()).expect("a hunt");
        (children, hunt)
    }

    /// Looks on apart; true once it cannot vouch for all.
    fn finish(hunt: Hunt) -> (std::thread::JoinHandle<()>, Arc<AtomicBool>) {
        let doubted = Arc::new(AtomicBool::new(false));
        let doubt = Arc::clone(&doubted);
        let end = std::thread::spawn(move || hunt.finish(|| doubt.store(true, Ordering::SeqCst)));
        (end, doubted)
    }

    /// Long before the ten seconds: by Ctrl+C.
    fn ends_by_ctrl_c(child: &mut Child, since: Instant) {
        let status = child.wait().expect("it ends");
        let took = since.elapsed();
        assert!(!status.success(), "{status}");
        assert!(took < Duration::from_secs(8), "{took:?}");
    }

    /// At the ten seconds: by an end.
    fn ends_after_the_grace(child: &mut Child, since: Instant) {
        child.wait().expect("ended");
        let took = since.elapsed().as_secs();
        assert!((10..15).contains(&took), "{took} s");
    }

    #[test]
    fn one_that_ends_before_its_ctrl_c_spares_no_other() {
        let ping = Path::new("ping");
        let ([mut first, mut second], mut hunt) = in_a_job([ping, ping]);
        first.kill().expect("ends");
        first.wait().expect("ended");
        let since = Instant::now();
        hunt.look().expect("an ended process is no failure");
        ends_by_ctrl_c(&mut second, since);
        let (end, doubted) = finish(hunt);
        end.join().expect("ends");
        assert!(!doubted.load(Ordering::SeqCst), "all are gone");
    }

    #[test]
    fn one_that_cannot_be_opened_is_told_and_spares_no_other() {
        static SHUT: AtomicU32 = AtomicU32::new(0);
        let ping = Path::new("ping");
        let ([mut first, mut shut, mut last], mut hunt) = in_a_job([ping, ping, ping]);
        SHUT.store(shut.id(), Ordering::SeqCst);
        let since = Instant::now();
        hunt.open = |pid| match pid == SHUT.load(Ordering::SeqCst) {
            true => Err(std::io::Error::from_raw_os_error(5)),
            false => super::open(pid),
        };
        let error = hunt.look().expect_err("one was not told");
        assert_eq!(error.raw_os_error(), Some(5));
        let (end, doubted) = finish(hunt);
        ends_by_ctrl_c(&mut first, since);
        ends_by_ctrl_c(&mut last, since);
        ends_after_the_grace(&mut shut, since);
        end.join().expect("ends");
        assert!(doubted.load(Ordering::SeqCst));
    }

    #[test]
    fn one_that_takes_no_ctrl_c_is_told_and_ended_after_the_grace() {
        let ([mut deaf, mut other], mut hunt) = in_a_job([&thirty_two_bit(), Path::new("ping")]);
        let since = Instant::now();
        let error = hunt.look().expect_err("one took no ctrl-c");
        assert!(error.to_string().contains("architecture"), "{error}");
        let (end, doubted) = finish(hunt);
        ends_by_ctrl_c(&mut other, since);
        ends_after_the_grace(&mut deaf, since);
        end.join().expect("ends");
        assert!(doubted.load(Ordering::SeqCst));
    }

    #[test]
    fn a_console_host_is_no_git_that_was_told() {
        let ([mut host], mut hunt) = in_a_job([Path::new("ping")]);
        hunt.host = |_| true;
        assert!(!hunt.look().expect("passed over"), "no Git was told");
        // Time enough for a Ctrl+C to end it.
        std::thread::sleep(Duration::from_secs(1));
        assert!(host.try_wait().expect("reads").is_none(), "untouched");
        host.kill().expect("ends");
        host.wait().expect("ended");
    }

    #[test]
    fn a_git_that_was_ending_was_not_told() {
        let ([mut git], mut hunt) = in_a_job([&thirty_two_bit()]);
        hunt.ending = |_| true;
        assert!(!hunt.look().expect("passed over"), "it took no ctrl-c");
        git.kill().expect("ends");
        git.wait().expect("ended");
    }

    #[test]
    fn a_helper_that_was_told_does_not_speak_for_git() {
        let ping = Path::new("ping");
        let ([mut git, mut helper], mut hunt) = in_a_job([ping, ping]);
        git.kill().expect("ends");
        git.wait().expect("ended");
        let since = Instant::now();
        assert!(!hunt.look().expect("told"), "Git had ended by itself");
        ends_by_ctrl_c(&mut helper, since);
    }

    #[test]
    fn a_process_outside_the_job_is_never_told() {
        let ping = Path::new("ping");
        let ([mut ours], mut hunt) = in_a_job([ping]);
        let mut other = pinging(ping).spawn().expect("starts");
        // As if its number had been one of Git's.
        let process = super::open(other.id()).expect("opens");
        assert!(!hunt.tell(other.id(), process).expect("passed over"));
        assert!(hunt.seen.is_empty());
        // Time enough for a Ctrl+C to end it.
        std::thread::sleep(Duration::from_secs(1));
        assert!(other.try_wait().expect("reads").is_none(), "untouched");
        for child in [&mut ours, &mut other] {
            child.kill().expect("ends");
            child.wait().expect("ended");
        }
    }

    /// Stops a Git that starts `helper` once told.
    fn stopped_late(helper: &Path, on: bool) -> (std::process::ExitStatus, Duration, bool, bool) {
        let dir = tempfile::tempdir().expect("a temp dir");
        let mut command = Command::new(std::env::current_exe().expect("this test"));
        command
            .args(["--exact", "running::win::tests::late", "--ignored"])
            .env("ELY_LATE", dir.path())
            .env("ELY_LATE_HELPER", helper)
            .stdout(Stdio::null());
        if on {
            command.env("ELY_LATE_ON", "1");
        }
        let (mut git, job) = super::start(&mut command).expect("starts");
        let job = Arc::new(job);
        wait(|| dir.path().join("ready").exists());
        let since = Instant::now();
        let mut hunt = Hunt::new(Arc::clone(&job), git.id()).expect("a hunt");
        hunt.look().expect("told");
        let (end, doubted) = finish(hunt);
        std::fs::write(dir.path().join("go"), "").expect("marks");
        let status = git.wait().expect("it ends");
        let took = since.elapsed();
        end.join().expect("ends");
        let none = job.members().expect("reads").is_empty();
        (status, took, doubted.load(Ordering::SeqCst), none)
    }

    #[test]
    fn a_helper_started_after_the_stop_is_stopped_too() {
        let (status, took, doubted, none) = stopped_late(Path::new("ping"), false);
        assert!(status.success(), "its helper's end let it go on: {status}");
        assert!(took < Duration::from_secs(8), "{took:?}");
        assert!(none && !doubted);
    }

    #[test]
    fn a_later_helper_that_takes_no_ctrl_c_is_not_vouched_for() {
        let (_, took, doubted, none) = stopped_late(&thirty_two_bit(), false);
        assert!((10..15).contains(&took.as_secs()), "{took:?}");
        assert!(none && doubted, "ended, though it may have done its work");
    }

    #[test]
    fn helpers_started_without_end_are_ended_at_once() {
        let (status, took, _, none) = stopped_late(Path::new("ping"), true);
        assert!((10..15).contains(&took.as_secs()), "{took:?}, {status}");
        assert!(none, "none is left");
    }

    /// Run by the test below: leaves `deaf` without its pipes.
    #[test]
    #[ignore = "a helper process"]
    fn leaves_one() {
        use windows_sys::Win32::{
            Foundation::{HANDLE_FLAG_INHERIT, SetHandleInformation},
            System::Console::{GetStdHandle, STD_ERROR_HANDLE, STD_OUTPUT_HANDLE},
        };
        if std::env::var_os("ELY_DEAF").is_none() {
            return;
        }
        for of in [STD_OUTPUT_HANDLE, STD_ERROR_HANDLE] {
            super::checked(unsafe {
                SetHandleInformation(GetStdHandle(of), HANDLE_FLAG_INHERIT, 0)
            })
            .expect("kept to itself");
        }
        let mut deaf = Command::new(std::env::current_exe().expect("this test"))
            .args(["--exact", "running::win::tests::deaf", "--ignored"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("starts");
        if let Some(marker) = std::env::var_os("ELY_GOES") {
            wait(|| Path::new(&marker).exists());
            std::process::exit(0);
        }
        deaf.wait().expect("it outlives this process");
    }

    #[test]
    fn a_helper_without_git_s_output_holds_the_end_of_a_stop() {
        let dir = tempfile::tempdir().expect("a temp dir");
        let marker = dir.path().join("deaf");
        let mut command = Command::new(std::env::current_exe().expect("this test"));
        command
            .args(["--exact", "running::win::tests::leaves_one", "--ignored"])
            .env("ELY_DEAF", &marker)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let running = Running::launch("test".into(), &mut command).expect("starts");
        let stop = running.stop();
        let reader = std::thread::spawn(move || running.follow(|_| {}));
        wait(|| marker.exists());
        let since = Instant::now();
        assert_eq!(stop.ask(), Asked::Told);
        assert!(reader.join().expect("joins").is_err(), "it was stopped");
        let read = since.elapsed();
        assert!(read < Duration::from_secs(8), "its output ended: {read:?}");
        assert_eq!(stop.settled(), Asked::Told, "its helper is gone too");
        let took = since.elapsed().as_secs();
        assert!((10..15).contains(&took), "{took} s");
    }

    #[test]
    fn a_stop_after_the_end_was_taken_claims_nothing() {
        let dir = tempfile::tempdir().expect("a temp dir");
        let marker = dir.path().join("deaf");
        let mut command = Command::new(std::env::current_exe().expect("this test"));
        command
            .args(["--exact", "running::win::tests::leaves_one", "--ignored"])
            .env("ELY_DEAF", &marker)
            .env("ELY_GOES", &marker)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let running = Running::launch("test".into(), &mut command).expect("starts");
        let (stop, job) = (running.stop(), Arc::clone(&running.run.job));
        running.follow(|_| {}).expect("it ends well");
        assert_eq!(stop.settled(), Asked::No);
        assert!(
            !job.members().expect("reads").is_empty(),
            "its helper runs on"
        );
        assert_eq!(stop.ask(), Asked::No, "its end was taken");
        job.end().expect("ends");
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
        assert_eq!(stop.ask(), Asked::Told);
        let ended = result
            .recv_timeout(super::GRACE + Duration::from_secs(10))
            .expect("the run ends though the helper ignores ctrl-c");
        assert!(ended.is_err(), "a stopped push fails: {ended:?}");
    }
}
