//! One background lane per view: inputs first, then tiles (LOK-03).

use std::{
    io,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};

use futures::{StreamExt, channel::mpsc, select_biased};
use gpui::Context;

use super::clock::Picture;
use super::input::{Back, Input};
use super::{Geom, LokError, LokView, TILE_TWIPS};
use crate::{Doc, Rect, Tile, Waiter, Worker};

/// An input slower than this is logged as a warning.
const SLOW_MS: u128 = 100;
/// Scrolling settles this long before syncing visible area.
const VISIBLE_PAUSE: Duration = Duration::from_millis(150);

/// A tile to paint at `key` for `geom`.
pub(super) struct Job {
    pub key: (i32, i32),
    pub geom: Geom,
}

/// What came back from the lane.
pub(super) enum Landed {
    /// Sequence, whether it edits, whether it switched part, outcome.
    Input(u64, bool, bool, (io::Result<Option<Back>>, Option<(u64, u64)>, Picture)),
    Tile(Job, io::Result<Tile>),
    /// Off screen or old by the time its turn came.
    Skipped((i32, i32)),
    /// A deferred visible-area sync failed.
    Visible(io::Error),
}

/// One deferred visible-area update tagged with its epoch.
type Deferred = (u64, Rect, (u32, i32), Instant);

/// The lane's queues.
pub(super) struct Lane {
    inputs: mpsc::UnboundedSender<(u64, Input, Instant)>,
    pub tiles: mpsc::UnboundedSender<Job>,
    visible: mpsc::UnboundedSender<Deferred>,
    visible_epoch: Arc<AtomicU64>,
    pending_visible: Option<(u64, Rect, (u32, i32))>,
    visible_sync: Option<gpui::Task<()>>,
    /// gpui's clock: tests move it.
    clock: gpui::BackgroundExecutor,
    /// When a key last went in.
    typed: Option<Instant>,
}

/// Whether `input` is a hover move without pressed buttons.
fn is_hover(input: &Input) -> bool {
    matches!(input, Input::Mouse(event) if event.kind == 2 && event.buttons == 0)
}

/// Whether `input` needs the latest scroll area before running.
fn needs_visible(input: &Input) -> bool {
    input.edits()
        || matches!(input, Input::Run { .. })
        || matches!(input, Input::Key { key_code, .. } if matches!(key_code & 0x0FFF, 1030 | 1031))
}

/// Drops superseded viewport, hover and sheet-switch inputs.
fn coalesce(batch: Vec<(u64, Input, Instant)>) -> Vec<(u64, Input, Instant)> {
    let mut keep = vec![true; batch.len()];
    let (mut seen_visible, mut seen_hover, mut seen_part) = (false, false, false);
    for (at, (_, input, _)) in batch.iter().enumerate().rev() {
        if is_hover(input) {
            keep[at] = !seen_hover;
            seen_hover = true;
        } else if matches!(input, Input::Visible(..)) {
            keep[at] = !seen_visible;
            seen_visible = true;
        } else if matches!(input, Input::Part(_)) {
            keep[at] = !seen_part;
            seen_part = true;
        } else {
            (seen_visible, seen_hover, seen_part) = (false, false, false);
        }
    }
    batch.into_iter().zip(keep).filter_map(|(item, kept)| kept.then_some(item)).collect()
}

/// Drains deferred visible updates and returns the latest one.
fn drain_visible(queue: &mut mpsc::UnboundedReceiver<Deferred>) -> Option<Deferred> {
    let mut latest = None;
    while let Ok(more) = queue.try_recv() {
        latest = Some(more);
    }
    latest
}

/// Sends one deferred visible update and logs slow calls.
fn run_visible(worker: &mut Worker, doc: &Doc, area: Rect, scale: (u32, i32), sent: Instant) -> io::Result<()> {
    let waited = sent.elapsed().as_millis();
    let outcome = doc.visible_area(worker, area, scale);
    let took = sent.elapsed().as_millis();
    if took > SLOW_MS {
        log::warn!("lok: deferred visible waited {waited}, took {took} ms");
    } else {
        log::debug!("lok: deferred visible waited {waited}, took {took} ms");
    }
    outcome
}

impl Lane {
    /// Queues input `seq`; keys mark the typing time.
    pub(super) fn queue(&mut self, seq: u64, input: Input) {
        if matches!(input, Input::Key { .. } | Input::Text { .. } | Input::Complete { .. } | Input::Turn { key: Some(_), .. }) {
            self.typed = Some(self.clock.now());
        }
        if matches!(input, Input::Visible(..) | Input::Part(_)) {
            self.clear_visible();
        } else if needs_visible(&input)
            && let Some((epoch, area, scale)) = self.pending_visible.take()
        {
            self.visible_sync = None;
            let _ = self.visible.unbounded_send((epoch, area, scale, Instant::now()));
        }
        self.inputs.unbounded_send((seq, input, Instant::now())).expect("the input queue lives with the view");
    }

    /// Defers a scroll-only visible update until scrolling pauses.
    pub(super) fn queue_visible(&mut self, area: Rect, scale: (u32, i32)) {
        let epoch = self.visible_epoch.load(Ordering::SeqCst);
        self.pending_visible = Some((epoch, area, scale));
        let sender = self.visible.clone();
        let live = Arc::clone(&self.visible_epoch);
        let clock = self.clock.clone();
        let sent = Instant::now();
        self.visible_sync = Some(self.clock.spawn(async move {
            clock.timer(VISIBLE_PAUSE).await;
            if live.load(Ordering::SeqCst) == epoch {
                let _ = sender.unbounded_send((epoch, area, scale, sent));
            }
        }));
    }

    /// Cancels any unsent scroll-only visible update.
    pub(super) fn clear_visible(&mut self) -> bool {
        self.visible_epoch.fetch_add(1, Ordering::SeqCst);
        self.visible_sync = None;
        self.pending_visible.take().is_some()
    }
}

impl LokView {
    /// Queues `write` behind the keys; it counts as an edit.
    pub fn write(&mut self, write: impl FnOnce(&mut Worker, &Doc) + Send + 'static) {
        self.send(Input::Write(Box::new(write)));
    }

    /// The parts edits landed on since the last call.
    pub fn take_edited_parts(&mut self) -> std::collections::HashSet<usize> {
        std::mem::take(&mut self.edited_parts)
    }

    /// The last key's time, on gpui's clock.
    pub fn typed_at(&self) -> Option<Instant> {
        self.lane.typed
    }

    /// Starts the lane; it ends with the view.
    pub(super) fn lane((worker, waiter): (Arc<Mutex<Worker>>, Waiter), doc: Doc, wanted: super::reveal::Wanted, cx: &mut Context<Self>) -> Lane {
        let (inputs, mut input_queue) = mpsc::unbounded::<(u64, Input, Instant)>();
        let (tiles, mut tile_queue) = mpsc::unbounded::<Job>();
        let (visible, mut visible_queue) = mpsc::unbounded::<Deferred>();
        let visible_epoch = Arc::new(AtomicU64::new(0));
        let epoch_now = Arc::clone(&visible_epoch);
        let (landing, mut landed) = mpsc::unbounded::<Landed>();
        let front = super::off::Front::of(&worker);
        cx.background_executor()
            .spawn(async move {
                let mut synced: Option<(Rect, (u32, i32))> = None;
                'lane: loop {
                    let done = select_biased! {
                        input = input_queue.next() => {
                            let Some(first) = input else { break };
                            let mut batch = vec![first];
                            // Queued inputs share one hold of the worker.
                            while let Ok(more) = input_queue.try_recv() {
                                batch.push(more);
                            }
                            let batch = coalesce(batch);
                            // A snapshot in the way gives up the worker.
                            let mut held = front.take(|| waiter.hold(&worker));
                            let mut done = Vec::with_capacity(batch.len());
                            for (seq, input, sent) in batch {
                                if matches!(input, Input::Part(_)) {
                                    drain_visible(&mut visible_queue);
                                    synced = None;
                                } else if needs_visible(&input)
                                    && let Some((epoch, area, scale, at)) = drain_visible(&mut visible_queue)
                                    && epoch == epoch_now.load(Ordering::SeqCst)
                                    && synced != Some((area, scale))
                                {
                                    match run_visible(&mut held, &doc, area, scale, at) {
                                        Ok(()) => synced = Some((area, scale)),
                                        Err(error) => done.push(Landed::Visible(error)),
                                    }
                                }
                                let shown = match &input {
                                    Input::Visible(area, scale) => {
                                        drain_visible(&mut visible_queue);
                                        Some((*area, *scale))
                                    }
                                    _ => None,
                                };
                                let (waited, edits, kind) = (sent.elapsed().as_millis(), input.edits(), input.kind());
                                let switched = matches!(input, Input::Part(_));
                                let outcome = super::input::run(&mut held, &doc, input);
                                if let Some(shown) = shown && outcome.0.is_ok() {
                                    synced = Some(shown);
                                }
                                let took = sent.elapsed().as_millis();
                                if took > SLOW_MS {
                                    log::warn!("lok: input {seq} {kind} waited {waited}, took {took} ms");
                                } else {
                                    log::debug!("lok: input {seq} {kind} waited {waited}, took {took} ms");
                                }
                                done.push(Landed::Input(seq, edits, switched, outcome));
                            }
                            done
                        }
                        job = tile_queue.next() => {
                            let Some(job) = job else { break };
                            let still = {
                                let wanted = super::reveal::wanted(&wanted);
                                wanted.0 == job.geom && wanted.1.contains(&job.key)
                            };
                            vec![if !still {
                                log::debug!("lok: tile job {:?} skipped", job.key);
                                Landed::Skipped(job.key)
                            } else {
                                let started = Instant::now();
                                let side = job.geom.tile_pixels();
                                let (x, y) = (job.key.0 * TILE_TWIPS, job.key.1 * TILE_TWIPS);
                                // Another tab's snapshot gives way to it too.
                                let mut held = front.take(|| waiter.hold(&worker));
                                let waited = started.elapsed().as_millis();
                                let tile = doc.paint_tile(&mut held, (x, y, TILE_TWIPS, TILE_TWIPS), (side, side));
                                drop(held);
                                let key = job.key;
                                log::debug!("lok: tile {key:?} in {} ms, {waited} waiting for the worker", started.elapsed().as_millis());
                                Landed::Tile(job, tile)
                            }]
                        }
                        shown = visible_queue.next() => {
                            let Some(first) = shown else { break };
                            let (epoch, area, scale, sent) = drain_visible(&mut visible_queue).unwrap_or(first);
                            if epoch != epoch_now.load(Ordering::SeqCst) || synced == Some((area, scale)) {
                                continue;
                            }
                            let mut held = front.take(|| waiter.hold(&worker));
                            match run_visible(&mut held, &doc, area, scale, sent) {
                                Ok(()) => {
                                    synced = Some((area, scale));
                                    continue;
                                }
                                Err(error) => vec![Landed::Visible(error)],
                            }
                        }
                    };
                    for done in done {
                        if landing.unbounded_send(done).is_err() {
                            break 'lane;
                        }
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
            visible,
            visible_epoch,
            pending_visible: None,
            visible_sync: None,
            clock: cx.background_executor().clone(),
            typed: None,
        }
    }

    pub(super) fn take_landed(&mut self, batch: Vec<Landed>, cx: &mut Context<Self>) {
        let mut reported = false;
        for landed in batch {
            match landed {
                Landed::Input(seq, edits, switched, outcome) => {
                    self.applied = self.applied.max(seq);
                    // Same tile keys, another slide or sheet.
                    if switched {
                        self.invalidate(cx);
                    }
                    let (outcome, read, picture) = outcome;
                    // The kernel said nothing changed.
                    let kept = matches!(&outcome, Err(error) if crate::is_nothing(error));
                    self.edited += u64::from(edits && !kept);
                    let now = read.map(|(rev, _)| rev);
                    // Its invalidations are still on their way.
                    let ahead = read.map_or(0, |(_, generation)| generation);
                    self.awaited = self.awaited.max(ahead);
                    // A plain key took nothing; the menu may return.
                    let taken = matches!(outcome, Ok(Some(Back::Completed(true))));
                    self.completion.landed(seq, if taken { now } else { None });
                    if edits {
                        self.clock.landed(seq, picture);
                    }
                    if edits && !kept {
                        // Turns before it in this batch already moved `part`.
                        self.edited_parts.insert(self.part);
                        self.states.edited(now, self.doc.rev);
                    }
                    self.seen_revision(now.unwrap_or(0));
                    match outcome {
                        Ok(Some(Back::Copied(copied))) => {
                            self.copied = Some(copied);
                            self.light_ants();
                        }
                        Ok(Some(Back::Shown(part))) if part != self.part => {
                            // The worker turned in order.
                            self.part = part;
                            self.invalidate(cx);
                        }
                        Ok(Some(Back::Shown(_) | Back::Completed(_))) => {}
                        Ok(None) => {}
                        Err(error) if crate::is_nothing(&error) => log::info!("lok: the kernel changed nothing"),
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
                Landed::Visible(error) => {
                    log::error!("lok: visible sync failed ({:?})", error.kind());
                    cx.emit(LokError(error.to_string()));
                }
            }
        }
        self.unreported |= reported;
        self.repaint(cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Mouse;

    fn hover(x: i32) -> Input {
        Input::Mouse(Mouse { kind: 2, x, y: 0, count: 1, buttons: 0, modifiers: 0 })
    }

    fn click(kind: i32, x: i32) -> Input {
        Input::Mouse(Mouse { kind, x, y: 0, count: 1, buttons: 1, modifiers: 0 })
    }

    fn visible(y: i32) -> Input {
        Input::Visible((0, y, 1000, 1000), (256, 3840))
    }

    #[test]
    fn coalesce_drops_stale_visible_hover_and_part_without_reordering_barriers() {
        let now = Instant::now();
        let batch = vec![
            (1, visible(100), now),
            (2, hover(10), now),
            (3, visible(200), now),
            (4, hover(20), now),
            (5, visible(300), now),
            (6, click(0, 50), now),
            (7, click(2, 60), now),
            (8, click(2, 70), now),
            (9, click(1, 70), now),
            (10, Input::Part(1), now),
            (11, hover(30), now),
            (12, Input::Part(2), now),
            (13, Input::Part(3), now),
        ];
        let kept: Vec<(u64, &str)> = coalesce(batch).into_iter().map(|(seq, input, _)| (seq, input.kind())).collect();
        assert_eq!(
            kept,
            vec![
                (4, "mouse"),
                (5, "visible"),
                (6, "mouse"),
                (7, "mouse"),
                (8, "mouse"),
                (9, "mouse"),
                (11, "mouse"),
                (13, "part"),
            ]
        );
    }

    #[test]
    fn needs_visible_matches_edits_commands_and_page_keys_only() {
        assert!(!needs_visible(&hover(10)));
        assert!(!needs_visible(&click(0, 10)));
        assert!(!needs_visible(&Input::Part(1)));
        assert!(!needs_visible(&Input::Key { char_code: 0, key_code: 1024 }));
        assert!(needs_visible(&Input::Key { char_code: 0, key_code: 1030 }));
        assert!(needs_visible(&Input::Key { char_code: 0, key_code: 1031 }));
        assert!(needs_visible(&Input::Text { text: "a".into(), ends: true }));
        assert!(needs_visible(&Input::Run { commands: Vec::new(), at: None }));
    }
}
