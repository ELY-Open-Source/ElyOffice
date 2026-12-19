//! Zooming the page view about the pointer (LOK-04).

use gpui::{Context, EventEmitter, PinchEvent, Pixels, Point, ScrollDelta, ScrollEvent, Window};

use super::LokView;
use crate::{Rect, TWIPS_PER_PIXEL};

/// The zoom changed, by key, wheel or pinch.
pub struct Zoomed;

impl EventEmitter<Zoomed> for LokView {}

/// The steps of zooming in and out.
pub const ZOOM_STEPS: [f32; 10] = [0.25, 0.5, 0.67, 0.8, 1.0, 1.25, 1.5, 2.0, 3.0, 4.0];
const LEAST: f32 = 0.25;
const MOST: f32 = 4.0;
const FIT_MARGIN: f32 = 0.94;

/// A picked page, held while scroll, zoom, cursor stay.
#[derive(Clone, Copy)]
pub(super) struct Chosen {
    page: usize,
    scroll: (i32, i32),
    zoom: f32,
    moves: u64,
}

/// Where the view stood, for Back.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewPlace {
    /// The view's top left, in print twips.
    pub at: (i32, i32),
    /// The page picked then, if one held.
    pub page: Option<usize>,
}

impl LokView {
    /// The zoom now; 1.0 is the page's actual size.
    pub fn zoom(&self) -> f32 {
        self.geom.zoom
    }

    /// Whether the zoom follows the viewport (a whole page).
    pub fn fitting(&self) -> bool {
        self.fit
    }

    /// Sets the zoom; the grid is repainted (LOK-04).
    pub fn set_zoom(&mut self, zoom: f32, cx: &mut Context<Self>) {
        self.zoom_at(zoom, None, cx);
    }

    /// The next step in or out from the zoom now.
    pub fn zoom_step(&mut self, larger: bool, cx: &mut Context<Self>) {
        self.zoom_at(next_step(self.geom.zoom, larger), None, cx);
    }

    /// Zero-based index of the page picked, else mid-view.
    pub fn active_page(&self) -> Option<usize> {
        if let Some(page) = self.chosen_page() {
            return Some(page);
        }
        let mid = self
            .print_of((0, self.scroll.1 + self.geom.twips_of(self.viewport.1 / 2.0)))
            .1;
        page_index_at(&self.pages, mid)
    }

    /// The picked page, while nothing has moved since.
    fn chosen_page(&self) -> Option<usize> {
        let chosen = self.chosen?;
        let kept = chosen.scroll == self.scroll
            && chosen.zoom == self.geom.zoom
            && chosen.moves == self.moves;
        (kept && chosen.page < self.pages.len()).then_some(chosen.page)
    }

    /// A scroll, zoom or cursor move drops the pick.
    pub(super) fn let_go_of_pick(&mut self) {
        let Some(chosen) = self.chosen else {
            return;
        };
        let shows = self.pages.get(chosen.page).is_some_and(|&page| {
            let (_, y, _, h) = self.tile_rect(page);
            y < self.scroll.1 + self.geom.twips_of(self.viewport.1) && y + h > self.scroll.1
        });
        let moved = chosen.scroll != self.scroll
            || chosen.zoom != self.geom.zoom
            || chosen.moves != self.moves;
        if moved || !shows {
            log::debug!("lok: page {} no longer picked", chosen.page + 1);
            self.chosen = None;
        }
    }

    fn choose(&mut self, page: usize) {
        let (scroll, zoom, moves) = (self.scroll, self.geom.zoom, self.moves);
        self.chosen = Some(Chosen {
            page,
            scroll,
            zoom,
            moves,
        });
    }

    /// Where the view stands now, for Back.
    pub fn view_place(&self) -> ViewPlace {
        // The screen last drawn, not a scroll still to paint.
        let drawn = self.drawn().0;
        ViewPlace {
            at: self.print_of(drawn),
            page: self.chosen_page().filter(|_| drawn == self.scroll),
        }
    }

    /// Puts the view back at `place`, as Back asks.
    pub fn return_to(&mut self, place: ViewPlace, cx: &mut Context<Self>) {
        self.stop_glide();
        self.scroll = self.tile_of(place.at);
        self.clamp_scroll();
        // A jump still on its way does not scroll here.
        self.holding = true;
        self.chosen = None;
        if let Some(page) = place.page {
            self.choose(page);
        }
        log::debug!("lok: view back at {:?}, page {:?}", place.at, place.page);
        cx.notify();
    }

    /// Zooms so the active page fits the viewport width.
    pub fn fit_width(&mut self, cx: &mut Context<Self>) {
        let Some((index, page)) = self
            .active_page()
            .and_then(|ix| Some((ix, *self.pages.get(ix)?)))
        else {
            return;
        };
        if let Some(zoom) = fit_width_zoom(self.viewport.0, page.2) {
            self.fit_to(zoom, index, false, cx);
        }
    }

    /// Zooms so the active page shows whole.
    pub fn fit_one_page(&mut self, cx: &mut Context<Self>) {
        let Some((index, page)) = self
            .active_page()
            .and_then(|ix| Some((ix, *self.pages.get(ix)?)))
        else {
            return;
        };
        if let Some(zoom) = fit_page_zoom(self.viewport, (page.2, page.3)) {
            self.fit_to(zoom, index, true, cx);
        }
    }

    /// Shows page `index` from its top, across where it fits.
    pub fn show_page(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(page) = self.pages.get(index).copied() else {
            return log::warn!("lok: no page {index} to show");
        };
        self.stop_glide();
        let (x, y, w, _) = self.tile_rect(page);
        let across = self.geom.twips_of(self.viewport.0);
        self.scroll = (super::scroll::least(x, w, self.scroll.0, across), y);
        self.clamp_scroll();
        self.choose(index);
        cx.notify();
    }

    /// Zooms to `zoom`, centring page `index`; `whole` centres downward too.
    fn fit_to(&mut self, zoom: f32, index: usize, whole: bool, cx: &mut Context<Self>) {
        self.stop_glide();
        let page = self.pages[index];
        let mid = self
            .print_of((0, self.scroll.1 + self.geom.twips_of(self.viewport.1 / 2.0)))
            .1;
        self.fit = false;
        if (zoom - self.geom.zoom).abs() > 0.0001 {
            self.carry_size(|view| view.geom.zoom = zoom);
            self.retire_tiles();
            self.failed.clear();
        }
        let (x, y, w, h) = self.tile_rect(page);
        let (vw, vh) = (
            self.geom.twips_of(self.viewport.0),
            self.geom.twips_of(self.viewport.1),
        );
        self.scroll.0 = x + w / 2 - vw / 2;
        // Fitting the width keeps the view's middle on the page.
        self.scroll.1 = match (whole, (page.1..page.1 + page.3).contains(&mid)) {
            (true, _) => y + h / 2 - vh / 2,
            (false, true) => self.tile_of((page.0, mid)).1 - vh / 2,
            (false, false) => y,
        };
        self.clamp_scroll();
        self.choose(index);
        log::debug!("lok: fit to page at {zoom:.2}, whole {whole}");
        cx.emit(Zoomed);
        cx.notify();
    }

    /// Zooms keeping `at` (window pixels) still; none keeps the anchor.
    pub fn zoom_at(&mut self, zoom: f32, at: Option<Point<Pixels>>, cx: &mut Context<Self>) {
        // A fit below the least stays reachable.
        let zoom = zoom.clamp(LEAST.min(self.geom.zoom), MOST);
        self.stop_glide();
        let sheet = self.doc.is_sheet();
        let (mut ax, mut ay) = match at.map(|at| self.flip(at)) {
            Some(at) => (
                f32::from(at.x - self.origin.x),
                f32::from(at.y - self.origin.y),
            ),
            // A sheet keeps its top-left cell, a page its middle.
            None if sheet => (0.0, 0.0),
            None => (self.viewport.0 / 2.0, self.viewport.1 / 2.0),
        };
        // The offset now, not the last frame's: zooms may bunch.
        let spare = self.slack();
        let (tx, ty) = (
            self.geom.twips_of(ax - spare.0),
            self.geom.twips_of(ay - spare.1),
        );
        let tx = tx - self.shift_at(self.target(), self.scroll.1 + ty);
        // Over first panes, the second panes' start anchors.
        let ((fx, fy), (lx, ly)) = (self.frozen_tiles(), self.lead());
        let (pin_x, pin_y) = (tx < fx, ty < fy);
        // Anchored in print twips: tile twips change with the zoom.
        let mut under = self.print_of((
            self.scroll.0 + tx.max(fx) - fx + lx,
            self.scroll.1 + ty.max(fy) - fy + ly,
        ));
        // A pointed sheet keeps the pointed cell's corner still.
        if let (Some(cells), Some(_)) = (self.sheet.as_ref(), at) {
            let corner = (
                cells.columns.start(cells.columns.at(under.0)),
                cells.rows.start(cells.rows.at(under.1)),
            );
            let to = self.tile_of(corner);
            if !pin_x {
                (ax, under.0) = (
                    self.geom.px_of(to.0 - self.scroll.0 - lx + fx) + spare.0,
                    corner.0,
                );
            }
            if !pin_y {
                (ay, under.1) = (
                    self.geom.px_of(to.1 - self.scroll.1 - ly + fy) + spare.1,
                    corner.1,
                );
            }
        }
        // First panes keep their start or the pointed cell.
        let first = self.split.map(|split| {
            (
                self.print_of(split.first),
                self.print_of((split.first.0 + tx, split.first.1 + ty)),
            )
        });
        self.fit = false;
        if (zoom - self.geom.zoom).abs() > 0.0001 {
            self.carry_size(|view| view.geom.zoom = zoom);
            self.retire_tiles();
            self.failed.clear();
        }
        let (under, spare, (fx, fy), (lx, ly)) = (
            self.tile_of(under),
            self.slack(),
            self.frozen_tiles(),
            self.lead(),
        );
        let x = if pin_x {
            fx
        } else {
            self.geom.twips_of(ax - spare.0)
        };
        let y = if pin_y {
            fy
        } else {
            self.geom.twips_of(ay - spare.1)
        };
        self.scroll = (under.0 - x + fx - lx, under.1 - y + fy - ly);
        let first = first.map(|(start, pointed)| {
            let ((sx, sy), (px, py)) = (self.tile_of(start), self.tile_of(pointed));
            let at = (
                self.geom.twips_of(ax - spare.0),
                self.geom.twips_of(ay - spare.1),
            );
            (
                if pin_x { px - at.0 } else { sx },
                if pin_y { py - at.1 } else { sy },
            )
        });
        if let (Some(split), Some(first)) = (self.split.as_mut(), first) {
            split.first = first;
        }
        // Keys and menus keep the page's left edge in view.
        if let (None, false, Some(page)) = (at, sheet, self.pages.first()) {
            self.scroll.0 = self.scroll.0.min(self.tile_of((page.0, page.1)).0);
        }
        self.clamp_scroll();
        log::debug!(
            "lok: zoom {:.0}%, view starts at {:?}",
            zoom * 100.0,
            self.print_of((lx + self.scroll.0, ly + self.scroll.1))
        );
        cx.emit(Zoomed);
        cx.notify();
    }

    /// Ctrl (macOS: Cmd) wheel zooms; else it turns or scrolls.
    pub(super) fn on_wheel(
        &mut self,
        event: &ScrollEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.wheel_zoom(event, cx) && !self.turn_wheel(event) {
            self.on_scroll(event, window, cx);
        }
    }

    /// A notch is one step; a trackpad zooms smoothly.
    pub(super) fn wheel_zoom(&mut self, event: &ScrollEvent, cx: &mut Context<Self>) -> bool {
        if !event.modifiers.secondary(cx) {
            return false;
        }
        let zoom = match event.delta {
            ScrollDelta::Lines(lines) if lines.y == 0.0 => return true,
            ScrollDelta::Lines(lines) => next_step(self.geom.zoom, lines.y > 0.0),
            ScrollDelta::Pixels(point) if point.y == gpui::px(0.0) => return true,
            ScrollDelta::Pixels(point) => self.geom.zoom * (f32::from(point.y) / 200.0).exp(),
        };
        self.zoom_at(zoom, Some(event.position), cx);
        true
    }

    pub(super) fn on_pinch(&mut self, event: &PinchEvent, _: &mut Window, cx: &mut Context<Self>) {
        self.pinch_zoom(event, cx);
    }

    /// A trackpad pinch zooms about its centre.
    pub(super) fn pinch_zoom(&mut self, event: &PinchEvent, cx: &mut Context<Self>) {
        // Start and end carry no magnification.
        if event.delta == 0.0 {
            return;
        }
        let zoom = self.geom.zoom * (1.0 + event.delta);
        self.zoom_at(zoom, Some(event.position), cx);
    }
}

/// The next step in or out from `now`.
fn next_step(now: f32, larger: bool) -> f32 {
    match larger {
        true => ZOOM_STEPS
            .into_iter()
            .find(|step| *step > now + 0.001)
            .unwrap_or(MOST),
        false => ZOOM_STEPS
            .into_iter()
            .rev()
            .find(|step| *step < now - 0.001)
            .unwrap_or(LEAST.min(now)),
    }
}

/// The page holding print-twips height `y`, else the first.
fn page_index_at(pages: &[Rect], y: i32) -> Option<usize> {
    if pages.is_empty() {
        return None;
    }
    Some(pages.iter().rposition(|page| page.1 <= y).unwrap_or(0))
}

/// Zoom fitting `page_w` twips across `viewport_w` pixels.
fn fit_width_zoom(viewport_w: f32, page_w: i32) -> Option<f32> {
    if viewport_w <= 0.0 || page_w <= 0 {
        return None;
    }
    let across = viewport_w * TWIPS_PER_PIXEL / page_w as f32;
    Some((across * FIT_MARGIN).min(MOST))
}

/// Zoom fitting `page` twips inside `viewport` pixels.
pub(super) fn fit_page_zoom(viewport: (f32, f32), page: (i32, i32)) -> Option<f32> {
    if viewport.0 <= 0.0 || viewport.1 <= 0.0 || page.0 <= 0 || page.1 <= 0 {
        return None;
    }
    let across = viewport.0 * TWIPS_PER_PIXEL / page.0 as f32;
    let down = viewport.1 * TWIPS_PER_PIXEL / page.1 as f32;
    // A huge page fits whole; `zoom_at` limits what users set.
    Some((across.min(down) * FIT_MARGIN).min(MOST))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_active_page_is_the_one_in_the_middle_of_the_view() {
        let pages = [
            (0, 284, 11906, 16838),
            (0, 17406, 11906, 16838),
            (0, 34528, 11906, 16838),
        ];
        assert_eq!(page_index_at(&[], 0), None);
        assert_eq!(page_index_at(&pages, 500), Some(0));
        assert_eq!(page_index_at(&pages, 18000), Some(1));
        assert_eq!(page_index_at(&pages, 35000), Some(2));
        assert_eq!(page_index_at(&pages, 0), Some(0), "above the first page");
    }

    #[test]
    fn fit_width_and_fit_page_scale_and_clamp() {
        let a4 = (11906, 16838);
        assert_eq!(fit_width_zoom(0.0, a4.0), None);
        assert_eq!(fit_page_zoom((800.0, 0.0), a4), None);
        let width_zoom = fit_width_zoom(800.0, a4.0).expect("valid zoom");
        let page_zoom = fit_page_zoom((800.0, 600.0), a4).expect("valid zoom");
        assert!(width_zoom > page_zoom);
        assert!(width_zoom <= MOST);
        assert_eq!(fit_width_zoom(10000.0, 1000), Some(MOST));
        assert!(
            fit_width_zoom(50.0, 50000).is_some_and(|zoom| zoom < LEAST),
            "a huge page still fits"
        );
        assert!(
            fit_page_zoom((50.0, 50.0), (50000, 50000)).is_some_and(|zoom| zoom < LEAST),
            "a huge page still fits"
        );
    }
}
