//! Each document's revision: requests that may change it count.

use std::{
    collections::HashMap,
    io,
    sync::{Mutex, MutexGuard, OnceLock},
};

use crate::ipc::{self, Pack, Unpack, tag};

#[derive(Default)]
struct State {
    revisions: HashMap<u64, u64>,
    /// Per document, effect orders that timing edits carried forward.
    retimed: HashMap<u64, HashMap<u64, u64>>,
}

fn state() -> MutexGuard<'static, State> {
    static STATE: OnceLock<Mutex<State>> = OnceLock::new();
    STATE
        .get_or_init(Default::default)
        .lock()
        .expect("the revision lock")
}

/// A new session number: this process's prefix, then a count.
pub fn session() -> u64 {
    static PREFIX: OnceLock<u64> = OnceLock::new();
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    // Another worker's numbers match nothing here.
    let prefix = *PREFIX.get_or_init(|| {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |at| at.subsec_nanos());
        (u64::from(std::process::id()) ^ u64::from(nanos)) & 0xffff_ffff
    });
    let id = (prefix << 32) | NEXT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    state().revisions.insert(id, 0);
    id
}

pub fn forget(id: u64) {
    let mut state = state();
    state.revisions.remove(&id);
    state.retimed.remove(&id);
}

/// Records that a timing-only edit turned order `from` into `to`.
pub(super) fn retime(id: u64, from: u64, to: u64) {
    if from != to {
        state().retimed.entry(id).or_default().insert(from, to);
    }
}

/// Whether `asked` became `now` through timing-only edits alone.
fn same_order(id: u64, asked: u64, now: u64) -> bool {
    let state = state();
    let steps = state.retimed.get(&id);
    let mut at = asked;
    for _ in 0..=steps.map_or(0, HashMap::len) {
        if at == now {
            return true;
        }
        match steps.and_then(|steps| steps.get(&at)) {
            Some(next) => at = *next,
            None => return false,
        }
    }
    false
}

pub fn of(id: u64) -> io::Result<u64> {
    state()
        .revisions
        .get(&id)
        .copied()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no such document"))
}

/// Revision, tile generation, blindness and events heard, answered.
pub fn current(unpack: &mut Unpack) -> io::Result<Vec<u8>> {
    let id = unpack.u64()?;
    let revision = of(id)?;
    let (at, clip) = super::with_doc(id, |doc| {
        // A sheet's view paints past its data area.
        let clip = (doc.kind() != 1)
            .then(|| doc.size())
            .map(|(w, h)| (0, 0, w as i32, h as i32));
        ((doc.part(), doc.edit_mode()), clip)
    })?;
    let blind = crate::events::blind(id, at, clip);
    // Events read after the generation: they include its callbacks.
    let generation = crate::events::generation(id);
    let heard = crate::events::heard(id);
    Ok(Pack::new()
        .u64(revision)
        .u64(generation)
        .u64(u64::from(blind))
        .u64(heard)
        .bytes())
}

/// Revision, shown page and effect order, read together.
pub fn page(unpack: &mut Unpack) -> io::Result<Vec<u8>> {
    let id = unpack.u64()?;
    let (page, order) = super::with_doc(id, |doc| {
        (super::slides::shown(doc), super::slides::effect_order(doc))
    })?;
    Ok(Pack::new().u64(of(id)?).u64(page?).u64(order?).bytes())
}

/// Refuses unless at the asked revision.
pub fn expect(unpack: &mut Unpack) -> io::Result<Vec<u8>> {
    let (id, expected) = (unpack.u64()?, unpack.u64()?);
    let now = of(id)?;
    if now != expected {
        return Err(io::Error::other(format!(
            "{}document {id} is at {now}, not {expected}",
            ipc::STALE
        )));
    }
    Ok(Vec::new())
}

/// Refuses unless the asked page and effect order hold.
pub fn shown(unpack: &mut Unpack) -> io::Result<Vec<u8>> {
    let (id, asked) = (unpack.u64()?, unpack.u64()?);
    let order = (unpack.u64()? == 1).then(|| unpack.u64()).transpose()?;
    let (shown, now) = super::with_doc(id, |doc| {
        (
            super::slides::shown(doc),
            order.map(|_| super::slides::effect_order(doc)),
        )
    })?;
    let shown = shown?;
    if shown != asked {
        return Err(io::Error::other(format!(
            "{}document {id} shows page {shown}, not {asked}",
            ipc::STALE
        )));
    }
    if let (Some(asked), Some(now)) = (order, now.transpose()?)
        && !same_order(id, asked, now)
    {
        return Err(io::Error::other(format!(
            "{}document {id}'s effects moved since the read",
            ipc::STALE
        )));
    }
    Ok(Vec::new())
}

/// Before `request` runs: the document it may change.
pub fn bump(request: u8, payload: &[u8]) -> Option<u64> {
    let changes = matches!(
        request,
        tag::POST_KEY
            | tag::TURN
            | tag::POST_MOUSE
            | tag::GRAPHIC
            | tag::POST_TEXT
            | tag::POST_UNO
            | tag::PASTE
            | tag::CUT
            | tag::COMPLETE_FUNCTION
    );
    let mut unpack = Unpack::new(payload);
    let Ok(id) = unpack.u64() else {
        return None;
    };
    if !changes || request == tag::POST_MOUSE && hover(&mut unpack) {
        return None;
    }
    if kept_out(request, &mut unpack) {
        return None;
    }
    // The colour scheme touches neither the document nor the selection.
    if request == tag::POST_UNO
        && unpack
            .str()
            .is_ok_and(|id| id == "view.theme" || id == "view.tint")
    {
        return None;
    }
    changed(id);
    Some(id)
}

/// Counts a change to document `id`.
pub(super) fn changed(id: u64) {
    if let Some(revision) = state().revisions.get_mut(&id) {
        *revision += 1;
    }
}

/// A key refused before the kernel changes nothing.
fn kept_out(request: u8, unpack: &mut Unpack) -> bool {
    let before = match request {
        tag::POST_KEY => 1,
        tag::TURN => 2,
        _ => return false,
    };
    // Its character, after a turn's step, then the key.
    let read = (0..before).try_for_each(|_| unpack.i64().map(drop));
    read.and_then(|()| unpack.i64())
        .is_ok_and(|key| super::input::allowed(key).is_err())
}

/// A move with no button held changes nothing.
fn hover(unpack: &mut Unpack) -> bool {
    // Kind, x, y, count, buttons; kind 2 is a move.
    let fields: Result<Vec<i64>, _> = (0..5).map(|_| unpack.i64()).collect();
    fields.is_ok_and(|fields| fields[0] == 2 && fields[4] == 0)
}
