//! Recovery points of open documents, back after crashes (§6.3).

use std::{
    collections::{HashMap, VecDeque},
    io,
    path::{Path, PathBuf},
    time::{Duration, SystemTime},
};

use ely_files::{Crash, Marker, Recovery, Turns};
use ely_gpui_component::primitives::Severity;
use gpui::{AppContext as _, AsyncApp, Context, WeakEntity};
use serde::{Deserialize, Serialize};

use crate::{Engine, Host, Tabs as _, text};

/// Input stops a tab's points this long at most (C06.5).
const GIVES_WAY_FOR: Duration = Duration::from_secs(60);

mod disk;
mod fit;
mod index;
mod reopen;
mod slot;

use disk::{prune, read_index, remove, write_index, write_point};
use slot::Slot;

/// What reopening a slot needs, kept beside its points.
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Kept {
    slot: String,
    name: String,
    format: String,
    sealed: bool,
    /// Not reopened yet; a clean end keeps it.
    #[serde(default)]
    held: bool,
}

/// The app's recovery: marker, slots, what a crash left.
pub struct Keeping {
    dir: PathBuf,
    crash: Option<Crash>,
    slots: HashMap<u64, Slot>,
    crashed: Vec<Kept>,
    /// Copies opening from points: path, point time, old slot.
    reopening: Vec<(PathBuf, SystemTime, Kept)>,
    /// Slots that could not reopen; kept for a later start.
    held: Vec<Kept>,
    /// When the last point was written.
    pub(crate) last: Option<SystemTime>,
    /// The index on disk is behind; the failure shown.
    behind: Option<String>,
    /// An index write runs; another follows it if asked.
    flushing: bool,
    flush_again: bool,
    /// Orders the index writes: the newest lands last.
    turns: Turns,
}

impl Keeping {
    /// Takes the marker; a crash leaves its slots to reopen.
    pub fn start(app: ely_platform::AppId) -> io::Result<Self> {
        Self::start_in(ely_platform::data_dir(app).map_err(io::Error::other)?)
    }

    /// Recovery kept in `dir`, for tests.
    #[cfg(any(test, feature = "test-support"))]
    pub fn in_folder(dir: PathBuf) -> io::Result<Self> {
        Self::start_in(dir)
    }

    /// Points being written now, for tests.
    #[cfg(feature = "test-support")]
    pub fn writing(&self) -> usize {
        self.slots.values().filter(|slot| slot.writing).count()
    }

    /// Tabs refused for size now, for tests.
    #[cfg(feature = "test-support")]
    pub fn refused(&self) -> usize {
        self.slots
            .values()
            .filter(|slot| slot.refused.is_some())
            .count()
    }

    fn start_in(dir: PathBuf) -> io::Result<Self> {
        let marker = Crash::check(&dir, ely_files::alive)?;
        log::info!("recovery: the last run ended {marker:?}");
        let listed = read_index(&dir)?;
        let crashed = match marker {
            Marker::Crashed => listed,
            // A clean end keeps only what never reopened.
            Marker::Clean | Marker::Discarded => {
                let held: Vec<Kept> = listed.into_iter().filter(|kept| kept.held).collect();
                prune(&dir.join("recovery"), &held)?;
                held
            }
        };
        let crash = Crash::open(&dir, std::process::id())?;
        let (reopening, held) = (Vec::new(), Vec::new());
        Ok(Self {
            dir,
            crash: Some(crash),
            slots: HashMap::new(),
            crashed,
            reopening,
            held,
            last: None,
            behind: None,
            flushing: false,
            flush_again: false,
            turns: Turns::default(),
        })
    }

    /// A clean quit: the next start finds nothing to recover.
    pub fn end(&mut self) {
        if let Some(crash) = self.crash.take()
            && let Err(error) = crash.close()
        {
            log::error!(
                "recovery: the clean-quit mark failed: {}",
                ely_lok::logged(&error)
            );
        }
    }

    /// Tab `id` saved `bytes`; a refused slot measures by them.
    pub(crate) fn saved(&mut self, id: u64, bytes: u64) {
        let Some(slot) = self.slots.get_mut(&id) else {
            return;
        };
        slot.stopped = None;
        if let Some(refused) = slot.refused.as_mut() {
            *refused = bytes;
        }
    }

    fn folder(&self, slot: &str) -> PathBuf {
        self.dir.join("recovery").join(slot)
    }

    /// Writes the index now, after any write in flight.
    fn save_index(&self) -> io::Result<()> {
        let (path, bytes) = self.index()?;
        let turn = self.turns.take();
        let wrote = self.turns.write(turn, || write_index(&path, &bytes));
        wrote.expect("this thread took the newest turn")
    }

    /// The index file and what it should hold now.
    fn index(&self) -> io::Result<(PathBuf, Vec<u8>)> {
        let waiting = self
            .reopening
            .iter()
            .map(|(_, _, kept)| kept)
            .chain(&self.held);
        let waiting = waiting.map(|kept| Kept {
            held: true,
            ..kept.clone()
        });
        let slots = self.slots.values().map(|slot| slot.kept.clone());
        let kept: Vec<Kept> = slots
            .chain(self.crashed.iter().cloned())
            .chain(waiting)
            .collect();
        let bytes = serde_json::to_vec(&kept).map_err(io::Error::other)?;
        Ok((self.dir.join("recovery").join("index.json"), bytes))
    }
}

/// A slot taken from a released tab, waiting to reopen.
pub struct Taken(Kept, String);

/// When recovery points are written and crashes come back.
pub trait Recovering: Host {
    /// From the app's window, never its tests.
    fn start_recovery(&mut self, cx: &mut Context<Self>) {
        let shared = self.core().shared.clone();
        // The app's first window starts it; later ones share.
        if !std::mem::replace(&mut shared.get_mut().recovering, true) {
            match Keeping::start(Self::KIND.app) {
                Ok(keeping) => shared.get_mut().keeping = Some(keeping),
                Err(error) => {
                    log::error!("recovery: off for this run: {}", ely_lok::logged(&error));
                    shared.get_mut().recovery_off = Some(error.to_string());
                }
            }
        }
        Self::keep_points_every(cx);
        cx.on_app_quit(|host, cx| {
            let shared = host.core().shared.clone();
            // A write still in flight must not be the last.
            if let Some(keeping) = shared.get().keeping.as_ref()
                && let Err(error) = keeping.save_index()
            {
                log::error!(
                    "recovery: the index is not saved at quit: {}",
                    ely_lok::logged(&error)
                );
            }
            // A system end skips asking: unsaved tabs keep points.
            let me = cx.entity_id();
            let others = shared
                .hosts()
                .into_iter()
                .filter(|other| other.entity_id() != me);
            let others = others
                .collect::<Vec<_>>()
                .into_iter()
                .any(|other| other.read(cx).core().tabs.iter().any(|tab| tab.dirty(cx)));
            if others || host.core().tabs.iter().any(|tab| tab.dirty(cx)) {
                log::warn!("recovery: quit with unsaved tabs; points stay");
            } else if let Some(keeping) = shared.get_mut().keeping.as_mut() {
                keeping.end();
            }
            async {}
        })
        .detach();
    }

    /// Ticks every ten seconds for the window's life.
    fn keep_points_every(cx: &mut Context<Self>) {
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            loop {
                cx.background_executor().timer(Duration::from_secs(2)).await;
                if this.update(cx, |host, cx| host.keep_points(cx)).is_err() {
                    break;
                }
                cx.background_executor()
                    .timer(Recovery::INTERVAL - Duration::from_secs(2))
                    .await;
            }
        })
        .detach();
    }

    /// Reopens what a crash left, then owes a round.
    fn keep_points(&mut self, cx: &mut Context<Self>) {
        // An idle engine reports no error when it ends.
        crate::Stopping::check_engine(self, cx);
        let off = self.core().shared.get_mut().recovery_off.take();
        if let Some(error) = off {
            self.toast_unlogged(
                text(cx, "office.recovery.off", &[("error", &error)]),
                Severity::Danger,
                cx,
            );
        }
        let (stopped, behind) = {
            let shared = self.core().shared.get();
            (
                shared.stopped.is_some(),
                shared
                    .keeping
                    .as_ref()
                    .is_some_and(|keeping| keeping.behind.is_some()),
            )
        };
        if stopped {
            return;
        }
        if behind {
            self.flush_index(cx);
        }
        if self.core().window.is_some() {
            self.reopen_crashed(cx);
        }
        fit::recheck(self, cx);
        // Snapshots hold the kernel: they wait for a pause.
        let keeping = self.core().shared.get().keeping.is_some();
        self.core_mut().owed = keeping;
    }

    /// An owed round, once every tab rested a whole beat.
    fn points_after_pause(&mut self, rested: &[u64], cx: &mut Context<Self>) {
        let core = self.core();
        let busy = {
            let shared = core.shared.get();
            let Some(keeping) = shared.keeping.as_ref() else {
                return;
            };
            // One worker: one window writes at a time.
            shared.stopped.is_some() || keeping.slots.values().any(|slot| slot.writing)
        };
        if !core.owed || busy || core.tabs.iter().any(|tab| !rested.contains(&tab.id)) {
            return;
        }
        log::info!("recovery: typing rested; points are written");
        let all = core.tabs.iter().map(|tab| tab.id).collect();
        self.core_mut().owed = false;
        self.write_points(all, cx);
    }

    /// No tab took input since the last beat.
    fn still(&self, cx: &gpui::App) -> bool {
        let (quiet, views) = (
            &self.core().quiet,
            self.core()
                .tabs
                .iter()
                .map(|tab| (tab.id, tab.view.read(cx))),
        );
        views.into_iter().all(|(id, view)| {
            Self::Engine::settled(view) && quiet.get(&id) == Some(&Self::Engine::edited(view))
        })
    }

    /// Edits of tab `id` a point is due for.
    fn point_due(&self, id: u64, cx: &gpui::App) -> Option<u64> {
        let tab = self.tab(id).filter(|tab| {
            tab.dirty(cx) && !tab.exporting && Self::Engine::settled(tab.view.read(cx))
        })?;
        let edited = Self::Engine::edited(tab.view.read(cx));
        let shared = self.core().shared.get();
        let slot = shared.keeping.as_ref()?.slots.get(&id)?;
        // Too big for the cap: no snapshot until it fits.
        (!slot.writing && slot.refused.is_none() && slot.written != Some(edited)).then_some(edited)
    }

    /// One snapshot at a time; typing again defers the rest.
    fn write_points(&mut self, mut tabs: VecDeque<u64>, cx: &mut Context<Self>) {
        let Some((id, edited)) = std::iter::from_fn(|| tabs.pop_front())
            .find_map(|id| Some((id, self.point_due(id, cx)?)))
        else {
            return;
        };
        if !self.still(cx) {
            log::info!("recovery: typing again; tab {id} waits for the next pause");
            self.core_mut().owed = true;
            return;
        }
        let now = cx.background_executor().now();
        let (dir, kept, folder, whole) = {
            let mut shared = self.core().shared.get_mut();
            let Some(keeping) = shared.keeping.as_mut() else {
                return;
            };
            let slot = keeping.slots.get_mut(&id).expect("a due tab has a slot");
            slot.writing = true;
            let owed = slot.stopped.map(|at| now.saturating_duration_since(at));
            let whole = owed.is_some_and(|owed| owed >= GIVES_WAY_FOR);
            if whole {
                log::info!(
                    "recovery: tab {id}'s point stopped {owed:?} ago; this one does not give way"
                );
            }
            let kept = slot.kept.clone();
            (
                keeping.dir.clone(),
                kept.clone(),
                keeping.folder(&kept.slot),
                whole,
            )
        };
        let work = self
            .tab(id)
            .expect("a due tab")
            .work
            .join(format!("recovery.{}", kept.format));
        let sealed = kept.sealed;
        self.read_in(
            id,
            move |worker, doc| {
                match whole {
                    true => Self::Engine::snapshot(worker, doc, &work, &kept.format)?,
                    false => Self::Engine::point(worker, doc, &work, &kept.format)?,
                }
                let bytes = std::fs::read(&work)?;
                std::fs::remove_file(&work)?;
                Ok(bytes)
            },
            move |host, bytes, _, cx| {
                if bytes
                    .as_ref()
                    .is_err_and(|error| error.kind() == io::ErrorKind::Interrupted)
                {
                    return host.point_stopped(id, cx);
                }
                // The worker is free: the next tab's turn.
                host.write_points(tabs, cx);
                let Ok(bytes) = bytes else {
                    return host.point_written(id, (edited, None), bytes.map(drop), cx);
                };
                let size = Some(bytes.len() as u64);
                // Sealing and fsync never hold the worker.
                let task =
                    cx.background_spawn(async move { write_point(&dir, folder, sealed, &bytes) });
                cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
                    let written = task.await;
                    this.update(cx, |host, cx| {
                        host.point_written(id, (edited, size), written, cx)
                    })
                    .ok();
                })
                .detach();
            },
            cx,
        );
    }

    /// Input stopped the snapshot: the round stays owed, unshown.
    fn point_stopped(&mut self, id: u64, cx: &mut Context<Self>) {
        log::info!("recovery: tab {id}'s snapshot gave way to input; the round stays owed");
        let now = cx.background_executor().now();
        self.core_mut().owed = true;
        let mut shared = self.core().shared.get_mut();
        let Some(keeping) = shared.keeping.as_mut() else {
            return;
        };
        if let Some(slot) = keeping.slots.get_mut(&id) {
            slot.writing = false;
            slot.stopped.get_or_insert(now);
        }
    }

    /// A point's write ended; a failure shows once.
    fn point_written(
        &mut self,
        id: u64,
        (edited, size): (u64, Option<u64>),
        written: io::Result<()>,
        cx: &mut Context<Self>,
    ) {
        let name = self
            .tab(id)
            .map(|tab| tab.name.to_string())
            .unwrap_or_default();
        let shared = self.core().shared.clone();
        let mut held = shared.get_mut();
        let Some(keeping) = held.keeping.as_mut() else {
            return;
        };
        let Some(slot) = keeping.slots.get_mut(&id) else {
            return;
        };
        slot.writing = false;
        match written {
            Ok(()) => {
                slot.written = Some(edited);
                (slot.failed, slot.refused, slot.last, slot.stopped) =
                    (None, None, Some(SystemTime::now()), None);
                keeping.last = Some(SystemTime::now());
                let behind = keeping.behind.is_some();
                drop(held);
                if behind {
                    self.flush_index(cx);
                }
            }
            Err(error) => {
                log::error!("recovery: tab {id} point failed ({:?})", error.kind());
                let Some(said) = slot.fail(size, &error) else {
                    return;
                };
                let last = slot.last;
                drop(held);
                let shown = match error
                    .get_ref()
                    .and_then(|inner| inner.downcast_ref::<ely_files::TooBig>())
                {
                    // Never claims the file is kept: names the last point.
                    Some(too_big) => {
                        let at = last.map_or_else(
                            || text(cx, "office.stopped.never", &[]).to_string(),
                            clock,
                        );
                        let limit = (too_big.cap / (1024 * 1024)).to_string();
                        text(
                            cx,
                            "office.recovery.too_big",
                            &[("name", &name), ("limit", &limit), ("at", &at)],
                        )
                    }
                    None => text(cx, "office.recovery.failed", &[("error", &said)]),
                };
                self.toast_unlogged(shown, Severity::Warning, cx);
            }
        }
    }

    /// Writes the index in the background, one at a time.
    fn flush_index(&mut self, cx: &mut Context<Self>) {
        index::flush(self, cx);
    }

    /// An index failure shows once and retries.
    fn index_failed(&mut self, error: String, cx: &mut Context<Self>) {
        index::failed(self, error, cx);
    }

    /// Each tab gets its own folder of points once open.
    fn keep_tab(
        &mut self,
        id: u64,
        (name, size): (&str, Option<u64>),
        sealed: bool,
        cx: &mut Context<Self>,
    ) {
        let format = name
            .rsplit_once('.')
            .map(|(_, ext)| ext.to_ascii_lowercase())
            .filter(|ext| {
                Self::KIND.save_as.contains(&ext.as_str())
                    || Self::KIND.kept.contains(&ext.as_str())
            })
            .unwrap_or_else(|| Self::KIND.save_as[0].to_string());
        {
            let mut shared = self.core().shared.get_mut();
            let Some(keeping) = shared.keeping.as_mut() else {
                return;
            };
            let slot = format!("{}-{id}", std::process::id());
            let kept = Kept {
                slot,
                name: name.to_string(),
                format,
                sealed,
                held: false,
            };
            keeping.slots.insert(
                id,
                Slot {
                    kept,
                    written: None,
                    writing: false,
                    failed: None,
                    refused: None,
                    last: None,
                    stopped: None,
                },
            );
        }
        self.flush_index(cx);
        if let Some(size) = size {
            fit::opened(self, id, size, cx);
        }
    }

    /// A closed tab's points go: closing decided its fate.
    fn forget_tab(&mut self, id: u64, cx: &mut Context<Self>) {
        let folder = {
            let mut shared = self.core().shared.get_mut();
            let Some(keeping) = shared.keeping.as_mut() else {
                return;
            };
            let Some(slot) = keeping.slots.remove(&id) else {
                return;
            };
            keeping.folder(&slot.kept.slot)
        };
        if let Err(error) = remove(&folder) {
            log::error!(
                "recovery: tab {id} points stay: {}",
                ely_lok::logged(&error)
            );
        }
        self.flush_index(cx);
    }

    /// Reopens each crashed slot's newest point as an unsaved copy.
    fn reopen_crashed(&mut self, cx: &mut Context<Self>) {
        let Some(crashed) = self
            .core()
            .shared
            .get_mut()
            .keeping
            .as_mut()
            .map(|keeping| std::mem::take(&mut keeping.crashed))
        else {
            return;
        };
        let crashed: Vec<(Kept, String)> = crashed
            .into_iter()
            .map(|kept| {
                let name = kept.name.clone();
                (kept, name)
            })
            .collect();
        if crashed.is_empty() {
            return;
        }
        reopen::restore_off(
            self,
            crashed,
            false,
            |host, done, cx| {
                for (name, restored) in done {
                    if let Err(error) = restored {
                        log::error!("recovery: a crashed copy cannot open ({:?})", error.kind());
                        let shown = text(
                            cx,
                            "office.recovery.lost",
                            &[("name", &name), ("error", &ely_ui::i18n::error(cx, &error))],
                        );
                        host.toast_unlogged(shown, Severity::Danger, cx);
                    }
                }
            },
            cx,
        );
    }

    /// Takes tab `id`'s slot; releasing it keeps the points.
    fn take_slot(&mut self, id: u64, name: String) -> Option<Taken> {
        let slot = self
            .core()
            .shared
            .get_mut()
            .keeping
            .as_mut()?
            .slots
            .remove(&id)?;
        Some(Taken(slot.kept, name))
    }

    /// Reopens taken slots as copies; names any lost.
    fn reopen_taken(&mut self, taken: Vec<Taken>, mut lost: Vec<String>, cx: &mut Context<Self>) {
        let taken = taken
            .into_iter()
            .map(|Taken(kept, name)| (kept, name))
            .collect();
        reopen::restore_off(
            self,
            taken,
            true,
            move |host, done, cx| {
                for (name, restored) in done {
                    match restored {
                        Ok(true) => {}
                        Ok(false) => lost.push(name),
                        Err(error) => {
                            log::error!("office: a point does not open ({:?})", error.kind());
                            lost.push(format!("{name} ({})", ely_ui::i18n::error(cx, &error)));
                        }
                    }
                }
                log::info!(
                    "{}: the engine is back, {} tab(s) lost",
                    Self::KIND.app.slug(),
                    lost.len()
                );
                if !lost.is_empty() {
                    let shown = text(cx, "office.stopped.lost", &[("names", &lost.join(", "))]);
                    host.toast_unlogged(shown, Severity::Danger, cx);
                }
            },
            cx,
        );
    }

    /// A reopened copy takes over its old points, unsaved.
    fn reopened(&mut self, id: u64, path: &Path, cx: &mut Context<Self>) {
        let (name, at) = {
            let mut shared = self.core().shared.get_mut();
            let Some(keeping) = shared.keeping.as_mut() else {
                return;
            };
            let Some(n) = keeping.reopening.iter().position(|(copy, ..)| copy == path) else {
                return;
            };
            let (_, at, kept) = keeping.reopening.remove(n);
            let name = kept.name.clone();
            if let Some(slot) = keeping.slots.get_mut(&id) {
                let sealed = slot.kept.sealed || kept.sealed;
                slot.kept = Kept {
                    sealed,
                    held: false,
                    ..kept
                };
                slot.last = Some(at);
            }
            // The point it took over is the latest kept.
            keeping.last = Some(keeping.last.map_or(at, |last| last.max(at)));
            (name, at)
        };
        self.flush_index(cx);
        let Some(tab) = self.tab_mut(id) else { return };
        tab.session.edit();
        let shown = text(
            cx,
            "office.recovery.back",
            &[("name", &name), ("at", &clock(at))],
        );
        self.toast_unlogged(shown, Severity::Warning, cx);
    }
}

impl<H: Host> Recovering for H {}

/// A recovery time as this machine's clock reads it.
pub(crate) fn clock(at: SystemTime) -> String {
    match jiff::Timestamp::try_from(at) {
        Ok(at) => at
            .to_zoned(jiff::tz::TimeZone::system())
            .strftime("%Y-%m-%d %H:%M")
            .to_string(),
        Err(error) => error.to_string(),
    }
}

#[cfg(test)]
mod tests;
