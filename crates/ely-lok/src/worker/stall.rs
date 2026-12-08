//! #211: logs once a Writer layout stalled after load.

use std::io;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use super::{waits, with_doc};
use crate::ffi::Document;

/// The first request this long after a load checks it.
const AFTER: Duration = Duration::from_secs(10);

/// Text documents loaded: their number, when, and pages then.
static WATCHED: Mutex<Vec<(u64, Instant, usize)>> = Mutex::new(Vec::new());

/// What holds Writer's idle layout, from patch 0234.
struct Held {
    pending: bool,
    progress: bool,
    action: bool,
}

impl Held {
    fn read(json: &str) -> io::Result<Self> {
        let value: serde_json::Value = serde_json::from_str(json).map_err(io::Error::other)?;
        let flag = |name: &str| {
            value[name]
                .as_bool()
                .ok_or_else(|| io::Error::other(format!("the layout state lacks {name}")))
        };
        Ok(Self {
            pending: flag("pending")?,
            progress: flag("progress")?,
            action: flag("action")?,
        })
    }
}

/// Watches a text document just loaded.
pub(super) fn loaded(id: u64, doc: &Document) -> io::Result<()> {
    if doc.kind() != 0 {
        return Ok(());
    }
    let pages = pages(doc)?;
    watched().push((id, Instant::now(), pages));
    Ok(())
}

/// Stops watching a closed document.
pub(super) fn forget(id: u64) {
    watched().retain(|&(watched, ..)| watched != id);
}

/// Checks each document due; `queued` requests wait now.
pub(super) fn check(queued: usize) {
    let due: Vec<_> = {
        let mut watched = watched();
        let (due, later) = watched
            .drain(..)
            .partition(|&(_, at, _)| at.elapsed() >= AFTER);
        *watched = later;
        due
    };
    for (id, _, early) in due {
        if let Err(error) = with_doc(id, |doc| held(doc, early, queued)).and_then(|held| held) {
            log::warn!("lok-worker: the layout check failed: {error}");
        }
    }
}

/// Logs the gate when the pages have not grown.
fn held(doc: &Document, early: usize, queued: usize) -> io::Result<()> {
    let pages = pages(doc)?;
    let json = doc.command_values(crate::commands::IDLE_LAYOUT)?;
    let held = Held::read(&json)?;
    if !held.pending || pages > early {
        return Ok(());
    }
    let waits = waits::count();
    // In the order Writer's idle job asks.
    let gate = if held.progress {
        "progress"
    } else if held.action {
        "action"
    } else if queued > 0 || waits > 0 {
        "input"
    } else {
        "scheduler"
    };
    log::info!(
        "lok-worker: idle layout stalled at {pages} pages {}s after load, held by {gate} \
         (progress {}, action {}, queued {queued}, waits {waits})",
        AFTER.as_secs(),
        held.progress,
        held.action,
    );
    Ok(())
}

fn pages(doc: &Document) -> io::Result<usize> {
    let rects = doc.page_rects()?;
    Ok(rects
        .split(';')
        .filter(|part| !part.trim().is_empty())
        .count())
}

fn watched() -> std::sync::MutexGuard<'static, Vec<(u64, Instant, usize)>> {
    WATCHED.lock().unwrap_or_else(PoisonError::into_inner)
}
