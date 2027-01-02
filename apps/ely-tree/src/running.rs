//! A long Git run: progress, and a stop.

use std::{
    io::{self, Read as _},
    path::Path,
    process::{Child, ChildStderr, ChildStdout, Command, ExitStatus, Stdio},
    sync::{
        Arc, Mutex, MutexGuard,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

use futures::channel::oneshot;

use crate::git::Git;

/// Between two looks at a process.
const PAUSE: Duration = Duration::from_millis(10);

/// Git gets ten seconds, then an end.
pub const LONGEST: Duration = Duration::from_secs(13);

#[cfg(windows)]
mod win;

/// Git running; progress comes line by line.
pub struct Running {
    verb: String,
    stdout: Option<ChildStdout>,
    stderr: Option<ChildStderr>,
    run: Arc<Run>,
    doubts: Option<oneshot::Receiver<()>>,
}

/// Git's process, and what its stops came to.
struct Run {
    child: Mutex<Child>,
    /// Its output was read whole, and it was reaped.
    read: AtomicBool,
    asked: AtomicBool,
    /// Taken once a stop can no longer vouch for all.
    sure: Mutex<Option<oneshot::Sender<()>>>,
    #[cfg(windows)]
    job: Arc<win::Job>,
    #[cfg(windows)]
    hunt: Mutex<Option<std::thread::JoinHandle<()>>>,
}

/// Stops a run from another thread.
#[derive(Clone)]
pub struct Stop(Arc<Run>);

/// What came of asking a run to stop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Asked {
    #[default]
    No,
    /// All were told; its failure is then expected.
    Told,
    /// Some may run on; no later stop vouches for them.
    Unsure,
}

impl Git {
    /// Its own session: SSH finds no terminal.
    pub fn start(&self, dir: &Path, args: &[&str]) -> io::Result<Running> {
        let mut command = self.command(dir, args);
        command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let verb = args.first().copied().unwrap_or("").to_string();
        Running::launch(verb, &mut command)
    }
}

impl Running {
    fn launch(verb: String, command: &mut Command) -> io::Result<Running> {
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt as _;
            // SAFETY: setsid is async-signal-safe.
            unsafe {
                command.pre_exec(|| match libc::setsid() {
                    -1 => Err(io::Error::last_os_error()),
                    _ => Ok(()),
                });
            }
        }
        #[cfg(unix)]
        let mut child = command.spawn()?;
        #[cfg(windows)]
        let (mut child, job) = win::start(command)?;
        log::info!("tree: git {verb} started, {}", child.id());
        let (sure, doubts) = oneshot::channel();
        Ok(Running {
            verb,
            stdout: child.stdout.take(),
            stderr: child.stderr.take(),
            run: Arc::new(Run {
                child: Mutex::new(child),
                read: AtomicBool::new(false),
                asked: AtomicBool::new(false),
                sure: Mutex::new(Some(sure)),
                #[cfg(windows)]
                job: Arc::new(job),
                #[cfg(windows)]
                hunt: Mutex::new(None),
            }),
            doubts: Some(doubts),
        })
    }

    /// Heard once a stop can no longer vouch for all.
    pub fn doubts(&mut self) -> Option<oneshot::Receiver<()>> {
        self.doubts.take()
    }
}

/// Lines as shown; one ended by CR is rewritten.
#[derive(Default)]
struct Said {
    lines: Vec<String>,
    rewrite: bool,
}

impl Said {
    /// Ends a line at `byte`; empty CRLF halves end nothing.
    fn end(&mut self, text: String, byte: u8) -> Option<&str> {
        if text.is_empty() {
            self.rewrite &= byte == b'\r';
            return None;
        }
        if self.rewrite {
            self.lines.pop();
        }
        self.rewrite = byte == b'\r';
        self.lines.push(text);
        self.lines.last().map(String::as_str)
    }
}

impl Running {
    pub fn stop(&self) -> Stop {
        Stop(Arc::clone(&self.run))
    }

    /// Reads to the end; failure quotes Git, both streams.
    pub fn follow(mut self, mut seen: impl FnMut(&str)) -> io::Result<String> {
        let mut stdout = self
            .stdout
            .take()
            .ok_or_else(|| io::Error::other("no output"))?;
        let mut stderr = self
            .stderr
            .take()
            .ok_or_else(|| io::Error::other("no progress"))?;
        // Reading apart keeps either pipe from filling.
        let out = std::thread::spawn(move || {
            let mut bytes = Vec::new();
            stdout.read_to_end(&mut bytes).map(|_| bytes)
        });
        let (mut said, mut line, mut buffer) = (Said::default(), Vec::new(), [0u8; 4096]);
        let mut flush = |line: &mut Vec<u8>, said: &mut Said, byte: u8| {
            let text = String::from_utf8_lossy(line).trim().to_string();
            line.clear();
            if let Some(text) = said.end(text, byte) {
                seen(text);
            }
        };
        loop {
            let read = stderr.read(&mut buffer)?;
            // Progress rewrites its line with carriage returns.
            for &byte in &buffer[..read] {
                match byte {
                    b'\r' | b'\n' => flush(&mut line, &mut said, byte),
                    _ => line.push(byte),
                }
            }
            if read == 0 {
                flush(&mut line, &mut said, b'\n');
                break;
            }
        }
        let out = out
            .join()
            .map_err(|_| io::Error::other("the output reader panicked"))??;
        let out = String::from_utf8_lossy(&out).trim().to_string();
        let status = self.run.reap()?;
        let verb = &self.verb;
        if !status.success() {
            log::warn!("tree: git {verb} failed, {status}");
            let all: Vec<String> = [out]
                .into_iter()
                .chain(said.lines)
                .filter(|part| !part.is_empty())
                .collect();
            return Err(io::Error::other(format!(
                "git {verb} ({status}):\n{}",
                all.join("\n")
            )));
        }
        log::info!("tree: git {verb} done");
        Ok(out)
    }
}

/// No holder panics, so none is poisoned.
fn held<T>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
    lock.lock().expect("the run lock")
}

impl Run {
    /// Waits for Git; the lock is never held meanwhile.
    fn reap(&self) -> io::Result<ExitStatus> {
        loop {
            if let Some(status) = held(&self.child).try_wait()? {
                self.read.store(true, Ordering::SeqCst);
                return Ok(status);
            }
            std::thread::sleep(PAUSE);
        }
    }

    fn doubt(&self) {
        // Said once; a closed window no longer listens.
        if let Some(sure) = held(&self.sure).take() {
            let _ = sure.send(());
        }
    }

    fn doubted(&self) -> bool {
        held(&self.sure).is_none()
    }

    /// None is left to tell: its output must end too.
    fn over(&self) -> io::Result<bool> {
        for _ in 0..10 {
            if self.read.load(Ordering::SeqCst) {
                return Ok(false);
            }
            std::thread::sleep(PAUSE);
        }
        Err(io::Error::other("git ended, but its output is still held"))
    }

    /// Whether any of its session is left.
    #[cfg(unix)]
    fn left(&self) -> io::Result<bool> {
        match signal(&held(&self.child), 0) {
            Ok(()) => Ok(true),
            Err(error) if error.raw_os_error() == Some(libc::ESRCH) => Ok(false),
            // macOS refuses while only unreaped ones are left.
            Err(error) if error.raw_os_error() == Some(libc::EPERM) => Ok(true),
            Err(error) => Err(error),
        }
    }

    #[cfg(windows)]
    fn left(&self) -> io::Result<bool> {
        Ok(!self.job.members()?.is_empty())
    }
}

impl Stop {
    /// Asks Git and its helpers to stop; false: none left.
    fn now(&self) -> io::Result<bool> {
        let run = &self.0;
        if !run.left()? {
            return run.over();
        }
        run.asked.store(true, Ordering::SeqCst);
        self.tell().map(|()| true)
    }

    /// SIGTERM to Git's session.
    #[cfg(unix)]
    fn tell(&self) -> io::Result<()> {
        let mut child = held(&self.0.child);
        // Reaped, its number may be another's: nothing is sent.
        if child.try_wait()?.is_some() {
            return Err(io::Error::other("git ended, but a helper runs on"));
        }
        log::info!("tree: git {} asked to stop", child.id());
        signal(&child, libc::SIGTERM)
    }

    /// Ctrl+C to Git and its helpers, as Git for Windows.
    #[cfg(windows)]
    fn tell(&self) -> io::Result<()> {
        let mut hunt = win::Hunt::new(Arc::clone(&self.0.job))?;
        let told = hunt.look();
        let mut hunting = held(&self.0.hunt);
        // One hunt looks on; it ends what is left.
        if hunting.as_ref().is_none_or(|hunt| hunt.is_finished()) {
            let run = Arc::clone(&self.0);
            *hunting = Some(std::thread::spawn(move || hunt.finish(|| run.doubt())));
        }
        told
    }

    /// Waits for a stopped run to be gone; false: unsure.
    pub fn settled(&self) -> bool {
        let run = &self.0;
        if !run.asked.load(Ordering::SeqCst) {
            return true;
        }
        #[cfg(windows)]
        {
            let hunt = held(&run.hunt).take();
            if hunt.is_some_and(|hunt| hunt.join().is_err()) {
                log::error!("tree: the stop panicked");
                run.doubt();
            }
        }
        let deadline = Instant::now() + LONGEST;
        loop {
            match run.left() {
                Ok(false) => return !run.doubted(),
                Ok(true) => {}
                Err(error) => log::error!("tree: git's processes unread: {error}"),
            }
            if cfg!(windows) || Instant::now() >= deadline {
                run.doubt();
                return false;
            }
            std::thread::sleep(PAUSE);
        }
    }

    /// Asks again unless all were told, and notes the outcome.
    pub fn ask(&self, asked: &mut Asked) {
        if *asked == Asked::Told {
            return;
        }
        match self.now() {
            Ok(true) if *asked == Asked::No => *asked = Asked::Told,
            Ok(_) => {}
            Err(error) => {
                log::error!(
                    "tree: git may not all stop: {}",
                    ely_ipc::Worded::logged(&error)
                );
                self.0.doubt();
                *asked = Asked::Unsure;
            }
        }
    }

    /// A stop over any command, started so, for tests.
    #[cfg(all(test, windows))]
    pub fn over(command: &mut Command) -> Stop {
        Running::launch("test".into(), command)
            .expect("starts")
            .stop()
    }

    /// A stop over a child outside its own session.
    #[cfg(all(test, unix))]
    pub fn over(command: &mut Command) -> Stop {
        Stop(Arc::new(Run {
            child: Mutex::new(command.spawn().expect("starts")),
            read: AtomicBool::new(false),
            asked: AtomicBool::new(false),
            sure: Mutex::new(None),
        }))
    }
}

/// Its own session: the group is Git and its helpers.
#[cfg(unix)]
fn signal(child: &Child, signal: i32) -> io::Result<()> {
    let pid = libc::pid_t::try_from(child.id()).map_err(io::Error::other)?;
    // SAFETY: a plain system call.
    match unsafe { libc::kill(-pid, signal) } {
        0 => Ok(()),
        _ => Err(io::Error::last_os_error()),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn only_a_line_ended_by_return_is_rewritten() {
        let mut said = super::Said::default();
        for (text, byte) in [
            ("Receiving objects: 1%", b'\r'),
            ("Receiving objects: 100%", b'\n'),
            ("remote: POLICY_A required", b'\r'),
            ("", b'\n'),
            ("remote: POLICY_B required", b'\n'),
        ] {
            said.end(text.to_string(), byte);
        }
        assert_eq!(
            said.lines,
            [
                "Receiving objects: 100%",
                "remote: POLICY_A required",
                "remote: POLICY_B required"
            ]
        );
    }
}
