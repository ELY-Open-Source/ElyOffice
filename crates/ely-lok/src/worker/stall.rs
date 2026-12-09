//! #211: notes once a Writer layout pending after load.

use std::io;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use super::{docs, waits};
use crate::ipc::{Unpack, tag};

/// The first request this long after a load checks it.
const AFTER: Duration = Duration::from_secs(10);
/// An edit this recent may still be laying out.
const IDLE: Duration = Duration::from_secs(1);

/// A text document being watched since its load.
struct Watch {
    id: u64,
    loaded: Instant,
    edited: Option<Instant>,
}

static WATCHED: Mutex<Vec<Watch>> = Mutex::new(Vec::new());

/// Writer's layout as patch 0234 reads it.
struct Layout {
    pages: u64,
    pending: bool,
    progress: bool,
    action: bool,
    scheduled: bool,
    lok_start: bool,
    blocked: bool,
    view_idle: bool,
    idle_runs: u64,
    /// The scheduler's timer period in ms, -1 when stopped.
    timer_period: i64,
    callbacks: u64,
    idle_waits: u64,
}

impl Layout {
    fn read(json: &str) -> io::Result<Self> {
        let value: serde_json::Value = serde_json::from_str(json).map_err(io::Error::other)?;
        let lacks = |name: &str| io::Error::other(format!("the layout state lacks {name}"));
        let flag = |name: &str| value[name].as_bool().ok_or_else(|| lacks(name));
        let count = |name: &str| value[name].as_u64().ok_or_else(|| lacks(name));
        Ok(Self {
            pages: count("pages")?,
            pending: flag("pending")?,
            progress: flag("progress")?,
            action: flag("action")?,
            scheduled: flag("scheduled")?,
            lok_start: flag("lokStart")?,
            blocked: flag("blocked")?,
            view_idle: flag("viewIdle")?,
            idle_runs: count("idleRuns")?,
            timer_period: value["timerPeriod"]
                .as_i64()
                .ok_or_else(|| lacks("timerPeriod"))?,
            callbacks: count("callbacks")?,
            idle_waits: count("idleWaits")?,
        })
    }
}

/// Whether `request` edits as the view counts edits.
pub(super) fn edits(request: u8, payload: &[u8]) -> bool {
    let mut unpack = Unpack::new(payload);
    match request {
        tag::POST_KEY => unpack
            .u64()
            .and_then(|_| unpack.i64())
            .and_then(|_| unpack.i64())
            .is_ok_and(|key| !crate::commands::moves(key as i32)),
        tag::POST_MOUSE | tag::TURN => false,
        tag::POST_UNO => unpack
            .u64()
            .and_then(|_| unpack.str())
            .is_ok_and(|id| crate::commands::edits(&id)),
        _ => true,
    }
}

/// After a reply: watches a load, stamps an edit.
pub(super) fn answered(load: bool, reply: &[u8], edited: Option<u64>) {
    if load {
        watch(reply);
    }
    if let Some(id) = edited {
        let mut watched = watched();
        if let Some(watch) = watched.iter_mut().find(|watch| watch.id == id) {
            watch.edited = Some(Instant::now());
        }
    }
}

/// Watches a text document from its load reply.
fn watch(reply: &[u8]) {
    let mut unpack = Unpack::new(reply);
    match (unpack.u64(), unpack.u64()) {
        (Ok(id), Ok(0)) => watched().push(Watch {
            id,
            loaded: Instant::now(),
            edited: None,
        }),
        (Ok(_), Ok(_)) => {}
        (Err(error), _) | (_, Err(error)) => {
            log::warn!("lok-worker: a load reply unread: {error}");
        }
    }
}

/// Stops watching a closed document.
pub(super) fn forget(id: u64) {
    watched().retain(|watch| watch.id != id);
}

/// Checks the first document due; `queued` requests wait now.
pub(super) fn check(queued: usize) {
    let due = {
        let mut watched = watched();
        // A recent edit's layout waits for a later request.
        let first = watched.iter().position(|watch| {
            watch.loaded.elapsed() >= AFTER && watch.edited.is_none_or(|at| at.elapsed() >= IDLE)
        });
        first.map(|at| watched.remove(at))
    };
    let Some(Watch { id, loaded, .. }) = due else {
        return;
    };
    let read = {
        let docs = docs().lock().unwrap_or_else(PoisonError::into_inner);
        let Some(doc) = docs.get(&id) else {
            return;
        };
        doc.command_values(crate::commands::IDLE_LAYOUT)
    };
    match read.and_then(|json| Layout::read(&json)) {
        Ok(layout) if layout.pending => log::info!(
            "lok-worker: idle layout pending at {} pages, {}s after load \
             (sized {}, progress {}, action {}, scheduled {}, lok start {}, blocked {}, \
             view idle {}, idle runs {}, timer {} ms, callbacks {}, idle waits {}, \
             queued {queued}, waits {})",
            layout.pages,
            loaded.elapsed().as_secs(),
            crate::events::sized(id),
            layout.progress,
            layout.action,
            layout.scheduled,
            layout.lok_start,
            layout.blocked,
            layout.view_idle,
            layout.idle_runs,
            layout.timer_period,
            layout.callbacks,
            layout.idle_waits,
            waits::count(),
        ),
        Ok(_) => {}
        Err(error) => log::warn!("lok-worker: the layout check failed: {error}"),
    }
}

fn watched() -> std::sync::MutexGuard<'static, Vec<Watch>> {
    WATCHED.lock().unwrap_or_else(PoisonError::into_inner)
}
