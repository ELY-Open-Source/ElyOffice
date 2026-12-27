//! One background lane per view: inputs first, then tiles (LOK-03).

use std::{
    io,
    sync::{Arc, Mutex},
    time::Instant,
};

use futures::{StreamExt, channel::mpsc, select_biased};
use gpui::Context;

use super::clock::Picture;
use super::input::{Back, Input};
use super::{Geom, LokError, LokView, TILE_TWIPS};
use crate::{Doc, Tile, Waiter, Worker};

/// An input slower than this is logged as a warning.
const SLOW_MS: u128 = 100;

/// A tile to paint at `key` for `geom`.
pub(super) struct Job {
    pub key: (i32, i32),
    pub geom: Geom,
}

/// What came back from the lane.
pub(super) enum Landed {
    /// Sequence, edits, send time if switched, outcome.
    Input(
        u64,
        bool,
        Option<Instant>,
        (io::Result<Option<Back>>, super::input::Read, Picture),
    ),
    Tile(Job, io::Result<Tile>),
    /// Off screen or old by the time its turn came.
    Skipped((i32, i32)),
}

/// The lane's two queues.
pub(super) struct Lane {
    inputs: mpsc::UnboundedSender<(u64, Input, Instant)>,
    pub tiles: mpsc::UnboundedSender<Job>,
    /// gpui's clock: tests move it.
    clock: gpui::BackgroundExecutor,
    /// When a key last went in.
    typed: Option<Instant>,
}

/// Whether `input` is a pointer move with no button held.
fn is_hover(input: &Input) -> bool {
    matches!(input, Input::Mouse(event) if event.kind == 2 && event.buttons == 0)
}

/// An area's scale, and whether it waits for tiles.
type Area = ((u32, i32), bool);

fn area(input: &Input) -> Option<Area> {
    match input {
        Input::Visible(_, scale) => Some((*scale, false)),
        Input::Scrolled(_, scale) => Some((*scale, true)),
        _ => None,
    }
}

/// Drops areas the next same-scale area replaces, and replaced hovers.
fn coalesce(batch: Vec<(u64, Input, Instant)>) -> Vec<(u64, Input, Instant)> {
    let mut keep = vec![true; batch.len()];
    let mut next: Option<Area> = None;
    let mut hover = false;
    for (at, (_, input, _)) in batch.iter().enumerate().rev() {
        if let Some((scale, waits)) = area(input) {
            // A scroll never replaces an area sent at once.
            keep[at] =
                !next.is_some_and(|(later, later_waits)| later == scale && (waits || !later_waits));
            next = Some((scale, waits));
        } else if is_hover(input) {
            // A hover reads the area before it.
            keep[at] = !hover;
            (next, hover) = (None, true);
        } else {
            (next, hover) = (None, false);
        }
    }
    batch
        .into_iter()
        .zip(keep)
        .filter_map(|(item, kept)| kept.then_some(item))
        .collect()
}

/// What the lane does next.
enum Event {
    Input(Option<(u64, Input, Instant)>),
    Tile(Option<Job>),
    Slot,
}

/// Whether the view still wants `job`'s tile.
fn still(wanted: &super::reveal::Wanted, job: &Job) -> bool {
    let wanted = super::reveal::wanted(wanted);
    wanted.0 == job.geom && wanted.1.contains(&job.key)
}

/// Paints `job`'s tile and logs its time.
fn paint(held: &mut Worker, doc: &Doc, job: Job, started: Instant) -> Landed {
    let waited = started.elapsed().as_millis();
    let side = job.geom.tile_pixels();
    let (x, y) = (job.key.0 * TILE_TWIPS, job.key.1 * TILE_TWIPS);
    let tile = doc.paint_tile(held, (x, y, TILE_TWIPS, TILE_TWIPS), (side, side));
    log::debug!(
        "lok: tile {:?} in {} ms, {waited} waiting for the worker",
        job.key,
        started.elapsed().as_millis()
    );
    Landed::Tile(job, tile)
}

/// Runs one input and logs its wait.
fn run_one(held: &mut Worker, doc: &Doc, (seq, input, sent): (u64, Input, Instant)) -> Landed {
    let (waited, edits, kind) = (sent.elapsed().as_millis(), input.edits(), input.kind());
    let asked = match input {
        Input::Part(part) => Some(part),
        _ => None,
    };
    let outcome = super::input::run(held, doc, input);
    let switched = switched(asked, &outcome.0).then_some(sent);
    let took = sent.elapsed().as_millis();
    if took > SLOW_MS {
        log::warn!("lok: input {seq} {kind} waited {waited}, took {took} ms");
    } else {
        log::debug!("lok: input {seq} {kind} waited {waited}, took {took} ms");
    }
    Landed::Input(seq, edits, switched, outcome)
}

/// Whether the kernel left another part for the asked one.
pub(super) fn switched(asked: Option<usize>, outcome: &io::Result<Option<Back>>) -> bool {
    asked.is_some_and(|part| matches!(outcome, Ok(Some(Back::Sheet(before, shown))) if *shown == part && before != shown))
}

/// Runs coalesced inputs, holding any trailing scroll in `slot`.
fn run_batch<S, O>(
    state: &mut S,
    batch: Vec<(u64, Input, Instant)>,
    slot: &mut Option<(u64, Input, Instant)>,
    mut run: impl FnMut(&mut S, (u64, Input, Instant)) -> O,
    mut send: impl FnMut(O) -> bool,
) -> bool {
    let mut full = Vec::with_capacity(batch.len() + usize::from(slot.is_some()));
    if let Some(waiting) = slot.take() {
        full.push(waiting);
    }
    full.extend(batch);
    for item in coalesce(full) {
        if matches!(item.1, Input::Scrolled(..)) {
            *slot = Some(item);
            continue;
        }
        // What it means may hang on the area.
        if let Some(waiting) = slot.take()
            && !send(run(state, waiting))
        {
            return false;
        }
        if !send(run(state, item)) {
            return false;
        }
    }
    true
}

/// Slot turn: queued inputs, then tiles, then slot.
fn slot_turn<S, O>(
    state: &mut S,
    input_queue: &mut mpsc::UnboundedReceiver<(u64, Input, Instant)>,
    tile_queue: &mut mpsc::UnboundedReceiver<Job>,
    slot: &mut Option<(u64, Input, Instant)>,
    mut run_input: impl FnMut(&mut S, (u64, Input, Instant)) -> O,
    mut run_tile: impl FnMut(&mut S, Job) -> O,
    mut send: impl FnMut(O) -> bool,
) -> bool {
    let mut batch = Vec::new();
    while let Ok(more) = input_queue.try_recv() {
        batch.push(more);
    }
    if !batch.is_empty() {
        return run_batch(state, batch, slot, run_input, send);
    }
    // Waiting tiles land one by one; inputs cut in.
    while let Ok(job) = tile_queue.try_recv() {
        if !send(run_tile(state, job)) {
            return false;
        }
        while let Ok(more) = input_queue.try_recv() {
            batch.push(more);
        }
        if !batch.is_empty() {
            return run_batch(state, batch, slot, run_input, send);
        }
    }
    match slot.take() {
        Some(waiting) => send(run_input(state, waiting)),
        None => true,
    }
}

impl Lane {
    /// Queues input `seq`; keys mark the typing time.
    pub(super) fn queue(&mut self, seq: u64, input: Input) {
        if matches!(
            input,
            Input::Key { .. }
                | Input::Text { .. }
                | Input::Complete { .. }
                | Input::Turn { key: Some(_), .. }
        ) {
            self.typed = Some(self.clock.now());
        }
        self.inputs
            .unbounded_send((seq, input, Instant::now()))
            .expect("the input queue lives with the view");
    }
}

impl LokView {
    /// Queues `write`; it counts if it says it wrote.
    pub fn write(&mut self, write: impl FnOnce(&mut Worker, &Doc) -> bool + Send + 'static) {
        self.send(Input::Write(Box::new(write)));
    }

    /// The parts edits landed on since the last call.
    pub fn take_edited_parts(&mut self) -> std::collections::HashSet<usize> {
        std::mem::take(&mut self.edited_parts)
    }

    /// Whether an edit since then could reach every part.
    pub fn take_edited_all(&mut self) -> bool {
        std::mem::take(&mut self.edited_all)
    }

    /// Now, on gpui's clock.
    pub(super) fn now(&self) -> Instant {
        self.lane.clock.now()
    }

    /// The last key's time, on gpui's clock.
    pub fn typed_at(&self) -> Option<Instant> {
        self.lane.typed
    }

    /// Starts the lane; it ends with the view.
    pub(super) fn lane(
        (worker, waiter): (Arc<Mutex<Worker>>, Waiter),
        doc: Doc,
        wanted: super::reveal::Wanted,
        cx: &mut Context<Self>,
    ) -> Lane {
        let (inputs, mut input_queue) = mpsc::unbounded::<(u64, Input, Instant)>();
        let (tiles, mut tile_queue) = mpsc::unbounded::<Job>();
        let (landing, mut landed) = mpsc::unbounded::<Landed>();
        let front = super::off::Front::of(&worker);
        cx.background_executor()
            .spawn(async move {
                // A scroll's area, run once inputs and tiles are done.
                let mut slot: Option<(u64, Input, Instant)> = None;
                'lane: loop {
                    let event = match slot.is_some() {
                        true => select_biased! {
                            input = input_queue.next() => Event::Input(input),
                            job = tile_queue.next() => Event::Tile(job),
                            default => Event::Slot,
                        },
                        false => select_biased! {
                            input = input_queue.next() => Event::Input(input),
                            job = tile_queue.next() => Event::Tile(job),
                        },
                    };
                    let open = match event {
                        Event::Slot => {
                            let mut held = front.take(|| waiter.hold(&worker));
                            slot_turn(
                                &mut *held,
                                &mut input_queue,
                                &mut tile_queue,
                                &mut slot,
                                |held, item| run_one(held, &doc, item),
                                |held, job| match still(&wanted, &job) {
                                    true => paint(held, &doc, job, Instant::now()),
                                    false => {
                                        log::debug!("lok: tile job {:?} skipped", job.key);
                                        Landed::Skipped(job.key)
                                    }
                                },
                                |item| landing.unbounded_send(item).is_ok(),
                            )
                        }
                        Event::Input(input) => {
                            let Some(first) = input else { break };
                            let mut batch = vec![first];
                            // Queued inputs share one hold of the worker.
                            while let Ok(more) = input_queue.try_recv() {
                                batch.push(more);
                            }
                            // A snapshot in the way gives up the worker.
                            let mut held = front.take(|| waiter.hold(&worker));
                            run_batch(
                                &mut *held,
                                batch,
                                &mut slot,
                                |held, item| run_one(held, &doc, item),
                                |item| landing.unbounded_send(item).is_ok(),
                            )
                        }
                        Event::Tile(job) => {
                            let Some(job) = job else { break };
                            let started = Instant::now();
                            let item = if !still(&wanted, &job) {
                                log::debug!("lok: tile job {:?} skipped", job.key);
                                Landed::Skipped(job.key)
                            } else {
                                // Another tab's snapshot gives way to it too.
                                let mut held = front.take(|| waiter.hold(&worker));
                                paint(&mut held, &doc, job, started)
                            };
                            landing.unbounded_send(item).is_ok()
                        }
                    };
                    if !open {
                        break 'lane;
                    }
                }
            })
            .detach();
        cx.spawn(async move |this, cx| {
            while let Some(first) = landed.next().await {
                let mut batch = vec![first];
                while let Ok(more) = landed.try_recv() {
                    batch.push(more);
                }
                let taken = this.update(cx, |view, cx| view.take_landed(batch, cx));
                if taken.is_err() {
                    break;
                }
            }
        })
        .detach();
        Lane {
            inputs,
            tiles,
            clock: cx.background_executor().clone(),
            typed: None,
        }
    }

    pub(super) fn take_landed(&mut self, batch: Vec<Landed>, cx: &mut Context<Self>) {
        let mut reported = false;
        for landed in batch {
            match landed {
                Landed::Input(seq, edits, switched, outcome) => {
                    self.applied = seq;
                    // Same tile keys, another slide or sheet.
                    if switched.is_some() {
                        self.invalidate(cx);
                    }
                    match (self.switching, switched) {
                        // A later ask may stay put; keep this switch's time.
                        (Some((asked, _)), at) if asked > seq => self.passed = at.or(self.passed),
                        // Old part's tiles landed first; time the new one.
                        (Some((_, since)), Some(_)) => {
                            (self.filling, self.landed, self.switching, self.passed) =
                                (Some(since), false, None, None);
                        }
                        // Stayed: time a displaced switch; a miss times nothing.
                        (Some(_), None) => {
                            let missed = matches!(&outcome.0, Ok(Some(Back::Shown(shown) | Back::Sheet(_, shown))) if *shown != self.part);
                            match self.passed.take() {
                                Some(at) => (self.filling, self.landed) = (Some(at), false),
                                None if missed => (self.filling, self.landed) = (None, true),
                                None => {}
                            }
                            self.switching = None;
                        }
                        (None, Some(_)) => self.landed = false,
                        (None, None) => {}
                    }
                    let (outcome, read, picture) = outcome;
                    // The kernel said nothing changed, or refused a stale read.
                    let kept = matches!(&outcome, Err(error) if crate::is_nothing(error) || crate::is_stale(error));
                    self.edited += u64::from(edits && !kept);
                    let now = read.map(|(rev, ..)| rev);
                    // Its invalidations and events are still on their way.
                    let (ahead, heard) =
                        read.map_or((0, 0), |(_, generation, heard)| (generation, heard));
                    self.awaited = self.awaited.max(ahead);
                    if heard > self.heard.0 {
                        self.heard.1.push((seq, heard));
                    }
                    // A plain key took nothing; the menu may return.
                    let taken = matches!(outcome, Ok(Some(Back::Completed(true))));
                    // A draft's hints wait for its own report too.
                    let read_back = taken || seq == self.drafting.1;
                    self.completion
                        .landed(seq, if read_back { now } else { None });
                    if edits {
                        self.clock.landed(seq, picture);
                    }
                    if edits && !kept {
                        // Turns before it in this batch already moved `part`.
                        self.edited_parts.insert(self.part);
                        self.edited_all |= seq <= self.replacing_all;
                        self.states.edited(now, self.doc.rev);
                    }
                    self.seen_revision(now.unwrap_or(0));
                    match outcome {
                        Ok(Some(Back::First(tile))) => self.finish_first(tile, cx),
                        Ok(Some(Back::Copied)) => self.light_ants(),
                        Ok(Some(Back::Shown(part) | Back::Sheet(_, part))) if part != self.part => {
                            // The worker turned in order.
                            self.stop_moving();
                            self.part = part;
                            self.invalidate(cx);
                        }
                        Ok(Some(Back::Shown(_) | Back::Sheet(..) | Back::Completed(_))) => {}
                        Ok(None) => {}
                        Err(error) if crate::is_nothing(&error) => {
                            log::info!("lok: the kernel changed nothing")
                        }
                        Err(error) => {
                            log::error!("lok: input failed ({:?})", error.kind());
                            cx.emit(LokError(error.to_string()));
                        }
                    }
                    reported = true;
                }
                Landed::Tile(job, tile) => self.finish_tile(job.key, job.geom, tile, cx),
                Landed::Skipped(key) => {
                    self.fetching.remove(&key);
                }
            }
        }
        self.unreported |= reported;
        self.repaint(cx);
    }
}

impl LokView {
    /// Whether something read-only covers the document.
    pub fn cover(&mut self, covered: bool) {
        self.covered = covered;
    }

    /// Queues `input` in order; edits mark the view pending.
    pub(super) fn send(&mut self, input: Input) {
        if self.covered && !input.reaches_covered() {
            // Whoever sent it should have refused, saying so.
            return log::error!("lok: {} dropped, its document is covered", input.kind());
        }
        self.see_ants(&input);
        // An edit, key or click lets go of Back's hold.
        let active = input.edits()
            || matches!(
                input,
                Input::Key { .. } | Input::Mouse(crate::Mouse { kind: 0, .. })
            );
        self.holding &= !active;
        if active || matches!(input, Input::Visible(..) | Input::Scrolled(..)) {
            self.resume_paints();
        }
        self.sent += 1;
        if input.edits() {
            self.last_edit = self.sent;
            self.clock.sent(self.sent, input.kind());
        }
        if input.replaces_all() {
            self.replacing_all = self.sent;
        }
        self.lane.queue(self.sent, input);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Mouse;

    fn hover(x: i32) -> Input {
        Input::Mouse(Mouse {
            kind: 2,
            x,
            y: 0,
            count: 1,
            buttons: 0,
            modifiers: 0,
        })
    }

    fn click(kind: i32, x: i32) -> Input {
        Input::Mouse(Mouse {
            kind,
            x,
            y: 0,
            count: 1,
            buttons: 1,
            modifiers: 0,
        })
    }

    fn visible(y: i32) -> Input {
        Input::Visible((0, y, 1000, 1000), (256, 3840))
    }

    fn scrolled(y: i32) -> Input {
        Input::Scrolled((0, y, 1000, 1000), (256, 3840))
    }

    fn kept(batch: Vec<(u64, Input)>) -> Vec<u64> {
        let now = Instant::now();
        coalesce(
            batch
                .into_iter()
                .map(|(seq, input)| (seq, input, now))
                .collect(),
        )
        .into_iter()
        .map(|(seq, ..)| seq)
        .collect()
    }

    #[test]
    fn every_input_but_a_later_area_keeps_the_area_before_it() {
        let key = Input::Key {
            char_code: 0,
            key_code: 1031,
        };
        let batch = vec![
            (1, scrolled(100)),
            (2, hover(10)),
            (3, scrolled(200)),
            (4, key),
            (5, scrolled(300)),
            (6, scrolled(400)),
            (7, click(0, 50)),
            (8, Input::Part(1)),
            (9, hover(20)),
            (10, hover(30)),
        ];
        assert_eq!(
            kept(batch),
            [1, 2, 3, 4, 6, 7, 8, 10],
            "the hover reads area 1, the key area 3; only 5 and 9 are replaced"
        );
    }

    #[test]
    fn a_scroll_replaces_only_a_scroll() {
        assert_eq!(
            kept(vec![(1, visible(100)), (2, scrolled(200))]),
            [1, 2],
            "an area sent at once stays"
        );
        assert_eq!(kept(vec![(1, scrolled(100)), (2, visible(200))]), [2]);
        assert_eq!(kept(vec![(1, visible(100)), (2, visible(200))]), [2]);
    }

    #[test]
    fn an_area_at_another_scale_is_kept() {
        let zoomed = |scale| Input::Visible((0, 0, 1000, 1000), scale);
        assert_eq!(
            kept(vec![(1, zoomed((256, 3840))), (2, zoomed((256, 1920)))]),
            [1, 2]
        );
    }

    #[test]
    fn a_zoom_queued_while_the_slot_waited_runs_before_tiles() {
        let (in_tx, mut in_rx) = mpsc::unbounded();
        let (tile_tx, mut tile_rx) = mpsc::unbounded();
        let now = Instant::now();
        let mut slot = Some((1, scrolled(100), now));
        // Zoom and tile arrived while waiting for lock.
        in_tx
            .unbounded_send((2, Input::Visible((0, 0, 1000, 1000), (256, 1920)), now))
            .expect("sends");
        tile_tx
            .unbounded_send(Job {
                key: (0, 0),
                geom: Geom {
                    zoom: 2.0,
                    dpi: 1.0,
                },
            })
            .expect("sends");
        let mut order = Vec::new();
        assert!(slot_turn(
            &mut (),
            &mut in_rx,
            &mut tile_rx,
            &mut slot,
            |_, (seq, ..)| format!("in:{seq}"),
            |_, job| format!("tile:{:?}", job.key),
            |event| {
                order.push(event);
                true
            },
        ));
        assert_eq!(
            order,
            ["in:1", "in:2"],
            "queued inputs run before any new-scale tiles"
        );
        assert!(
            tile_rx.try_recv().is_ok(),
            "the new-scale tile waits for the next turn"
        );
        assert!(slot.is_none());
    }

    #[test]
    fn tiles_queued_while_the_slot_waited_land_before_the_scroll_runs() {
        let (in_tx, mut in_rx) = mpsc::unbounded();
        let (tile_tx, mut tile_rx) = mpsc::unbounded();
        let now = Instant::now();
        let mut slot = Some((1, scrolled(100), now));
        tile_tx
            .unbounded_send(Job {
                key: (0, 0),
                geom: Geom {
                    zoom: 1.0,
                    dpi: 1.0,
                },
            })
            .expect("sends");
        let landed = std::cell::RefCell::new(Vec::<String>::new());
        let saw_tile_before_scroll = std::cell::Cell::new(false);
        assert!(slot_turn(
            &mut (),
            &mut in_rx,
            &mut tile_rx,
            &mut slot,
            |_, (seq, ..)| {
                // Tiles must already be delivered before slow sync starts.
                saw_tile_before_scroll
                    .set(landed.borrow().iter().any(|item| item == "tile:(0, 0)"));
                format!("in:{seq}")
            },
            |_, job| format!("tile:{:?}", job.key),
            |event| {
                landed.borrow_mut().push(event);
                true
            },
        ));
        let _ = in_tx;
        assert!(
            saw_tile_before_scroll.get(),
            "tile was held behind the slow scroll sync"
        );
        assert_eq!(*landed.borrow(), ["tile:(0, 0)", "in:1"]);
    }

    #[test]
    fn a_zoom_arriving_while_a_tile_paints_runs_before_the_next_tile() {
        let (in_tx, mut in_rx) = mpsc::unbounded();
        let (tile_tx, mut tile_rx) = mpsc::unbounded();
        let now = Instant::now();
        let mut slot = Some((1, scrolled(100), now));
        let at = |x, zoom| Job {
            key: (x, 0),
            geom: Geom { zoom, dpi: 1.0 },
        };
        tile_tx.unbounded_send(at(0, 1.0)).expect("sends");
        tile_tx.unbounded_send(at(1, 1.0)).expect("sends");
        let mut order = Vec::new();
        assert!(slot_turn(
            &mut (),
            &mut in_rx,
            &mut tile_rx,
            &mut slot,
            |_, (seq, ..)| format!("in:{seq}"),
            |_, job| {
                // The user zooms while the first tile paints.
                if job.key == (0, 0) {
                    in_tx
                        .unbounded_send((2, Input::Visible((0, 0, 1000, 1000), (256, 1920)), now))
                        .expect("sends");
                    tile_tx.unbounded_send(at(2, 2.0)).expect("sends");
                }
                format!("tile:{:?}", job.key)
            },
            |event| {
                order.push(event);
                true
            },
        ));
        assert_eq!(
            order,
            ["tile:(0, 0)", "in:1", "in:2"],
            "the zoom runs before later tiles"
        );
        assert_eq!(tile_rx.try_recv().expect("waits").key, (1, 0));
    }
}
