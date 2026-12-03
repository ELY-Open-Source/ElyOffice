//! Scrolling the page view (LOK-04).

use std::rc::Rc;

use ely_gpui_component::layout::{ScrollModel, ScrollPlace, ScrollSource, Scrollbar};
use gpui::{
    App, Axis, Bounds, Context, Entity, Pixels, Point, ScrollDelta, ScrollEvent, Window,
    point, px,
};

use super::{Geom, LokView, input::Input, reveal::Seen};
use crate::{Mouse, Rect};

impl LokView {
    /// Scrolls by view pixels, clamped to the document (LOK-04).
    pub(super) fn scroll_by(&mut self, dx: f32, dy: f32, cx: &mut Context<Self>) {
        self.scroll.0 -= self.geom.twips_of(dx);
        self.scroll.1 -= self.geom.twips_of(dy);
        self.clamp_scroll();
        cx.notify();
    }

    /// Keeps the viewport inside the document (LOK-04).
    pub(super) fn clamp_scroll(&mut self) {
        let (vw, vh) = (
            self.geom.twips_of(self.viewport.0),
            self.geom.twips_of(self.viewport.1),
        );
        let extent = self.extent();
        self.scroll.0 = self.scroll.0.clamp(0, (extent.0 - vw).max(0));
        self.scroll.1 = self.scroll.1.clamp(0, (extent.1 - vh).max(0));
        self.let_go_of_pick();
    }

    /// Scrolls the wheel in twips, clamped to the document (LOK-04).
    pub(super) fn on_scroll(
        &mut self,
        event: &ScrollEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (dx, dy) = match event.delta {
            ScrollDelta::Pixels(point) => (f32::from(point.x), f32::from(point.y)),
            ScrollDelta::Lines(point) => (point.x * 40.0, point.y * 40.0),
        };
        self.scroll_by(dx, dy, cx);
    }

    /// A newly selected object, such as a chart, shows.
    pub(super) fn follow_graphic(&mut self, frame: Option<Rect>, cx: &mut Context<Self>) {
        if let (None, Some(frame), true) = (self.graphic, frame, self.viewport.1 > 0.0) {
            self.show(frame, cx);
        }
    }

    /// Scrolls print-twips `rect` into view; frozen parts always show.
    pub fn show(&mut self, rect: Rect, cx: &mut Context<Self>) {
        let before = (self.scroll, self.reach);
        let (x, y, w, h) = self.tile_rect(rect);
        let (fx, fy) = self.frozen_tiles();
        let (vw, vh) = (
            self.geom.twips_of(self.viewport.0) - fx,
            self.geom.twips_of(self.viewport.1) - fy,
        );
        // Only a sheet grows where it jumps.
        if self.sheet.is_some() {
            let need = self.print_of((x + w + vw + fx, y + h + vh + fy));
            self.reach = (self.reach.0.max(need.0), self.reach.1.max(need.1));
        }
        if x >= fx {
            self.scroll.0 = least(x - fx, w, self.scroll.0, vw);
        }
        if y >= fy {
            self.scroll.1 = least(y - fy, h, self.scroll.1, vh);
        }
        self.clamp_scroll();
        if (self.scroll, self.reach) != before {
            cx.notify();
        }
    }

    /// Shows a search match, well clear of the edges.
    pub fn show_found(&mut self, rect: Rect, cx: &mut Context<Self>) {
        self.show(rect, cx);
        let (_, y, _, h) = self.tile_rect(rect);
        let (_, fy) = self.frozen_tiles();
        let before = self.scroll;
        if y >= fy {
            let view = self.geom.twips_of(self.viewport.1) - fy;
            self.scroll.1 = comfortable(y - fy, h, self.scroll.1, view);
        }
        self.clamp_scroll();
        if self.scroll != before {
            cx.notify();
        }
    }

    /// Marks a find step's match; empty clears it.
    pub fn mark_found(&mut self, found: Vec<Rect>, cx: &mut Context<Self>) {
        // Anchored on the first line; the selection gives the rest.
        let mark = match found.first() {
            Some(first) if self.selection.first() == Some(first) => (self.selection.clone(), true),
            _ => (found, false),
        };
        if self.found != mark {
            self.found = mark;
            cx.notify();
        }
    }

    /// Takes the kernel's selection; leaving a match ends its mark.
    pub(super) fn take_selection(&mut self, selection: Vec<Rect>) {
        let (mark, held) = &self.found;
        if *held && selection != *mark {
            self.found = (Vec::new(), false);
        } else if !*held && !mark.is_empty() && selection.first() == mark.first() {
            self.found = (selection.clone(), true);
        }
        self.selection = selection;
    }

    /// Freezes what lies before `frozen`, in print twips.
    pub fn set_frozen(&mut self, frozen: (i32, i32), cx: &mut Context<Self>) {
        if self.frozen != frozen {
            log::info!("lok: frozen at {frozen:?}");
            self.frozen = frozen;
            cx.notify();
        }
    }

    /// Scrolls `rect` into view and puts the cursor there.
    pub fn reveal(&mut self, rect: Rect, cx: &mut Context<Self>) {
        self.show(rect, cx);
        // Clicks land in tile twips.
        let (x, y, _, h) = self.tile_rect(rect);
        log::info!("lok: reveal at {x},{y}");
        for kind in [0, 1] {
            let (count, buttons, modifiers) = (1, 1, 0);
            let y = y + h / 2;
            self.send(Input::Mouse(Mouse {
                kind,
                x,
                y,
                count,
                buttons,
                modifiers,
            }));
        }
    }

    /// The scroll offset in twips.
    pub fn scroll(&self) -> (i32, i32) {
        self.scroll
    }

    /// What the document holds, before a sheet's room ahead.
    fn content(&self) -> (i32, i32) {
        // A fitted page is the page, whatever the cursor reached.
        if self.fit {
            return self.doc_size;
        }
        // The kernel sizes a sheet in tile twips already.
        let reach = self.tile_of(self.reach);
        (self.doc_size.0.max(reach.0), self.doc_size.1.max(reach.1))
    }

    /// The document extent the view may scroll over.
    pub(super) fn extent(&self) -> (i32, i32) {
        let (w, h) = self.content();
        let Some(sheet) = self.sheet.as_ref().filter(|_| !self.fit) else {
            return (w, h);
        };
        // Sheets scroll ahead of the kernel, to their end.
        let end = self.tile_of((sheet.columns.start(sheet.columns.count()), sheet.rows.start(sheet.rows.count())));
        let (fx, fy) = self.frozen_tiles();
        let ahead = (
            fx + self.scroll.0 + 2 * self.geom.twips_of(self.viewport.0),
            fy + self.scroll.1 + 2 * self.geom.twips_of(self.viewport.1),
        );
        (w.max(ahead.0.min(end.0)), h.max(ahead.1.min(end.1)))
    }

    /// The print-twips document point under a view position (LOK-04).
    pub fn doc_point(&self, position: Point<Pixels>) -> (i32, i32) {
        let (at, geom) = self.seen_point(position);
        self.print_at(geom, at)
    }

    /// The tile-twips point under a view position, for the kernel.
    pub(super) fn tile_point(&self, position: Point<Pixels>) -> (i32, i32) {
        let (at, geom) = self.seen_point(position);
        // A held sheet's tile twips are at its own scale.
        if geom == self.geom { at } else { self.tile_of(self.print_at(geom, at)) }
    }

    /// The drawn tile-twips point and geom under a position.
    fn seen_point(&self, position: Point<Pixels>) -> ((i32, i32), Geom) {
        let local = position - self.origin;
        let (scroll, geom, spare) = self.drawn();
        let (ax, ay) = self.axes_at(scroll, geom);
        let at = (
            ax.doc(geom.twips_of(f32::from(local.x) - spare.0)),
            ay.doc(geom.twips_of(f32::from(local.y) - spare.1)),
        );
        (at, geom)
    }

    /// The panes of each axis.
    pub(super) fn axes(&self) -> (super::panes::Axis, super::panes::Axis) {
        self.axes_at(self.scroll, self.geom)
    }

    /// The panes of each axis at `scroll` and `geom`.
    fn axes_at(&self, scroll: (i32, i32), geom: Geom) -> (super::panes::Axis, super::panes::Axis) {
        let axis = |frozen, scroll| super::panes::Axis { frozen, scroll };
        let (fx, fy) = self.tile_at(geom, self.frozen);
        (axis(fx, scroll.0), axis(fy, scroll.1))
    }

    /// Whether a print-twips rectangle intersects the visible panes.
    pub fn is_visible(&self, rect: Rect) -> bool {
        let seen = self.seen();
        let rect = self.tile_rect_at(seen.1, rect);
        rect.2 > 0 && rect.3 > 0 && self.tile_visible(seen, rect)
    }

    /// Whether `rect` shows on the screen last drawn.
    pub fn was_shown(&self, rect: Rect) -> bool {
        let drawn = self.drawn();
        let rect = self.tile_rect_at(drawn.1, rect);
        rect.2 > 0 && rect.3 > 0 && self.tile_visible(drawn, rect)
    }

    pub(super) fn tile_visible(&self, (scroll, geom, _): Seen, (x, y, w, h): Rect) -> bool {
        let (ax, ay) = self.axes_at(scroll, geom);
        ax.visible(x, w, geom.twips_of(self.viewport.0)) && ay.visible(y, h, geom.twips_of(self.viewport.1))
    }

    /// The window point of a print-twips document point (LOK-04).
    pub fn window_point(&self, at: (i32, i32)) -> gpui::Point<Pixels> {
        let seen = self.seen();
        self.tile_window_at(seen, self.tile_at(seen.1, at))
    }

    /// Where a print-twips point was last drawn, for hit tests.
    pub(super) fn hit_point(&self, at: (i32, i32)) -> gpui::Point<Pixels> {
        let drawn = self.drawn();
        self.tile_window_at(drawn, self.tile_at(drawn.1, at))
    }

    /// The window point of a tile-twips point on screen `seen`.
    fn tile_window_at(&self, (scroll, geom, spare): Seen, (x, y): (i32, i32)) -> gpui::Point<Pixels> {
        let (ax, ay) = self.axes_at(scroll, geom);
        let (x, y) = (geom.px_of(ax.show(x)), geom.px_of(ay.show(y)));
        self.origin + point(px(spare.0 + x), px(spare.1 + y))
    }

    /// A document rect in window pixels, panes applied.
    pub fn screen_rect(&self, (x, y, w, h): crate::Rect) -> Bounds<Pixels> {
        Bounds::from_corners(self.window_point((x, y)), self.window_point((x + w, y + h)))
    }

    /// A tile-twips rect in window pixels on screen `seen`.
    pub(super) fn tile_screen_rect(&self, seen: Seen, (x, y, w, h): crate::Rect) -> Bounds<Pixels> {
        Bounds::from_corners(self.tile_window_at(seen, (x, y)), self.tile_window_at(seen, (x + w, y + h)))
    }

    /// The cursor rect in window pixels, on the drawn screen.
    pub fn cursor_bounds(&self) -> Option<Bounds<Pixels>> {
        let seen = self.drawn();
        let mut bounds = self.text_caret(seen)?;
        bounds.size.width = bounds.size.width.max(px(seen.1.px_of(1)));
        Some(bounds)
    }
}

/// The view's scroll, as its bars read and move it.
struct Kept(Entity<LokView>);

impl ScrollModel for Kept {
    fn place(&self, axis: Axis, cx: &App) -> Option<ScrollPlace> {
        let view = self.0.read(cx);
        let (span, full, at) = view.along(axis);
        let shown = view.geom.twips_of(span);
        // Content, or as far as the view went.
        let full = full.max(at + shown);
        (span > 0.0 && full > shown).then(|| ScrollPlace {
            span: px(span),
            shown: shown as f32 / full as f32,
            passed: at as f32 / (full - shown) as f32,
        })
    }

    fn set(&self, axis: Axis, ratio: f32, cx: &mut App) {
        self.0.update(cx, |view, cx| {
            let (span, full, at) = view.along(axis);
            let shown = view.geom.twips_of(span);
            let to = (ratio * (full.max(at + shown) - shown) as f32) as i32;
            match axis {
                Axis::Horizontal => view.scroll.0 = to,
                Axis::Vertical => view.scroll.1 = to,
            }
            view.clamp_scroll();
            cx.notify();
        });
    }

    fn offset(&self, cx: &App) -> Point<Pixels> {
        let (x, y) = self.0.read(cx).scroll;
        point(px(x as f32), px(y as f32))
    }
}

impl LokView {
    /// View pixels, content and scroll twips along `axis`.
    fn along(&self, axis: Axis) -> (f32, i32, i32) {
        let content = self.content();
        match axis {
            Axis::Horizontal => (self.viewport.0, content.0, self.scroll.0),
            Axis::Vertical => (self.viewport.1, content.1, self.scroll.1),
        }
    }

    /// A bar each way; none where everything shows.
    pub(super) fn bars(this: &Entity<Self>) -> [Scrollbar; 2] {
        let kept = Rc::new(Kept(this.clone()));
        let id = this.entity_id().as_u64();
        [
            Scrollbar::new(("lok-bar-x", id), ScrollSource::Model(kept.clone()), Axis::Horizontal),
            Scrollbar::new(("lok-bar-y", id), ScrollSource::Model(kept), Axis::Vertical),
        ]
    }
}

/// Keeps a span in the middle three fifths, else centres.
fn comfortable(start: i32, len: i32, scroll: i32, view: i32) -> i32 {
    let margin = view / 5;
    let inside = start >= scroll + margin && start + len <= scroll + view - margin;
    if inside { scroll } else { start + len / 2 - view / 2 }
}

/// The scroll nearest `scroll` that shows `start..start + len`.
pub(super) fn least(start: i32, len: i32, scroll: i32, view: i32) -> i32 {
    // A span wider than the view keeps covering it.
    let end = start + len - view;
    scroll.clamp(start.min(end), start.max(end))
}

#[cfg(test)]
mod tests {
    use super::comfortable;

    #[test]
    fn a_match_near_an_edge_is_centred() {
        // Barely inside the bottom edge, then far below.
        assert_eq!(comfortable(1_960, 20, 1_000, 1_000), 1_470);
        assert_eq!(comfortable(5_000, 20, 1_000, 1_000), 4_510);
        // Near the top, under the find box.
        assert_eq!(comfortable(1_050, 20, 1_000, 1_000), 560);
    }

    #[test]
    fn a_match_in_the_middle_stays_put() {
        for start in [1_200, 1_500, 1_780] {
            assert_eq!(comfortable(start, 20, 1_000, 1_000), 1_000);
        }
    }
}
