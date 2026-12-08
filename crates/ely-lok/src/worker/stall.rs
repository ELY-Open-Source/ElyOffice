//! #211: notes once a Writer layout pending after load.

use std::io;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use super::{docs, waits};
use crate::ipc::Unpack;

/// The first request this long after a load checks it.
const AFTER: Duration = Duration::from_secs(10);
/// After this much quiet, an edit's layout has run.
const IDLE: Duration = Duration::from_secs(1);

/// When the last reply went out.
static ANSWERED: Mutex<Option<Instant>> = Mutex::new(None);

/// Text documents loaded: number, when, size notifications then.
static WATCHED: Mutex<Vec<(u64, Instant, u64)>> = Mutex::new(Vec::new());

/// Writer's layout as patch 0234 reads it.
struct Layout {
    pages: u64,
    pending: bool,
    progress: bool,
    action: bool,
}

impl Layout {
    fn read(json: &str) -> io::Result<Self> {
        let value: serde_json::Value = serde_json::from_str(json).map_err(io::Error::other)?;
        let lacks = |name: &str| io::Error::other(format!("the layout state lacks {name}"));
        let flag = |name: &str| value[name].as_bool().ok_or_else(|| lacks(name));
        Ok(Self {
            pages: value["pages"].as_u64().ok_or_else(|| lacks("pages"))?,
            pending: flag("pending")?,
            progress: flag("progress")?,
            action: flag("action")?,
        })
    }
}

/// Marks a reply sent; a load's starts a watch.
pub(super) fn answered(load: bool, reply: &[u8]) {
    *ANSWERED.lock().unwrap_or_else(PoisonError::into_inner) = Some(Instant::now());
    if load {
        watch(reply);
    }
}

/// Watches a text document from its load reply.
fn watch(reply: &[u8]) {
    let mut unpack = Unpack::new(reply);
    match (unpack.u64(), unpack.u64()) {
        (Ok(id), Ok(0)) => watched().push((id, Instant::now(), crate::events::sized(id))),
        (Ok(_), Ok(_)) => {}
        (Err(error), _) | (_, Err(error)) => {
            log::warn!("lok-worker: a load reply unread: {error}");
        }
    }
}

/// Stops watching a closed document.
pub(super) fn forget(id: u64) {
    watched().retain(|&(watched, ..)| watched != id);
}

/// Checks the first document due; `queued` requests wait now.
pub(super) fn check(queued: usize) {
    let answered = *ANSWERED.lock().unwrap_or_else(PoisonError::into_inner);
    // Only after a quiet spell: an edit's layout has run.
    if answered.is_none_or(|at| at.elapsed() < IDLE) {
        return;
    }
    let due = {
        let mut watched = watched();
        let first = watched.iter().position(|&(_, at, _)| at.elapsed() >= AFTER);
        first.map(|at| watched.remove(at))
    };
    let Some((id, at, sized)) = due else {
        return;
    };
    // The kernel resized it since: its layout moved.
    if crate::events::sized(id) != sized {
        return;
    }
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
             (progress {}, action {}, queued {queued}, waits {})",
            layout.pages,
            at.elapsed().as_secs(),
            layout.progress,
            layout.action,
            waits::count(),
        ),
        Ok(_) => {}
        Err(error) => log::warn!("lok-worker: the layout check failed: {error}"),
    }
}

fn watched() -> std::sync::MutexGuard<'static, Vec<(u64, Instant, u64)>> {
    WATCHED.lock().unwrap_or_else(PoisonError::into_inner)
}
