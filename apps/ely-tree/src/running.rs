//! A long Git run: progress, and a stop.

use std::{
    io::{self, Read as _},
    panic::{AssertUnwindSafe, catch_unwind},
    path::{Path, PathBuf},
    process::{Child, Command, ExitStatus, Stdio},
    sync::{
        Arc, Condvar, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

use futures::channel::{
    mpsc::{UnboundedReceiver, UnboundedSender, unbounded},
    oneshot,
};

use crate::git::Git;

/// Between two looks at a process.
const PAUSE: Duration = Duration::from_millis(10);

/// Git gets ten seconds, then an end.
pub const LONGEST: Duration = Duration::from_secs(12);

#[cfg(windows)]
mod win;

/// Git running; progress comes line by line.
pub struct Running {
    verb: String,
    stdout: Option<Box<dyn io::Read + Send>>,
    stderr: Option<Box<dyn io::Read + Send>>,
    run: Arc<Run>,
}

/// What a run tells the window, in order.
pub enum News {
    Line(String),
    /// A stop can no longer vouch for all.
    Doubt,
    /// The last of it.
    End(Ended),
}

/// How a run ended.
pub struct Ended {
    pub done: io::Result<()>,
    pub stop: Asked,
    pub left: Left,
}

/// What a failed run left in its repository.
#[derive(Default)]
pub struct Left {
    /// It stopped on a conflict.
    pub conflict: bool,
    /// An index lock in place.
    pub lock: Option<PathBuf>,
}

/// Git's process, and what its stops came to.
struct Run {
    child: Mutex<Child>,
    /// Its output was read whole, and it was reaped.
    read: AtomicBool,
    halt: Mutex<Halt>,
    /// Told each time a watch ends.
    watched: Condvar,
    #[cfg(windows)]
    job: Arc<win::Job>,
    #[cfg(test)]
    act: Mutex<Act>,
}

/// Where a run's stop stands; one lock covers every step.
struct Halt {
    /// Git itself was running, and took the stop.
    told: bool,
    /// Some may run on; no later stop vouches for them.
    unsure: bool,
    /// A watch goes on; the run's end waits for it.
    watching: bool,
    /// The end was taken: a later stop changes nothing.
    sealed: bool,
    /// Who hears of the first doubt.
    news: Option<UnboundedSender<News>>,
}

impl Halt {
    fn shown(&self) -> Asked {
        match (self.unsure, self.told) {
            (true, _) => Asked::Unsure,
            (false, true) => Asked::Told,
            (false, false) => Asked::No,
        }
    }

    fn doubt(&mut self) {
        self.unsure = true;
        // Said once; a closed window no longer listens.
        if let Some(news) = self.news.take() {
            let _ = news.unbounded_send(News::Doubt);
        }
    }
}

/// How a test's stop goes.
#[cfg(test)]
#[derive(Default)]
pub enum Act {
    #[default]
    Real,
    /// None takes it, and it says so.
    Refuse,
    /// None takes it, though it says all did.
    Swallow,
    /// None is found to take it, and none refuses.
    Miss,
    /// This comes between the look and the stop.
    After(Box<dyn FnOnce() + Send>),
}

/// Stops a run from another thread.
#[derive(Clone)]
pub struct Stop(Arc<Run>);

/// What came of asking a run to stop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Asked {
    #[default]
    No,
    /// Git took it; its failure is then expected.
    Told,
    /// Some of Git may run on.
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
        Ok(Running {
            verb,
            stdout: child.stdout.take().map(|pipe| Box::new(pipe) as _),
            stderr: child.stderr.take().map(|pipe| Box::new(pipe) as _),
            run: Arc::new(Run {
                child: Mutex::new(child),
                read: AtomicBool::new(false),
                halt: Mutex::new(Halt {
                    told: false,
                    unsure: false,
                    watching: false,
                    sealed: false,
                    news: None,
                }),
                watched: Condvar::new(),
                #[cfg(windows)]
                job: Arc::new(job),
                #[cfg(test)]
                act: Mutex::default(),
            }),
        })
    }

    /// Reads apart, and drops `here` at the end.
    pub fn report(
        self,
        left: impl FnOnce(&io::Error) -> Left + Send + 'static,
        here: oneshot::Sender<()>,
    ) -> UnboundedReceiver<News> {
        let (news, heard) = unbounded();
        let stop = self.stop();
        held(&self.run.halt).news = Some(news.clone());
        // Git's progress blocks a thread until it ends.
        std::thread::spawn(move || {
            let ended = catch_unwind(AssertUnwindSafe(|| {
                let done = self.follow(|line| {
                    let _ = news.unbounded_send(News::Line(line.to_string()));
                });
                let stop = stop.settled();
                let left = done.as_ref().err().map(left).unwrap_or_default();
                let done = done.map(drop);
                Ended { done, stop, left }
            }));
            let _ = news.unbounded_send(News::End(ended.unwrap_or_else(|_| Ended {
                done: Err(io::Error::other("the run ended without a word")),
                stop: Asked::Unsure,
                left: Left::default(),
            })));
            drop(here);
        });
        heard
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

    /// Reads to Git's end; failure quotes Git, both streams.
    pub fn follow(mut self, seen: impl FnMut(&str)) -> io::Result<String> {
        let read = self.read(seen);
        if let Err(error) = &read {
            self.stop().unheard(error);
        }
        let status = self
            .run
            .reap()
            .inspect_err(|error| self.stop().unheard(error))?;
        let (out, said) = read?;
        let verb = &self.verb;
        if !status.success() {
            log::warn!("tree: git {verb} failed, {status}");
            let all: Vec<String> = [out]
                .into_iter()
                .chain(said)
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

    /// Git's output, and its progress as last shown.
    fn read(&mut self, mut seen: impl FnMut(&str)) -> io::Result<(String, Vec<String>)> {
        let mut stdout = self
            .stdout
            .take()
            .ok_or_else(|| io::Error::other("no output"))?;
        let mut stderr = self
            .stderr
            .take()
            .ok_or_else(|| io::Error::other("no progress"))?;
        // Reading apart keeps either pipe from filling.
        let stop = self.stop();
        let out = std::thread::spawn(move || {
            let mut bytes = Vec::new();
            // Said at once: the other pipe may stay open.
            let read = stdout.read_to_end(&mut bytes);
            read.map(|_| bytes).inspect_err(|error| stop.unheard(error))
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
        Ok((out, said.lines))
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

/// A watch's end, however it comes.
struct Watch(Arc<Run>);

impl Drop for Watch {
    fn drop(&mut self) {
        let mut halt = held(&self.0.halt);
        if std::thread::panicking() {
            halt.doubt();
        }
        halt.watching = false;
        self.0.watched.notify_all();
    }
}

impl Watch {
    fn doubt(&self) {
        held(&self.0.halt).doubt();
    }

    /// Until the run is over, or time is up.
    fn on(self, asked: Instant) {
        while !self.0.over() {
            if asked.elapsed() >= LONGEST {
                log::warn!("tree: a stopped git may run on");
                return self.doubt();
            }
            std::thread::sleep(PAUSE);
        }
    }
}

impl Run {
    /// None is left, and its output was read whole.
    fn over(&self) -> bool {
        match self.left() {
            Ok(left) => !left && self.read.load(Ordering::SeqCst),
            Err(error) => {
                log::error!("tree: git's processes unread: {error}");
                false
            }
        }
    }
}

impl Stop {
    /// Asks what is left to stop; where that stands.
    pub fn ask(&self) -> Asked {
        let run = &self.0;
        // Held throughout: the run's end cannot pass a stop by.
        let mut halt = held(&run.halt);
        if halt.sealed {
            return halt.shown();
        }
        let asked = Instant::now();
        // Noted first: the end waits even while this goes on.
        let watch = !std::mem::replace(&mut halt.watching, true);
        match self.tell(watch, asked) {
            Ok(told) => halt.told |= told,
            Err(error) => {
                log::error!(
                    "tree: git may not all stop: {}",
                    ely_ipc::Worded::logged(&error)
                );
                halt.doubt();
            }
        }
        halt.shown()
    }

    /// Watches apart until the run is over.
    fn watch(&self, asked: Instant) {
        let run = Arc::clone(&self.0);
        std::thread::spawn(move || Watch(run).on(asked));
    }

    /// SIGTERM to Git's session; whether any was there.
    #[cfg(unix)]
    fn tell(&self, watch: bool, asked: Instant) -> io::Result<bool> {
        if watch {
            self.watch(asked);
        }
        let run = &self.0;
        if !run.left()? {
            return Ok(false);
        }
        #[cfg(test)]
        match std::mem::take(&mut *held(&run.act)) {
            Act::Real => {}
            Act::Refuse => return Err(io::Error::other("refused")),
            Act::Swallow => return Ok(true),
            Act::Miss => return Ok(false),
            Act::After(act) => act(),
        }
        let mut child = held(&run.child);
        // Reaped, its number may be another's: nothing is sent.
        if child.try_wait()?.is_some() {
            drop(child);
            return match run.left()? {
                true => Err(io::Error::other("git ended, but a helper runs on")),
                false => Ok(false),
            };
        }
        log::info!("tree: git {} asked to stop", child.id());
        signal(&child, libc::SIGTERM).map(|()| true)
    }

    /// Ctrl+C to Git and its helpers, as Git for Windows.
    #[cfg(windows)]
    fn tell(&self, watch: bool, asked: Instant) -> io::Result<bool> {
        let run = &self.0;
        let mut hunt = match win::Hunt::new(Arc::clone(&run.job), held(&run.child).id()) {
            Ok(hunt) => hunt,
            Err(error) => {
                if watch {
                    self.watch(asked);
                }
                return Err(error);
            }
        };
        #[cfg(test)]
        let act = std::mem::take(&mut *held(&run.act));
        #[cfg(test)]
        let swallowed = matches!(act, Act::Swallow);
        #[cfg(test)]
        match act {
            Act::Real => {}
            Act::Refuse => hunt.open = |_| Err(io::Error::from_raw_os_error(5)),
            Act::Swallow => hunt.open = |_| Err(io::Error::from_raw_os_error(87)),
            Act::Miss => hunt.host = |_| true,
            Act::After(act) => act(),
        }
        let told = hunt.look();
        // One hunt looks on; it ends what is left.
        if watch {
            let run = Arc::clone(run);
            std::thread::spawn(move || {
                let watch = Watch(run);
                hunt.finish(|| watch.doubt());
                watch.on(asked);
            });
        }
        #[cfg(test)]
        if swallowed {
            return Ok(true);
        }
        told
    }

    /// Git unheard is stopped; its end is still waited for.
    fn unheard(&self, error: &io::Error) {
        log::error!("tree: git's output or end unread: {error}");
        held(&self.0.halt).doubt();
        self.ask();
    }

    /// The run's end, after any watch; how its stop ended.
    pub fn settled(&self) -> Asked {
        let run = &self.0;
        let mut halt = held(&run.halt);
        while halt.watching {
            halt = run
                .watched
                .wait(halt)
                .unwrap_or_else(PoisonError::into_inner);
        }
        halt.sealed = true;
        halt.shown()
    }

    /// How the next stop goes.
    #[cfg(test)]
    pub fn act(&self, act: Act) {
        *held(&self.0.act) = act;
    }

    /// Whether anything still holds the run.
    #[cfg(test)]
    pub fn kept(&self) -> impl Fn() -> bool + use<> {
        let run = Arc::downgrade(&self.0);
        move || run.strong_count() > 0
    }

    /// As a watch does that can vouch no longer.
    #[cfg(test)]
    pub fn doubt(&self) {
        held(&self.0.halt).doubt();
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

    use super::{Act, Asked, News, Running, oneshot};
    use std::{
        process::{Command, Stdio},
        sync::{
            Arc, Mutex,
            atomic::{AtomicBool, Ordering},
        },
        time::Duration,
    };

    /// A Git that waits for its input, which ends it.
    fn waiting() -> (Running, std::process::ChildStdin) {
        let mut command = Command::new(&crate::tests::git().path);
        command
            .args(["cat-file", "--batch"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let running = Running::launch("cat-file".into(), &mut command).expect("starts");
        let input = super::held(&running.run.child).stdin.take();
        (running, input.expect("its input"))
    }

    /// A pipe that breaks at the first read.
    struct Broken;

    impl std::io::Read for Broken {
        fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
            Err(std::io::Error::other("broken"))
        }
    }

    /// Ends at once though Git waits, its input held open.
    fn unread(breaks: fn(&mut Running)) {
        let (mut running, input) = waiting();
        breaks(&mut running);
        let stop = running.stop();
        let (here, gone) = oneshot::channel();
        let (said, news) = std::sync::mpsc::channel();
        let heard = running.report(|_| super::Left::default(), here);
        std::thread::spawn(move || {
            futures::executor::block_on_stream(heard).for_each(|news| drop(said.send(news)))
        });
        let next = || news.recv_timeout(Duration::from_secs(20)).expect("in time");
        assert!(matches!(next(), News::Doubt), "a doubt first");
        let News::End(ended) = next() else {
            panic!("then its one end");
        };
        assert!(stop.0.read.load(Ordering::SeqCst), "it was reaped");
        assert!(!stop.0.left().expect("reads"), "none runs on");
        assert!(ended.done.is_err());
        assert_eq!(ended.stop, Asked::Unsure);
        assert!(futures::executor::block_on(gone).is_err(), "and is gone");
        drop(input);
    }

    #[test]
    fn a_run_that_cannot_be_read_is_stopped_before_it_ends() {
        unread(|running| running.stderr = Some(Box::new(Broken)));
        unread(|running| running.stdout = Some(Box::new(Broken)));
    }

    #[test]
    fn a_run_whose_reader_is_lost_still_ends() {
        let (running, input) = waiting();
        let stop = running.stop();
        let heard = running.report(|_| panic!("lost"), oneshot::channel().0);
        assert_eq!(stop.ask(), Asked::Told);
        let end = futures::executor::block_on_stream(heard).find_map(|news| match news {
            News::End(ended) => Some(ended),
            _ => None,
        });
        drop(input);
        let ended = end.expect("an end");
        assert!(ended.done.is_err());
        assert_eq!(ended.stop, Asked::Unsure, "nobody saw it out");
    }

    #[test]
    fn a_run_s_end_waits_for_a_stop_under_way() {
        let (running, input) = waiting();
        let stop = running.stop();
        let reader = Mutex::new(Some(std::thread::spawn(move || running.follow(|_| {}))));
        let (input, asked) = (Mutex::new(Some(input)), Arc::new(AtomicBool::new(false)));
        let (ender, seen) = (stop.clone(), Arc::clone(&asked));
        let (said, heard) = std::sync::mpsc::channel();
        // Git ends and is read between look and stop.
        stop.act(Act::After(Box::new(move || {
            drop(input.lock().expect("held").take());
            let reader = reader.lock().expect("held").take().expect("a reader");
            reader.join().expect("joins").expect("git ends well");
            std::thread::spawn(move || {
                let end = ender.settled();
                said.send((end, seen.load(Ordering::SeqCst)))
                    .expect("heard");
            });
            // Long enough for that end to pass a stop by.
            std::thread::sleep(Duration::from_millis(300));
        })));
        assert_eq!(stop.ask(), Asked::No, "none was left to take it");
        asked.store(true, Ordering::SeqCst);
        let (end, after) = heard.recv_timeout(Duration::from_secs(30)).expect("ends");
        assert_eq!(end, Asked::No);
        assert!(after, "the end was taken only after the stop");
    }

    #[cfg(unix)]
    #[test]
    fn a_stop_after_the_end_was_taken_claims_nothing() {
        let mut command = Command::new("sh");
        command
            .args(["-c", "sleep 40 >/dev/null 2>&1 </dev/null & exit 0"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let running = Running::launch("sh".into(), &mut command).expect("starts");
        let stop = running.stop();
        running.follow(|_| {}).expect("it ends well");
        assert_eq!(stop.settled(), Asked::No);
        assert!(stop.0.left().expect("reads"), "its helper runs on");
        assert_eq!(stop.ask(), Asked::No, "its end was taken");
        super::signal(&super::held(&stop.0.child), libc::SIGKILL).expect("ends");
    }

    #[cfg(unix)]
    #[test]
    fn a_helper_that_ignores_the_stop_raises_a_doubt_in_time() {
        let mut command = Command::new("sh");
        // The helper keeps the output; what reads it never ends.
        command
            .args([
                "-c",
                "(trap '' TERM; sleep 40) & trap '' TERM; echo on >&2; sleep 40",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let running = Running::launch("sh".into(), &mut command).expect("starts");
        let stop = running.stop();
        let mut heard = futures::executor::block_on_stream(
            running.report(|_| super::Left::default(), oneshot::channel().0),
        );
        assert!(matches!(heard.next(), Some(News::Line(_))), "it is on");
        let since = std::time::Instant::now();
        assert_eq!(stop.ask(), Asked::Told);
        assert!(matches!(heard.next(), Some(News::Doubt)), "a doubt");
        let took = since.elapsed().as_secs();
        assert!((12..20).contains(&took), "{took} s");
        assert_eq!(stop.ask(), Asked::Unsure, "no later stop vouches");
        super::signal(&super::held(&stop.0.child), libc::SIGKILL).expect("ends");
    }
}
