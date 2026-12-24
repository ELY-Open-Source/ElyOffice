//! Each start stage's time and the OS's read counters (R20.74).

use std::{
    io,
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

/// The OS's counters for this process, since it began.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Usage {
    /// Faults that read the disk; on Windows, every fault.
    faults: u64,
    /// Storage blocks on Unix; on Windows, every byte read.
    input: u64,
}

#[cfg(unix)]
const SAID: (&str, &str) = ("page-ins", "block reads");
#[cfg(windows)]
const SAID: (&str, &str) = ("page faults, soft and hard", "bytes read");

/// A moment and the counters then, if readable.
pub(super) struct Mark {
    at: Instant,
    usage: Option<Usage>,
    /// Every thread's time on a processor.
    cpu: Option<Duration>,
}

impl Mark {
    pub(super) fn now() -> Self {
        let usage = usage()
            .map_err(|error| log::warn!("lok-worker: counters unread: {error}"))
            .ok();
        let cpu = cpu()
            .map_err(|error| log::warn!("lok-worker: processor time unread: {error}"))
            .ok();
        Self {
            at: Instant::now(),
            usage,
            cpu,
        }
    }
}

/// The start's last stage; none once the self-check painted.
static LAST: Mutex<Option<Mark>> = Mutex::new(None);
static FIRST_DOCUMENT: AtomicBool = AtomicBool::new(true);

/// The worker began; stages count from here.
pub(super) fn begin() {
    match LAST.lock() {
        Ok(mut held) => *held = Some(Mark::now()),
        Err(_) => log::warn!("lok-worker: start stages not logged: a panic held them"),
    }
}

/// Logs `name`'s share of the start; `last` ends it.
pub(super) fn step(name: &str, last: bool) {
    let Ok(mut held) = LAST.lock() else {
        return log::warn!("lok-worker: start {name} not logged: a panic held the stages");
    };
    let Some(before) = held.take() else {
        return;
    };
    let after = Mark::now();
    log::info!("{}", line(name, &before, &after));
    if !last {
        *held = Some(after);
    }
}

/// Logs the first document's load, from `began`.
pub(super) fn first_document(began: &Mark) {
    if FIRST_DOCUMENT.swap(false, Ordering::Relaxed) {
        log::info!("{}", line("first document loaded", began, &Mark::now()));
    }
}

/// A save this long says what it spent (R30.68).
const SLOW: Duration = Duration::from_secs(1);

/// Logs a slow save, done or stopped, from `began`.
pub(super) fn saved(began: &Mark) {
    if let Some(said) = slow(began, &Mark::now()) {
        log::info!("{said}");
    }
}

/// Little processor time in a long save hints it waited.
fn slow(before: &Mark, after: &Mark) -> Option<String> {
    let took = after.at.duration_since(before.at);
    let cpu = match (before.cpu, after.cpu) {
        (Some(b), Some(a)) => a.saturating_sub(b).as_millis().to_string(),
        _ => "unread".to_string(),
    };
    (took >= SLOW).then(|| {
        format!(
            "lok-worker: a save took {} ms, processor ms {cpu}, {}",
            took.as_millis(),
            counted(before, after)
        )
    })
}

fn line(name: &str, before: &Mark, after: &Mark) -> String {
    let ms = after.at.duration_since(before.at).as_millis();
    format!(
        "lok-worker: start {name} in {ms} ms, {}",
        counted(before, after)
    )
}

/// The faults and reads between two moments.
fn counted(before: &Mark, after: &Mark) -> String {
    match (before.usage, after.usage) {
        (Some(b), Some(a)) => {
            match (a.faults.checked_sub(b.faults), a.input.checked_sub(b.input)) {
                (Some(faults), Some(input)) => format!("{faults} {}, {input} {}", SAID.0, SAID.1),
                _ => "counters went back".to_string(),
            }
        }
        _ => "counters unread".to_string(),
    }
}

#[cfg(unix)]
fn rusage() -> io::Result<libc::rusage> {
    let mut ru = std::mem::MaybeUninit::<libc::rusage>::zeroed();
    // SAFETY: a zeroed rusage the call fills.
    if unsafe { libc::getrusage(libc::RUSAGE_SELF, ru.as_mut_ptr()) } != 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: getrusage succeeded and filled it.
    Ok(unsafe { ru.assume_init() })
}

#[cfg(unix)]
fn usage() -> io::Result<Usage> {
    let ru = rusage()?;
    Ok(Usage {
        faults: ru.ru_majflt as u64,
        input: ru.ru_inblock as u64,
    })
}

#[cfg(unix)]
fn cpu() -> io::Result<Duration> {
    let ru = rusage()?;
    let time = |at: libc::timeval| {
        Duration::from_secs(at.tv_sec as u64) + Duration::from_micros(at.tv_usec as u64)
    };
    Ok(time(ru.ru_utime) + time(ru.ru_stime))
}

#[cfg(windows)]
fn usage() -> io::Result<Usage> {
    use windows_sys::Win32::System::{
        ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS},
        Threading::{GetCurrentProcess, GetProcessIoCounters, IO_COUNTERS},
    };
    let mut memory = PROCESS_MEMORY_COUNTERS {
        cb: size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
        ..unsafe { std::mem::zeroed() }
    };
    let mut io_counters: IO_COUNTERS = unsafe { std::mem::zeroed() };
    // SAFETY: this process's pseudo-handle, structs of the sizes given.
    unsafe {
        if K32GetProcessMemoryInfo(GetCurrentProcess(), &mut memory, memory.cb) == 0 {
            return Err(io::Error::last_os_error());
        }
        if GetProcessIoCounters(GetCurrentProcess(), &mut io_counters) == 0 {
            return Err(io::Error::last_os_error());
        }
    }
    Ok(Usage {
        faults: u64::from(memory.PageFaultCount),
        input: io_counters.ReadTransferCount,
    })
}

#[cfg(windows)]
fn cpu() -> io::Result<Duration> {
    use windows_sys::Win32::{
        Foundation::FILETIME,
        System::Threading::{GetCurrentProcess, GetProcessTimes},
    };
    let [mut made, mut ended, mut kernel, mut user] = [FILETIME::default(); 4];
    // SAFETY: this process's pseudo-handle and four structs to fill.
    let read = unsafe {
        GetProcessTimes(
            GetCurrentProcess(),
            &mut made,
            &mut ended,
            &mut kernel,
            &mut user,
        )
    };
    if read == 0 {
        return Err(io::Error::last_os_error());
    }
    // Windows counts these in 100 ns.
    let time = |at: FILETIME| {
        let ticks = u64::from(at.dwHighDateTime) << 32 | u64::from(at.dwLowDateTime);
        Duration::from_micros(ticks / 10)
    };
    Ok(time(kernel) + time(user))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(faults: u64, input: u64) -> Mark {
        Mark {
            at: Instant::now(),
            usage: Some(Usage { faults, input }),
            cpu: Some(Duration::ZERO),
        }
    }

    #[test]
    fn a_stage_says_what_it_added() {
        let said = line("kernel hooked", &at(10, 100), &at(15, 160));
        assert!(
            said.starts_with("lok-worker: start kernel hooked in "),
            "{said}"
        );
        assert!(
            said.ends_with(&format!("ms, 5 {}, 60 {}", SAID.0, SAID.1)),
            "{said}"
        );
    }

    #[test]
    fn unread_or_falling_counters_say_so() {
        let unread = Mark {
            at: Instant::now(),
            usage: None,
            cpu: None,
        };
        assert!(line("x", &unread, &at(1, 1)).ends_with("counters unread"));
        assert!(line("x", &at(5, 5), &at(4, 6)).ends_with("counters went back"));
    }

    #[test]
    fn only_a_slow_save_says_what_it_spent() {
        let before = at(10, 100);
        let mut after = at(15, 160);
        after.at = before.at + Duration::from_millis(999);
        assert_eq!(slow(&before, &after), None);
        after.at = before.at + Duration::from_millis(2500);
        after.cpu = Some(Duration::from_millis(40));
        let said = slow(&before, &after).expect("slow");
        assert!(
            said.starts_with("lok-worker: a save took 2500 ms, processor ms 40, 5 "),
            "{said}"
        );
        // One unread leaves the other.
        after.cpu = None;
        let said = slow(&before, &after).expect("slow");
        assert!(said.contains("processor ms unread, 5 "), "{said}");
    }

    #[test]
    fn this_process_s_counters_read() {
        let first = usage().expect("the counters");
        let spent = cpu().expect("the time");
        let busy = Instant::now();
        while busy.elapsed() < Duration::from_millis(100) {
            std::hint::spin_loop();
        }
        let second = usage().expect("the counters");
        assert!(
            second.faults >= first.faults && second.input >= first.input,
            "{first:?} then {second:?}"
        );
        assert!(cpu().expect("the time") > spent, "a busy loop counts");
    }
}
