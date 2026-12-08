//! Clients waiting for the worker lock; snapshots yield to them.

use std::{
    io::Write,
    net::{Ipv4Addr, TcpStream},
    sync::{
        Condvar, Mutex, PoisonError,
        atomic::{AtomicU16, AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};

use crate::ipc::{Unpack, tag};

/// Client threads blocked on the lock, as their notes tell.
static WAITS: AtomicU64 = AtomicU64::new(0);

/// Takes a wait note while reading; false for requests.
pub(super) fn noted(asked: u8, payload: &[u8]) -> bool {
    if asked != tag::WAIT {
        return false;
    }
    match Unpack::new(payload).u64() {
        Ok(1) => {
            WAITS.fetch_add(1, Ordering::SeqCst);
            if HOLD_AT.load(Ordering::SeqCst) > 0 {
                let _held = HELD.lock().unwrap_or_else(PoisonError::into_inner);
                NOTED.notify_all();
            }
        }
        Ok(0) => {
            let left = WAITS.try_update(Ordering::SeqCst, Ordering::SeqCst, |waits| {
                waits.checked_sub(1)
            });
            if left.is_err() {
                log::error!("lok-worker: a wait ended that never began");
            }
        }
        _ => log::error!("lok-worker: a bad wait note"),
    }
    true
}

/// Dev probe: input waits from this check; 0 is off.
static FROM: AtomicU64 = AtomicU64::new(0);
/// Input checks since the probe began.
static CHECKS: AtomicU64 = AtomicU64::new(0);

/// Dev probe: the check held for a note, or 0.
static HOLD_AT: AtomicU64 = AtomicU64::new(0);
/// The loopback port the held check tells on arrival.
static TOLD: AtomicU16 = AtomicU16::new(0);
/// Guards the held check's wait for a note.
static HELD: Mutex<()> = Mutex::new(());
/// Wakes the held check when a wait is noted.
static NOTED: Condvar = Condvar::new();
/// A held check without a note goes on after this.
const HELD_MOST: Duration = Duration::from_secs(60);

/// Client threads waiting for the lock now.
pub(super) fn count() -> u64 {
    WAITS.load(Ordering::SeqCst)
}

/// Whether a client waits for the lock now.
pub(super) fn any() -> bool {
    let at = HOLD_AT.load(Ordering::SeqCst);
    if at > 0 {
        let check = CHECKS.fetch_add(1, Ordering::SeqCst) + 1;
        // Past the held check, a late note stops nothing.
        if check >= at {
            return check == at && held();
        }
    }
    let from = FROM.load(Ordering::SeqCst);
    let probed = from > 0 && CHECKS.fetch_add(1, Ordering::SeqCst) + 1 >= from;
    WAITS.load(Ordering::SeqCst) > 0 || probed
}

/// Starts the dev probe: check `from` on finds input.
pub(super) fn probe(from: u64) {
    CHECKS.store(0, Ordering::SeqCst);
    FROM.store(from, Ordering::SeqCst);
}

/// Holds check `at`: it tells `port`, then awaits a note.
pub(super) fn hold(at: u64, port: u16) {
    TOLD.store(port, Ordering::SeqCst);
    CHECKS.store(0, Ordering::SeqCst);
    HOLD_AT.store(at, Ordering::SeqCst);
}

/// The held check: only a noted wait stops the export.
fn held() -> bool {
    let port = TOLD.load(Ordering::SeqCst);
    let told =
        TcpStream::connect((Ipv4Addr::LOCALHOST, port)).and_then(|mut to| to.write_all(&[1]));
    if let Err(error) = told {
        log::error!("lok-worker: the held check could not tell port {port}: {error}");
    }
    let mut held = HELD.lock().unwrap_or_else(PoisonError::into_inner);
    let deadline = Instant::now() + HELD_MOST;
    while WAITS.load(Ordering::SeqCst) == 0 {
        let now = Instant::now();
        if now >= deadline {
            log::warn!("lok-worker: no wait was noted at the held check");
            return false;
        }
        held = NOTED
            .wait_timeout(held, deadline - now)
            .unwrap_or_else(PoisonError::into_inner)
            .0;
    }
    true
}

/// Ends the dev probes; the checks they saw.
pub(super) fn unprobe() -> u64 {
    FROM.store(0, Ordering::SeqCst);
    HOLD_AT.store(0, Ordering::SeqCst);
    CHECKS.load(Ordering::SeqCst)
}
