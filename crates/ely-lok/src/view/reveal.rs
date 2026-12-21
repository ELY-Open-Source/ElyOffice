//! A screen shows whole: tiles wait for the rest.

use std::{
    collections::HashSet,
    io,
    sync::{Arc, Mutex, MutexGuard},
    time::Instant,
};

use gpui::{Bounds, Context, Pixels, Point, RenderImage, Task};
use image::{Frame, ImageBuffer, Rgba};

use super::{Geom, LokError, LokView, Reported, TILE_TWIPS, lane};

/// Repainting can interrupt Writer while it places floating images.
#[derive(Default)]
pub(super) struct Opening {
    painted: usize,
    pause: Option<Task<()>>,
    tried: bool,
    pending: Option<First>,
    settling: bool,
}

/// Visible first page at tile scale.
struct First {
    area: crate::Rect,
    pixels: (u32, u32),
    page: crate::Rect,
    asked: Asked,
}

/// One painted tile; stale ones wait for a repaint.
pub(super) struct TileEntry {
    pub image: Arc<RenderImage>,
    pub stale: bool,
}

/// A tile's place, image and clipping pane.
pub(super) type Placed = (Bounds<Pixels>, Arc<RenderImage>, Bounds<Pixels>);

/// A paper mask and the horizontal translation of its tiles.
pub(super) type Paper = (Bounds<Pixels>, Pixels);

/// Scroll, geom, margins, split and Writer width at paint.
pub(super) type Seen = (
    (i32, i32),
    Geom,
    (f32, f32),
    Option<super::panes::Split>,
    i32,
);

/// A visible area in tile twips and its tile scale.
pub(super) type Asked = ((i32, i32, i32, i32), (u32, i32));

/// The last whole screen.
pub(super) struct Whole {
    origin: Point<Pixels>,
    pages: Vec<Paper>,
    tiles: Vec<Placed>,
    seen: Seen,
    /// The page table its papers were placed by.
    layout: Vec<super::Rect>,
}

/// How long a moving scroll keeps the old screen.
const HOLD: std::time::Duration = std::time::Duration::from_millis(120);

/// Waiting for a whole screen while the scroll moves on.
pub(super) struct Hold {
    since: Instant,
    at: Seen,
    moves: usize,
    /// Decided per frame, so input matches the drawing.
    passing: bool,
    /// The page table the last frame was placed by.
    layout: Vec<super::Rect>,
}

/// Document start, end and view start, across then down.
pub(super) type Pane = ((i32, i32, i32), (i32, i32, i32));

/// What the lane may still paint: one geom, these keys.
pub(super) type Wanted = Arc<Mutex<(Geom, HashSet<(i32, i32)>)>>;

/// The wanted set, for the view and the lane.
pub(super) fn wanted(wanted: &Wanted) -> MutexGuard<'_, (Geom, HashSet<(i32, i32)>)> {
    wanted.lock().expect("the wanted lock")
}

impl LokView {
    /// Paint the visible first page in one layout pass.
    fn start_first(&mut self) -> bool {
        if self.opening.tried {
            return false;
        }
        self.opening.tried = true;
        if self.whole.is_some()
            || self.doc.is_sheet()
            || self.doc.is_deck()
            || self.last_edit != 0
            || self.on_screen.is_empty()
        {
            return false;
        }
        let asked = self.asked();
        let ((0, 0, vw, vh), _) = asked else {
            return false;
        };
        let [page, _, ..] = self.pages.as_slice() else {
            return false;
        };
        if vh > page.1.saturating_add(page.3) || self.split.is_some() {
            return false;
        }
        // Whole tiles preserve the exact zoom of subsequent paints.
        let span = |n: i32| n.saturating_add(TILE_TWIPS - 1) / TILE_TWIPS;
        let cols = span(page.0.saturating_add(vw.min(page.2)));
        let rows = span(vh);
        let side = self.geom.tile_pixels();
        let (pw, ph) = (
            side.saturating_mul(cols as u32),
            side.saturating_mul(rows as u32),
        );
        // Bound the IPC reply and texture.
        if pw == 0 || ph == 0 || pw.max(ph) > 4096 || u64::from(pw) * u64::from(ph) > 8_388_608 {
            return false;
        }
        let area = (0, 0, cols * TILE_TWIPS, rows * TILE_TWIPS);
        let page = *page;
        self.send(super::input::Input::First(area, (pw, ph)));
        self.opening.pending = Some(First {
            area,
            pixels: (pw, ph),
            page,
            asked,
        });
        true
    }

    /// Only regular tiles can acknowledge edits.
    pub(super) fn finish_first(&mut self, tile: Option<crate::Tile>, cx: &mut Context<Self>) {
        let Some(first) = self.opening.pending.take() else {
            return;
        };
        cx.notify();
        if self.asked() != first.asked
            || self.pages.first() != Some(&first.page)
            || self.last_edit != 0
            || self.whole.is_some()
        {
            return;
        }
        let (pw, ph) = first.pixels;
        let tile = tile.filter(|tile| tile.rtl == self.mirrored);
        let Some(image) = tile.and_then(|t| ImageBuffer::<Rgba<u8>, _>::from_raw(pw, ph, t.pixels))
        else {
            return;
        };
        let image = Arc::new(RenderImage::new([Frame::new(image)]));
        let seen = self.target();
        // Painting shifts it by its page, as other tiles.
        let place = self.placed_rect(seen, first.area);
        self.whole = Some(Whole {
            origin: self.origin,
            pages: self.papers(seen).collect(),
            tiles: vec![(place, Arc::clone(&image), place)],
            seen,
            layout: self.pages.clone(),
        });
        self.retired.push(image);
        log::debug!("lok: first page snapshot ready {pw}x{ph}");
        self.opening.settling = true;
        self.pause_paints(5, cx);
    }

    /// Lands `tile` as the current screen's first-page picture.
    #[cfg(test)]
    pub(super) fn land_first(
        &mut self,
        area: crate::Rect,
        tile: crate::Tile,
        cx: &mut Context<Self>,
    ) {
        let side = self.geom.tile_pixels();
        let pixels = (
            side * (area.2 / TILE_TWIPS) as u32,
            side * (area.3 / TILE_TWIPS) as u32,
        );
        let (page, asked) = (self.pages[0], self.asked());
        self.whole = None;
        self.opening.pending = Some(First {
            area,
            pixels,
            page,
            asked,
        });
        self.finish_first(Some(tile), cx);
    }

    /// No pause or first-page picture holds tiles back.
    #[cfg(test)]
    pub(super) fn opening_idle(&self) -> bool {
        self.opening.pause.is_none() && self.opening.pending.is_none()
    }

    /// Resume immediately for navigation and edits.
    pub(super) fn resume_paints(&mut self) {
        if self.opening.settling {
            self.opening.pause = None;
        }
    }

    /// Drawn no more: queued tiles go; drawing asks again.
    pub fn hide(&mut self) {
        self.opening.pending = None;
        self.opening.pause = None;
        self.opening.painted = 0;
        self.hold = None;
        self.stop_glide();
        self.autoscroll = None;
        self.clock.hidden();
        self.on_screen.clear();
        self.filling = None;
        // Shown again, its area goes at once.
        self.shown = None;
        wanted(&self.wanted).1.clear();
    }

    /// Repaints and reports, unless shown tiles are on their way.
    pub(super) fn repaint(&mut self, cx: &mut Context<Self>) {
        let pending = self.generation < self.awaited;
        let fetching = self.on_screen.iter().any(|key| self.fetching.contains(key));
        if pending || (fetching && !self.passing()) {
            return;
        }
        if std::mem::take(&mut self.unreported) {
            cx.emit(Reported);
        }
        cx.notify();
    }

    /// Requests one missing tile on the background executor.
    pub(super) fn request_tile(&mut self, key: (i32, i32)) {
        if self.opening.pause.is_some() {
            return;
        }
        if self.failed.contains(&(key, self.generation)) || !self.fetching.insert(key) {
            return;
        }
        let job = lane::Job {
            key,
            geom: self.geom,
        };
        self.lane
            .tiles
            .unbounded_send(job)
            .expect("the lane lives with the view");
    }

    /// Takes a painted tile; stale generations never land (LOK-03).
    pub(super) fn finish_tile(
        &mut self,
        key: (i32, i32),
        geom: Geom,
        tile: io::Result<crate::Tile>,
        cx: &mut Context<Self>,
    ) {
        self.fetching.remove(&key);
        match tile {
            // The other direction's sheet; `set_mirrored` asks again.
            Ok(tile) if tile.rtl != self.mirrored && tile.generation >= self.generation => {
                log::debug!("lok: tile {key:?} dropped: rtl {}", tile.rtl);
                self.failed.insert((key, self.generation));
            }
            Ok(tile) if tile.generation >= self.generation && geom == self.geom => {
                let side = geom.tile_pixels();
                // LOK and RenderImage both take BGRA bytes.
                match ImageBuffer::<Rgba<u8>, _>::from_raw(side, side, tile.pixels) {
                    Some(image) => self.land(key, Arc::new(RenderImage::new([Frame::new(image)]))),
                    None => log::warn!("lok: a tile came back the wrong size"),
                }
            }
            Ok(tile) => {
                let now = (self.generation, self.geom.zoom, self.geom.dpi);
                log::debug!(
                    "lok: tile {key:?} dropped: {:?} against {now:?}",
                    (tile.generation, geom.zoom, geom.dpi)
                );
            }
            Err(error) => {
                // Retried at the next change or move.
                log::warn!("lok: tile {key:?} failed: {}", crate::logged(&error));
                self.failed.insert((key, self.generation));
                cx.emit(LokError(format!("a page failed to paint: {error}")));
            }
        }
        if (self.whole.is_none() || self.opening.settling)
            && geom == self.geom
            && self.on_screen.contains(&key)
        {
            self.yield_to_layout(cx);
        }
        self.repaint(cx);
    }

    /// Let Writer paginate after unsuccessful paints.
    fn yield_to_layout(&mut self, cx: &mut Context<Self>) {
        if self.doc.is_sheet() || self.doc.is_deck() || self.opening.pause.is_some() {
            return;
        }
        self.opening.painted += 1;
        if self.opening.painted < 2 * self.on_screen.len() || !self.waiting() {
            return;
        }
        // One picture first; only a slow first screen needs it.
        if self.start_first() {
            wanted(&self.wanted).1.clear();
            self.opening.painted = 0;
            return;
        }
        self.pause_paints(1, cx);
    }

    fn pause_paints(&mut self, rounds: usize, cx: &mut Context<Self>) {
        log::debug!("lok: first screen yields for pagination");
        // The lane drops queued paints and keeps taking input.
        wanted(&self.wanted).1.clear();
        self.opening.painted = 0;
        let mut pages = self.pages.len();
        self.opening.pause = Some(cx.spawn(async move |this, cx| {
            // Extend the initial pause only while pagination advances.
            for turn in 1..=rounds {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(200))
                    .await;
                let again = this.update(cx, |view, cx| {
                    if pages != view.pages.len() && turn < rounds {
                        pages = view.pages.len();
                        return true;
                    }
                    view.opening.pause = None;
                    cx.notify();
                    false
                });
                if !matches!(again, Ok(true)) {
                    break;
                }
            }
        }));
    }

    /// Takes `image` for `key`; it shows with its screen.
    pub(super) fn land(&mut self, key: (i32, i32), image: Arc<RenderImage>) {
        if let Some(old) = self.tiles.insert(
            key,
            TileEntry {
                image,
                stale: false,
            },
        ) {
            self.retired.push(old.image);
        }
        // Lands in run order: it shows the last answered part.
        let shown = self.on_screen.contains(&key);
        let since = match self.passed {
            Some(_) if shown => self.passed.take(),
            _ => self.filling.filter(|_| shown && !self.landed),
        };
        if let Some(since) = since {
            self.landed = true;
            log::debug!(
                "lok: first tile after the move in {} ms",
                since.elapsed().as_millis()
            );
        }
        self.reveal_if_whole();
    }

    /// This frame's pages and tiles, or the last whole screen's.
    pub(super) fn screen(
        &mut self,
        origin: Point<Pixels>,
        pages: Vec<Paper>,
        tiles: Vec<Placed>,
    ) -> (Vec<Paper>, Vec<Placed>) {
        if !self.waiting() {
            self.hold = None;
            if self.opening.settling {
                log::debug!("lok: first page snapshot replaced");
            }
            self.opening.settling = false;
            let seen = self.target();
            self.whole = Some(Whole {
                origin,
                pages: pages.clone(),
                tiles: tiles.clone(),
                seen,
                layout: self.pages.clone(),
            });
            return (pages, tiles);
        }
        if self.passing() {
            return (pages, tiles);
        }
        let Some(whole) = self.whole.as_ref() else {
            return (pages, Vec::new());
        };
        let moved = origin - whole.origin;
        let shift = |b: &Bounds<Pixels>| Bounds {
            origin: b.origin + moved,
            size: b.size,
        };
        let tiles = whole
            .tiles
            .iter()
            .map(|(place, image, clip)| (shift(place), Arc::clone(image), shift(clip)))
            .collect();
        (
            whole.pages.iter().map(|(p, dx)| (shift(p), *dx)).collect(),
            tiles,
        )
    }

    /// Counts scroll moves made while the screen waits.
    pub(super) fn note_hold(&mut self) {
        if !self.waiting() {
            self.hold = None;
            return;
        }
        let (now, target) = (self.now(), self.target());
        let hold = self.hold.get_or_insert(Hold {
            since: now,
            at: target,
            moves: 0,
            passing: false,
            layout: Vec::new(),
        });
        if hold.at != target {
            let (was, is) = (hold.at, target);
            // Only the scroll counts; any other change starts over.
            let scrolled = (was.1, was.2, was.3, was.4) == (is.1, is.2, is.3, is.4);
            hold.since = if scrolled { hold.since } else { now };
            hold.moves = if scrolled { hold.moves + 1 } else { 0 };
            hold.passing &= scrolled;
            hold.at = target;
        }
        // Pagination alone never counts: it does not scroll.
        hold.passing |= hold.moves > 0 && now - hold.since >= HOLD;
        hold.layout.clone_from(&self.pages);
    }

    /// A drag past waiting screens shows each as it fills.
    pub(super) fn passing(&self) -> bool {
        self.hold.as_ref().is_some_and(|hold| hold.passing)
    }

    /// On-screen keys still to come.
    fn waiting(&self) -> bool {
        self.lacks(&self.on_screen)
    }

    /// Whether `keys` still lack tiles; failed ones never come.
    fn lacks(&self, keys: &[(i32, i32)]) -> bool {
        // A move retries failed tiles, as `prepare` will.
        let moved = self.moved();
        keys.iter().any(|key| {
            (moved || !self.failed.contains(&(*key, self.generation)))
                && self.tiles.get(key).is_none_or(|tile| tile.stale)
        })
    }

    /// The visible area and scale asked of the kernel.
    pub(super) fn asked(&self) -> Asked {
        let (vw, vh) = (
            self.geom.twips_of(self.viewport.0),
            self.geom.twips_of(self.viewport.1),
        );
        (
            (self.scroll.0, self.scroll.1, vw, vh),
            (self.geom.tile_pixels(), TILE_TWIPS),
        )
    }

    /// Whether the asked area differs from the last one sent.
    pub(super) fn moved(&self) -> bool {
        self.shown != Some(self.asked())
    }

    /// The current layout; pages centre only when all fit.
    pub(super) fn target(&self) -> Seen {
        let fits = self.geom.twips_of(self.viewport.0) >= self.doc_size.0;
        let across = if self.pages.len() < 2 || self.doc.is_sheet() || self.doc.is_deck() || !fits {
            0
        } else {
            self.doc_size.0
        };
        (self.scroll, self.geom, self.spare, self.split, across)
    }

    /// The page table screen `seen` was placed by.
    pub(super) fn layout_of(&self, seen: Seen) -> &[super::Rect] {
        match (&self.hold, &self.whole) {
            (Some(hold), _) if hold.passing && hold.at == seen => &hold.layout,
            (_, Some(whole)) if whole.seen == seen => &whole.layout,
            _ => &self.pages,
        }
    }

    /// The screen last drawn; input maps by it.
    pub(super) fn drawn(&self) -> Seen {
        if let Some(hold) = self.hold.as_ref().filter(|hold| hold.passing) {
            // The frame drawn, not a scroll since.
            return hold.at;
        }
        self.whole
            .as_ref()
            .map_or(self.target(), |whole| whole.seen)
    }

    /// The screen the next frame draws; drawing maps by it.
    pub(super) fn seen(&self) -> Seen {
        let target = self.target();
        match &self.whole {
            // Read before the next paint too, as headers are.
            Some(whole)
                if whole.seen != target && !self.passing() && self.lacks(&self.screen_keys()) =>
            {
                whole.seen
            }
            _ => target,
        }
    }

    /// The tile keys the view's own screen needs.
    fn screen_keys(&self) -> Vec<(i32, i32)> {
        let (vw, vh) = (
            self.geom.twips_of(self.viewport.0),
            self.geom.twips_of(self.viewport.1),
        );
        self.tiling((vw, vh), self.extent())
            .into_iter()
            .flat_map(|(_, keys)| keys)
            .collect()
    }

    /// Each visible pane and its tile keys.
    pub(super) fn tiling(
        &self,
        (vw, vh): (i32, i32),
        extent: (i32, i32),
    ) -> Vec<(Pane, Vec<(i32, i32)>)> {
        let (ax, ay) = self.axes();
        let span = |(start, end, _): (i32, i32, i32)| {
            start.div_euclid(TILE_TWIPS)..=end.div_euclid(TILE_TWIPS)
        };
        let mut tiling = Vec::new();
        for across in ax.panes(vw) {
            for down in ay.panes(vh) {
                let keys = span(across)
                    .flat_map(|kx| span(down).map(move |ky| (kx, ky)))
                    .filter(|key| key.0 * TILE_TWIPS < extent.0 && key.1 * TILE_TWIPS < extent.1)
                    .collect();
                tiling.push(((across, down), keys));
            }
        }
        tiling
    }

    /// Logs a screen that lacked tiles once it lacks none.
    pub(super) fn reveal_if_whole(&mut self) {
        if self.waiting() {
            self.filling.get_or_insert_with(Instant::now);
            return;
        }
        // Whole, nothing is left to yield for; `want` republishes next.
        self.opening.pause = None;
        if let Some(since) = self.filling.take() {
            log::debug!(
                "lok: screen complete in {} ms, {} tiles",
                since.elapsed().as_millis(),
                self.on_screen.len()
            );
        }
    }

    /// The next screen's keys, the way the view last moved.
    fn ahead(&self, reach: i32, extent: (i32, i32)) -> Vec<(i32, i32)> {
        let rows = || self.on_screen.iter().map(|key| key.1);
        let (Some(top), Some(bottom)) = (rows().min(), rows().max()) else {
            return Vec::new();
        };
        let ahead = if self.heading < 0 {
            top - reach..top
        } else {
            bottom + 1..bottom + 1 + reach
        };
        let mut columns: Vec<i32> = self.on_screen.iter().map(|key| key.0).collect();
        columns.sort_unstable();
        columns.dedup();
        ahead
            .filter(|ky| *ky >= 0 && ky * TILE_TWIPS < extent.1)
            .flat_map(|ky| columns.iter().map(move |&kx| (kx, ky)))
            .collect()
    }

    /// Publishes the keys the lane may paint, then requests them.
    pub(super) fn want(&mut self, reach: i32, extent: (i32, i32)) {
        if self.opening.pending.is_some() || self.opening.pause.is_some() {
            return;
        }
        // The screen first; ahead only once it is whole.
        let ahead = if self.waiting() {
            Vec::new()
        } else {
            self.ahead(reach, extent)
        };
        let keys: HashSet<(i32, i32)> = self.on_screen.iter().chain(&ahead).copied().collect();
        {
            let mut wanted = wanted(&self.wanted);
            if wanted.0 != self.geom || wanted.1 != keys {
                *wanted = (self.geom, keys);
            }
        }
        // Published first: the lane skips keys missing from it.
        let screen = self.on_screen.clone();
        for key in screen.into_iter().chain(ahead) {
            if self.tiles.get(&key).is_none_or(|tile| tile.stale) {
                self.request_tile(key);
            }
        }
    }
}
