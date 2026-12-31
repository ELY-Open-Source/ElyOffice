use std::{
    collections::{BTreeMap, HashMap},
    io,
    path::{Path, PathBuf},
    sync::mpsc,
};

use crate::endpoint::{self, Half};
use crate::handshake::Check;
use crate::ipc::{self, Pack, Unpack, tag};

pub use crate::events::{
    A11y, Cell, Events, Found, Function, MIXED, Mark, Rect, Request, TabAlign, TabStop,
};

/// The pinned LibreOffice build the worker must report (LOK-01).
pub const BUILD_ID: &str = "8221e31b3ac356a1623c672912a3d2b492f7e3d1";

mod command;
mod doc;
mod feed;
mod frames;
mod idle;
pub use idle::no_idle_engine;
mod install;
mod load;
pub use load::Damaged;
mod process;
pub(crate) use process::Process;
mod run;
mod stack;
mod stop;
mod wait;
pub use doc::{Doc, Pdf, Sheet, Sheets};
pub use feed::Feed;
#[cfg(any(test, feature = "test-support"))]
pub use install::test_install;
use install::worker_bin;
pub use install::{install_dir, templates};
pub use stop::Stopper;
pub use wait::Waiter;
#[cfg(test)]
pub(crate) mod tests;

/// The LOK worker process: spawn, talk frames, shut down (LOK-01).
pub struct Worker {
    pub(crate) child: Process,
    requests: wait::Pipe,
    /// The request side, until the first request takes it.
    wiring: Option<mpsc::Receiver<io::Result<Half>>>,
    /// Answers to requests; None once the worker is gone.
    replies: mpsc::Receiver<io::Result<(u8, u64, Vec<u8>)>>,
    feed: Feed,
    down: bool,
    /// The last request's id; each reply must carry it.
    asked: u64,
    /// This worker among all spawned; its documents carry it.
    session: u64,
    pub(crate) stderr: ely_ipc::Relay,
    pub(crate) check: Check,
    pub(crate) stopper: Stopper,
    /// The name new comments sign with, once set.
    author: Option<String>,
    /// What draws each missing font, as the user picked.
    font_picks: BTreeMap<String, String>,
    /// The build, profile and probes it started with.
    pub(crate) start: (PathBuf, PathBuf, bool),
    /// The module the start check loads.
    pub(crate) probe: crate::Probe,
    /// It may start once more if macOS never registered it.
    spare: bool,
    /// Its exit code, once a broken request reaped it.
    code: Option<i32>,
    /// The app whose idle engine it took.
    pub(crate) idle: Option<String>,
    /// Each document's copy mark the kernel still holds.
    copied: HashMap<u64, String>,
}

/// One painted tile and the generation it matches (LOK-03).
pub struct Tile {
    pub generation: u64,
    pub pixels: Vec<u8>,
    /// Flipped from a right-to-left sheet's mirror; shows as is.
    pub rtl: bool,
}

/// One LOK mouse event; coordinates in twips.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mouse {
    /// 0 down, 1 up, 2 move.
    pub kind: i32,
    pub x: i32,
    pub y: i32,
    pub count: i32,
    /// 1 left, 2 middle, 4 right.
    pub buttons: i32,
    /// vcl modifier bits.
    pub modifiers: i32,
}

/// Whether `error` refused a request made for an older state.
pub fn is_stale(error: &io::Error) -> bool {
    error.to_string().starts_with(ipc::STALE)
}

/// Whether `error` says the kernel had nothing to change.
pub fn is_nothing(error: &io::Error) -> bool {
    error.to_string().starts_with(ipc::NOTHING)
}

/// Whether `error` came with the document surely as before.
pub fn is_unchanged(error: &io::Error) -> bool {
    let said = error.to_string();
    // A shortcut kept out never reached the kernel.
    is_nothing(error)
        || is_stale(error)
        || said.starts_with(ipc::UNTOUCHED)
        || said.starts_with(ipc::NO_KEY)
}

/// Whether the kernel ran the command but changed nothing.
pub fn is_refused(error: &io::Error) -> bool {
    is_nothing(error) || error.to_string().ends_with(ipc::UNMOVED)
}

/// A start's channels: the request side and the replies.
struct Wires {
    wiring: mpsc::Receiver<io::Result<Half>>,
    replies: mpsc::Receiver<io::Result<(u8, u64, Vec<u8>)>>,
    feed: Feed,
}

static SESSIONS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

/// A start error that names `path`, logged whole.
fn at(path: &Path) -> impl FnOnce(io::Error) -> io::Error + '_ {
    move |error| {
        log::error!(
            "lok: the worker did not start: {}: {}",
            path.display(),
            crate::logged(&error)
        );
        io::Error::new(error.kind(), format!("{}: {error}", path.display()))
    }
}

impl Worker {
    /// Spawns the worker against `install` with an isolated profile (LOK-01).
    pub fn spawn(install: &Path, profile_dir: &Path) -> io::Result<Self> {
        let mut worker = Self::spawn_mode(install, profile_dir, false, None)?;
        worker.ready()?;
        Ok(worker)
    }

    /// Starts the process only; the first request checks it.
    pub fn launch(install: &Path, profile_dir: &Path, probe: crate::Probe) -> io::Result<Self> {
        let mut worker = Self::spawn_mode(install, profile_dir, false, None)?;
        worker.probe = probe;
        Ok(worker)
    }

    /// Spawns with the dev-only probes on, for tests.
    pub fn spawn_dev(install: &Path, profile_dir: &Path) -> io::Result<Self> {
        let mut worker = Self::spawn_mode(install, profile_dir, true, None)?;
        worker.ready()?;
        Ok(worker)
    }

    /// Spawns, with dev probes or idle on a name.
    pub(crate) fn spawn_mode(
        install: &Path,
        profile_dir: &Path,
        dev: bool,
        idle: Option<(&str, std::fs::File)>,
    ) -> io::Result<Self> {
        let start = (install.to_path_buf(), profile_dir.to_path_buf(), dev);
        Self::spawn_on(start, idle, Stopper::new(), Feed::default())
    }

    /// Spawns behind a stopper and feed that may be held.
    fn spawn_on(
        start: (PathBuf, PathBuf, bool),
        idle: Option<(&str, std::fs::File)>,
        stopper: Stopper,
        feed: Feed,
    ) -> io::Result<Self> {
        let session = SESSIONS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let private = endpoint::name(session)?;
        // An idle one's name and log went with its process.
        let spare = idle.is_none();
        let (public, log) = idle.unzip();
        let (command, bin, mark) = command::build(&start, &private, public)?;
        let (sender, replies) = mpsc::channel();
        let (wired, wiring) = mpsc::channel();
        let then = command::reach_then(private, start.0.clone(), feed.clone(), sender, wired);
        let (child, stderr) = Process::start(command, bin, &stopper, log, then)?;
        let mut worker = Self::made(
            child,
            stopper,
            Wires {
                wiring,
                replies,
                feed,
            },
            session,
            (stderr, mark),
            start,
        );
        worker.spare = spare;
        Ok(worker)
    }

    /// Whether macOS never registered it and it may start again.
    pub(crate) fn unregistered(&mut self) -> bool {
        self.code == Some(crate::UNREGISTERED)
            && std::mem::take(&mut self.spare)
            && self.stopper.succeed()
    }

    /// Another process takes over; what others hold stays good.
    pub(crate) fn again(&mut self) -> io::Result<()> {
        log::warn!("lok: macOS never registered the worker; starting another");
        feed::outlast(&self.replies, &self.feed);
        let mut next = Self::spawn_on(
            self.start.clone(),
            None,
            self.stopper.clone(),
            self.feed.clone(),
        )?;
        *(self.requests.lock()).map_err(|_| io::Error::other("a frame write panicked"))? = None;
        std::mem::swap(&mut self.child, &mut next.child);
        std::mem::swap(&mut self.wiring, &mut next.wiring);
        std::mem::swap(&mut self.replies, &mut next.replies);
        std::mem::swap(&mut self.stderr, &mut next.stderr);
        self.session = next.session;
        // It holds the reaped process now: nothing to shut down.
        next.down = true;
        Ok(())
    }

    /// A worker around a start; `stderr` relays its lines.
    fn made(
        child: Process,
        stopper: Stopper,
        wires: Wires,
        session: u64,
        (stderr, mark): (Option<std::io::PipeReader>, String),
        start: (PathBuf, PathBuf, bool),
    ) -> Self {
        let stderr = match stderr {
            Some(stderr) => ely_ipc::relay(stderr, "lok-worker", mark, true),
            // A log file has the engine's lines.
            None => ely_ipc::relay(io::empty(), "lok-worker", mark, true),
        };
        Self {
            child,
            stopper,
            requests: std::sync::Arc::new(std::sync::Mutex::new(None)),
            wiring: Some(wires.wiring),
            replies: wires.replies,
            feed: wires.feed,
            down: false,
            asked: 0,
            session,
            stderr,
            check: Check::Pending(start.1.clone()),
            author: None,
            font_picks: BTreeMap::new(),
            copied: HashMap::new(),
            start,
            probe: crate::Probe::default(),
            spare: true,
            code: None,
            idle: None,
        }
    }

    /// The hooked library's BuildId.
    pub fn build_id(&mut self) -> io::Result<String> {
        let payload = self.request(tag::BUILD_ID, &[])?;
        Unpack::new(&payload).str()
    }

    /// The name new comments and tracked changes carry.
    pub fn set_author(&mut self, name: &str) -> io::Result<()> {
        log::info!("lok: the author is set");
        // Wanted even if this worker fails; a restart sends it.
        self.author = Some(name.to_string());
        self.request(tag::SET_AUTHOR, &Pack::new().str(name).bytes())?;
        Ok(())
    }

    /// The name last asked for; a restart signs with it.
    pub fn author(&self) -> Option<&str> {
        self.author.as_deref()
    }

    /// The families the user picked for missing fonts (#264).
    pub fn set_font_picks(&mut self, picks: &BTreeMap<String, String>) -> io::Result<()> {
        log::info!("lok: {} fonts have a stand-in picked", picks.len());
        // Wanted even if this worker fails; a restart sends it.
        self.font_picks = picks.clone();
        let pack = Pack::new().u64(picks.len() as u64);
        let pack = (picks.iter()).fold(pack, |pack, (font, pick)| pack.str(font).str(pick));
        self.request(tag::SET_FONT_PICKS, &pack.bytes())?;
        Ok(())
    }

    /// The picks last asked for; a restart sends them.
    pub fn font_picks(&self) -> &BTreeMap<String, String> {
        &self.font_picks
    }

    /// Runs a macro by its URL (LOK-11 probe).
    pub fn run_macro(&mut self, url: &str) -> io::Result<i32> {
        let payload = self.request(tag::RUN_MACRO, &Pack::new().str(url).bytes())?;
        Ok(Unpack::new(&payload).u64()? as i32)
    }

    /// Dev probe: deletes the shown slide, reads; pages before, after.
    pub fn delete_read(&mut self, doc: &Doc, command: &str) -> io::Result<(String, bool, bool)> {
        let payload = self.request(
            tag::DELETE_READ,
            &Pack::new().u64(self.doc_id(doc)?).str(command).bytes(),
        )?;
        let mut unpack = Unpack::new(&payload);
        Ok((unpack.str()?, unpack.u64()? == 1, unpack.u64()? == 1))
    }

    /// Posts a key press and release (LOK-06).
    pub fn post_key(&mut self, doc: &Doc, char_code: u32, key_code: i32) -> io::Result<()> {
        self.request(
            tag::POST_KEY,
            &Pack::new()
                .u64(self.doc_id(doc)?)
                .i64(char_code as i64)
                .i64(key_code as i64)
                .bytes(),
        )?;
        Ok(())
    }

    /// Turns `step` parts, or posts `key` if something is picked.
    pub fn turn(
        &mut self,
        doc: &Doc,
        step: i32,
        key: Option<(u32, i32)>,
    ) -> io::Result<Option<usize>> {
        let (char_code, key_code) = key.unwrap_or_default();
        let doc_id = self.doc_id(doc)?;
        let payload = Pack::new()
            .u64(doc_id)
            .i64(step.into())
            .i64(char_code.into())
            .i64(key_code.into())
            .bytes();
        let shown = Unpack::new(&self.request(tag::TURN, &payload)?).i64()?;
        Ok(usize::try_from(shown).ok())
    }

    /// Drags a selected object's handle, start then end.
    pub fn drag_graphic(&mut self, doc: &Doc, from: (i32, i32), to: (i32, i32)) -> io::Result<()> {
        for (kind, (x, y)) in [(0, from), (1, to)] {
            let pack = Pack::new()
                .u64(self.doc_id(doc)?)
                .i64(kind)
                .i64(x.into())
                .i64(y.into());
            self.request(tag::GRAPHIC, &pack.bytes())?;
        }
        Ok(())
    }

    /// Posts one mouse event in twips (LOK-04).
    pub fn post_mouse(&mut self, doc: &Doc, event: Mouse) -> io::Result<()> {
        let pack = [
            event.kind as i64,
            event.x as i64,
            event.y as i64,
            event.count as i64,
            event.buttons as i64,
            event.modifiers as i64,
        ]
        .into_iter()
        .fold(Pack::new().u64(self.doc_id(doc)?), Pack::i64);
        self.request(tag::POST_MOUSE, &pack.bytes())?;
        Ok(())
    }

    /// Updates the IME composition, or commits it (LOK-07).
    pub fn post_text(&mut self, doc: &Doc, commit: bool, text: &str) -> io::Result<()> {
        let kind = if commit { 2 } else { 0 };
        self.request(
            tag::POST_TEXT,
            &Pack::new()
                .u64(self.doc_id(doc)?)
                .i64(kind)
                .str(text)
                .bytes(),
        )?;
        Ok(())
    }

    /// Copies the selection; one (mime, bytes) per flavor (LOK-06).
    pub fn copy(&mut self, doc: &Doc) -> io::Result<Vec<(String, Vec<u8>)>> {
        // The kernel's copy changes: an old mark is stale.
        self.copied.remove(&self.doc_id(doc)?);
        let payload = self.request(tag::COPY, &Pack::new().u64(self.doc_id(doc)?).bytes())?;
        let mut unpack = Unpack::new(&payload);
        let count = unpack.u64()?;
        (0..count)
            .map(|_| Ok((unpack.str()?, unpack.blob()?)))
            .collect()
    }

    /// Cuts the selection after a copy went out (LOK-06).
    pub fn cut(&mut self, doc: &Doc) -> io::Result<()> {
        self.copied.remove(&self.doc_id(doc)?);
        self.request(tag::CUT, &Pack::new().u64(self.doc_id(doc)?).bytes())?;
        Ok(())
    }

    /// Pastes one flavor into the document (LOK-06).
    pub fn paste(&mut self, doc: &Doc, mime: &str, data: &[u8]) -> io::Result<()> {
        // The kernel's own copy gives way to what is pasted.
        self.copied.remove(&self.doc_id(doc)?);
        self.request(
            tag::PASTE,
            &Pack::new()
                .u64(self.doc_id(doc)?)
                .str(mime)
                .blob(data)
                .bytes(),
        )?;
        Ok(())
    }

    /// Notes `doc`'s copy marked `mark`; a cut holds none.
    #[cfg(feature = "view")]
    pub(crate) fn copied_as(&mut self, doc: &Doc, mark: Option<String>) -> io::Result<()> {
        let id = self.doc_id(doc)?;
        match mark {
            Some(mark) => self.copied.insert(id, mark),
            None => self.copied.remove(&id),
        };
        Ok(())
    }

    /// The mark of `doc`'s copy the kernel still holds.
    #[cfg(feature = "view")]
    pub(crate) fn copy_mark(&self, doc: &Doc) -> io::Result<Option<&str>> {
        Ok(self.copied.get(&self.doc_id(doc)?).map(String::as_str))
    }

    /// This worker's session; its documents carry it.
    pub fn session(&self) -> u64 {
        self.session
    }

    /// `doc`'s number here; another worker's document is refused.
    pub(crate) fn doc_id(&self, doc: &Doc) -> io::Result<u64> {
        match doc.worker == self.session {
            true => Ok(doc.id),
            false => Err(io::Error::new(
                io::ErrorKind::NotFound,
                "a document of another lok worker",
            )),
        }
    }

    /// The kernel's JSON list for `command`: fonts or styles (LOK-05).
    pub fn values(&mut self, doc: &Doc, command: &str) -> io::Result<String> {
        let payload = self.request(
            tag::VALUES,
            &Pack::new().u64(self.doc_id(doc)?).str(command).bytes(),
        )?;
        Unpack::new(&payload).str()
    }

    /// Events past seq `known`, waiting up to `timeout_ms`.
    pub fn poll_events(&self, doc: &Doc, known: u64, timeout_ms: u64) -> io::Result<Events> {
        self.feed.wait(doc, known, timeout_ms)
    }

    /// The pushed events, waited on without this worker's lock.
    pub fn feed(&self) -> Feed {
        self.feed.clone()
    }

    /// A worker whose output failed: stopped, reaped, and why.
    fn broken(&mut self, request: u8, error: io::Error) -> io::Error {
        *self.stopper.gate() = true;
        let status = self.child.end();
        self.code = self.child.code();
        let said = match (&self.check, self.stderr.said().error) {
            // The start check adds the last lines.
            (Check::Checking, _) | (_, None) => String::new(),
            (_, Some(error)) => format!(": {error}"),
        };
        log::error!("lok: the worker failed on request {request} ({status}){said}");
        match stack::native_stack(&self.start.1) {
            Ok(frames) => frames
                .iter()
                .for_each(|frame| log::error!(target: "lok-worker", "{frame}")),
            Err(error) => log::warn!(
                "lok: the crash stack is unreadable: {}",
                crate::logged(&error)
            ),
        }
        io::Error::new(
            error.kind(),
            format!("the lok worker failed: {error} ({status}){said}"),
        )
    }

    /// One round trip per request.
    pub(crate) fn request(&mut self, request: u8, payload: &[u8]) -> io::Result<Vec<u8>> {
        // Nothing reaches a worker that has not passed its checks.
        self.ready()?;
        self.asked += 1;
        if let Err(error) = self
            .wire()
            .and_then(|()| wait::send(&self.requests, request, self.asked, payload))
        {
            return Err(self.broken(request, error));
        }
        let (reply, id, body) = match self.replies.recv() {
            Ok(Ok(frame)) => frame,
            Ok(Err(error)) => return Err(self.broken(request, error)),
            Err(_) => {
                return Err(self.broken(request, io::Error::other("the reply reader stopped")));
            }
        };
        if let Err(error) = ipc::check_reply(self.asked, id) {
            return Err(self.broken(request, error));
        }
        match reply {
            tag::OK => Ok(body),
            tag::ERR => {
                // The words may quote the document: the request only.
                log::warn!("lok: request {request} refused");
                Err(io::Error::other(Unpack::new(&body).str()?))
            }
            other => Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("unknown reply {other}"),
            )),
        }
    }

    /// Closes the document in the worker.
    pub fn close_doc(&mut self, doc: Doc) -> io::Result<()> {
        self.request(tag::CLOSE_DOC, &Pack::new().u64(self.doc_id(&doc)?).bytes())?;
        self.feed.closed(doc.id);
        Ok(())
    }

    /// Shuts the worker down and reaps it.
    pub fn shutdown(&mut self) -> io::Result<()> {
        if self.down {
            return Ok(());
        }
        self.down = true;
        let mut outcome = self.answer_shutdown();
        self.child.resolve();
        if let Process::Adopted(pid, ..) = self.child {
            if outcome.is_err() {
                log::warn!("lok: {}", self.child.end());
            }
            log::info!("lok: engine {pid} down");
            return outcome;
        }
        let child = self.child.get()?;
        if outcome.is_err() {
            let _ = child.kill();
        }
        *self.stopper.gate() = true;
        let status = match child.wait() {
            Ok(status) => status,
            Err(error) => {
                let _ = child.kill();
                return Err(io::Error::new(
                    error.kind(),
                    format!("the lok worker could not be reaped: {error}"),
                ));
            }
        };
        if outcome.is_ok() && !status.success() {
            outcome = Err(io::Error::other(format!(
                "the lok worker exited as {status}"
            )));
        }
        if outcome.is_ok() {
            log::info!("lok: worker down ({status})");
        }
        outcome
    }

    /// The shutdown round trip alone.
    fn answer_shutdown(&mut self) -> io::Result<()> {
        self.asked += 1;
        self.wire()?;
        wait::send(&self.requests, tag::SHUTDOWN, self.asked, &[])?;
        let reply = match self.replies.recv() {
            Ok(Ok(frame)) => frame,
            Ok(Err(error)) => return Err(self.broken(tag::SHUTDOWN, error)),
            Err(_) => {
                return Err(
                    self.broken(tag::SHUTDOWN, io::Error::other("the reply reader stopped"))
                );
            }
        };
        ipc::check_reply(self.asked, reply.1)?;
        match reply {
            (tag::OK, _, _) => Ok(()),
            (tag::ERR, _, body) => Err(io::Error::other(Unpack::new(&body).str()?)),
            other => Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("bad shutdown answer: {other:?}"),
            )),
        }
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        if let Err(error) = self.shutdown() {
            log::warn!("lok: shutdown failed: {}", crate::logged(&error));
        }
    }
}
