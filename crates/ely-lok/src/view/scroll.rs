//! Scrolling the page view (LOK-04).

use std::rc::Rc;

use ely_gpui_component::layout::{ScrollModel, ScrollPlace, ScrollSource, Scrollbar};
use gpui::{
    App, Axis, Bounds, Context, Entity, Hsla, Pixels, Point, ScrollDelta, ScrollEvent, Window,
    point, px,
};

use super::{Geom, LokView, input::Input, panes::Split, reveal::Seen};
use crate::{Mouse, Rect};

impl LokView {
    /// Scrolls by screen pixels, clamped to the document (LOK-04).
    pub(super) fn scroll_by(&mut self, dx: f32, dy: f32, cx: &mut Context<Self>) {
        let dx = self.along_x(dx);
        let by = [self.geom.twips_of(dx), self.geom.twips_of(dy), 0, 0];
        self.move_by(by, cx);
    }

    /// Keeps the viewport inside the document (LOK-04).
    pub(super) fn clamp_scroll(&mut self) {
        let ((mx, my), (ox, oy)) = self.scroll_limits();
        self.scroll = (self.scroll.0.clamp(0, mx), self.scroll.1.clamp(0, my));
        if let Some(split) = self.split.as_mut() {
            split.first = (split.first.0.clamp(0, ox), split.first.1.clamp(0, oy));
        }
        self.let_go_of_pick();
    }

    /// The farthest main scroll and first-pane start, in twips.
    pub(super) fn scroll_limits(&self) -> ((i32, i32), (i32, i32)) {
        let (vw, vh) = (
            self.geom.twips_of(self.viewport.0),
            self.geom.twips_of(self.viewport.1),
        );
        let extent = self.extent();
        let ((fx, fy), (lx, ly)) = (self.frozen_tiles(), self.lead());
        // Wide, so an extent near the integer's end cannot wrap.
        let room = |parts: [i32; 4]| {
            let [end, view, first, lead] = parts.map(i64::from);
            (end - view + first - lead).clamp(0, i64::from(i32::MAX)) as i32
        };
        (
            (room([extent.0, vw, fx, lx]), room([extent.1, vh, fy, ly])),
            (room([extent.0, 0, -fx, 0]), room([extent.1, 0, -fy, 0])),
        )
    }

    /// Scrolls the wheel in twips, clamped to the document (LOK-04).
    pub(super) fn on_scroll(
        &mut self,
        event: &ScrollEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.wheel_scroll(event, cx);
    }

    /// Scrolls by a wheel event; split panes scroll apart.
    pub(super) fn wheel_scroll(&mut self, event: &ScrollEvent, cx: &mut Context<Self>) {
        let ((dx, dy), lines) = match event.delta {
            ScrollDelta::Pixels(point) => ((f32::from(point.x), f32::from(point.y)), None),
            ScrollDelta::Lines(point) => ((point.x * 40.0, point.y * 40.0), Some(point)),
        };
        let dx = self.along_x(dx);
        let mut by = [self.geom.twips_of(dx), self.geom.twips_of(dy), 0, 0];
        // The pointer's pane takes each axis's share.
        let (left, upper) = self.first_panes(event.position);
        if left {
            by.swap(0, 2);
        }
        if upper {
            by.swap(1, 3);
        }
        let Some(lines) = lines else {
            return self.move_by(by, cx);
        };
        // A notch moves each pane at most what it shows.
        let ((fx, fy), (vw, vh)) = (
            self.frozen_tiles(),
            (
                self.geom.twips_of(self.viewport.0),
                self.geom.twips_of(self.viewport.1),
            ),
        );
        let shown = [vw - fx, vh - fy, fx, fy].map(|shown| shown.max(0));
        let by = std::array::from_fn(|at| by[at].clamp(-shown[at], shown[at]));
        // Fractions come from touchpads and fine wheels: no glide.
        let whole = |lines: f32| lines.fract() == 0.0;
        match whole(lines.x) && whole(lines.y) {
            true => self.glide_by(by, cx),
            false => self.move_by(by, cx),
        }
    }

    /// A newly selected object, such as a chart, shows.
    pub(super) fn follow_graphic(&mut self, frame: Option<Rect>, cx: &mut Context<Self>) {
        if let (None, Some(frame), true) = (self.graphic, frame, self.viewport.1 > 0.0) {
            self.show(frame, cx);
        }
    }

    /// Scrolls print-twips `rect` into view; frozen parts always show.
    pub fn show(&mut self, rect: Rect, cx: &mut Context<Self>) {
        self.stop_glide();
        let before = (self.scroll, self.reach, self.split);
        let (x, y, w, h) = self.tile_rect(rect);
        let ((fx, fy), (lx, ly)) = (self.frozen_tiles(), self.lead());
        let (vw, vh) = (
            self.geom.twips_of(self.viewport.0) - fx,
            self.geom.twips_of(self.viewport.1) - fy,
        );
        // Only a sheet grows where it jumps.
        if self.sheet.is_some() {
            let need = self.print_of((x + w + vw + fx, y + h + vh + fy));
            self.reach = (self.reach.0.max(need.0), self.reach.1.max(need.1));
        }
        // A pane holding it whole stays; else the active moves.
        let ((ax, ay), active) = (self.axes(), self.split.map(|split| split.active));
        if let (false, Some((true, _)), Some(split)) = (ax.holds(x, w), active, self.split.as_mut())
        {
            split.first.0 = least(x, w, split.first.0, fx);
        } else if !ax.holds(x, w) && x >= lx {
            self.scroll.0 = least(x - lx, w, self.scroll.0, vw);
        }
        if let (false, Some((_, true)), Some(split)) = (ay.holds(y, h), active, self.split.as_mut())
        {
            split.first.1 = least(y, h, split.first.1, fy);
        } else if !ay.holds(y, h) && y >= ly {
            self.scroll.1 = least(y - ly, h, self.scroll.1, vh);
        }
        self.clamp_scroll();
        if (self.scroll, self.reach, self.split) != before {
            cx.notify();
        }
    }

    /// Shows a search match, well clear of the edges.
    pub fn show_found(&mut self, rect: Rect, cx: &mut Context<Self>) {
        // `show` ends any glide first.
        self.show(rect, cx);
        let (_, y, _, h) = self.tile_rect(rect);
        let ((_, fy), (_, ly)) = (self.frozen_tiles(), self.lead());
        let before = self.scroll;
        if y >= ly {
            let view = self.geom.twips_of(self.viewport.1) - fy;
            self.scroll.1 = comfortable(y - ly, h, self.scroll.1, view);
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

    /// Freezes before `frozen`, in print twips.
    pub fn set_frozen(&mut self, frozen: (i32, i32), cx: &mut Context<Self>) {
        if self.frozen != frozen {
            self.stop_glide();
            log::info!("lok: frozen at {frozen:?}");
            // A new freeze ends a split; unfreezing reports stepwise.
            if self.frozen == (0, 0) {
                self.split = None;
            }
            self.frozen = frozen;
            cx.notify();
        }
    }

    /// Splits at the cell cursor, or ends the split.
    pub fn toggle_split(&mut self, cx: &mut Context<Self>) {
        self.stop_glide();
        if self.split.is_some() {
            // The second panes' cells stay where they are.
            let (fx, fy) = self.frozen_tiles();
            self.split = None;
            self.scroll = ((self.scroll.0 - fx).max(0), (self.scroll.1 - fy).max(0));
            log::info!("lok: split ended");
            self.clamp_scroll();
            return cx.notify();
        }
        let Some(cursor) = self.cell.cursor else {
            return log::warn!("lok: no cell cursor to split at");
        };
        let at = self.flip(self.window_point((cursor.0, cursor.1))) - self.origin;
        let (x, y) = (
            f32::from(at.x) - self.spare.0,
            f32::from(at.y) - self.spare.1,
        );
        let inside = |at: f32, length: f32| if at > 0.0 && at < length { at } else { 0.0 };
        let mut size = (inside(x, self.viewport.0), inside(y, self.viewport.1));
        // At the top left, split the middle, as Excel does.
        if size == (0.0, 0.0) {
            size = (self.viewport.0 / 2.0, self.viewport.1 / 2.0);
        }
        log::info!("lok: split at {size:?} pixels");
        // Each pane goes on from what showed there.
        let (ax, ay) = self.axes();
        let (fx, fy) = (self.geom.twips_of(size.0), self.geom.twips_of(size.1));
        self.split = Some(Split {
            size,
            first: (ax.doc(0), ay.doc(0)),
            active: (false, false),
        });
        self.scroll = (ax.doc(fx), ay.doc(fy));
        self.clamp_scroll();
        cx.notify();
    }

    /// A shared cell shows in the pane clicked last.
    pub(super) fn activate_pane(&mut self, position: Point<Pixels>) {
        let active = self.first_panes(position);
        if let Some(split) = self.split.as_mut() {
            split.active = active;
        }
    }

    /// Per axis, whether `position` lies in a split's first pane.
    pub(super) fn first_panes(&self, position: Point<Pixels>) -> (bool, bool) {
        let local = self.flip(position) - self.origin;
        self.split.map_or((false, false), |split| {
            (
                f32::from(local.x) - self.spare.0 < split.size.0,
                f32::from(local.y) - self.spare.1 < split.size.1,
            )
        })
    }

    /// The split's first panes' size in pixels, if split.
    pub fn split(&self) -> Option<(f32, f32)> {
        self.split.map(|split| split.size)
    }

    /// Each pane along an axis: its print-twips start and end.
    pub fn panes_along(&self, column: bool) -> Vec<(i32, i32)> {
        let (scroll, geom, _, split, _) = self.seen();
        let (ax, ay) = self.axes_at(scroll, geom, split);
        let (axis, view) = if column {
            (ax, self.viewport.0)
        } else {
            (ay, self.viewport.1)
        };
        let print = |tile: i32| {
            let at = self.print_at(geom, (tile, tile));
            if column { at.0 } else { at.1 }
        };
        axis.panes(geom.twips_of(view))
            .into_iter()
            .map(|(start, end, _)| (print(start), print(end)))
            .collect()
    }

    /// Pixels from the start edge where `at` shows in `pane`.
    pub fn place_in(&self, column: bool, pane: usize, at: i32) -> f32 {
        let (scroll, geom, spare, split, _) = self.seen();
        let (ax, ay) = self.axes_at(scroll, geom, split);
        let (axis, view, spare) = if column {
            (ax, self.viewport.0, spare.0)
        } else {
            (ay, self.viewport.1, spare.1)
        };
        let tile = self.tile_at(geom, (at, at));
        let tile = if column { tile.0 } else { tile.1 };
        let panes = axis.panes(geom.twips_of(view));
        let (start, _, from) = panes[pane.min(panes.len() - 1)];
        spare + geom.px_of(from + tile - start)
    }

    /// Scrolls `rect` into view and puts the cursor there.
    pub fn reveal(&mut self, rect: Rect, cx: &mut Context<Self>) {
        self.show(rect, cx);
        if self.covered {
            return;
        }
        // The click below must not paint with an armed brush.
        if self.state(".uno:FormatPaintbrush") == Some("true")
            && let Err(error) = self.run("format.paint", &[])
        {
            return log::error!("lok: the brush stays armed: {error}");
        }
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
        let end = self.tile_of((
            sheet.columns.start(sheet.columns.count()),
            sheet.rows.start(sheet.rows.count()),
        ));
        // Either pane scrolling ahead extends the sheet.
        let (lx, ly) = self.lead();
        let (ox, oy) = self.split.map_or((0, 0), |split| split.first);
        // Saturating: a huge wheel step may aim far past it.
        let ahead = |lead: i32, scroll: i32, first: i32, view: f32| {
            let twice = self.geom.twips_of(view).saturating_mul(2);
            lead.saturating_add(scroll).max(first).saturating_add(twice)
        };
        let ahead = (
            ahead(lx, self.scroll.0, ox, self.viewport.0),
            ahead(ly, self.scroll.1, oy, self.viewport.1),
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
        if geom == self.geom {
            at
        } else {
            self.tile_of(self.print_at(geom, at))
        }
    }

    /// The drawn tile-twips point and geom under a position.
    fn seen_point(&self, position: Point<Pixels>) -> ((i32, i32), Geom) {
        let local = self.flip(position) - self.origin;
        let seen @ (scroll, geom, spare, split, _) = self.drawn();
        let (ax, ay) = self.axes_at(scroll, geom, split);
        let y = ay.doc(geom.twips_of(f32::from(local.y) - spare.1));
        let x = ax.doc(geom.twips_of(f32::from(local.x) - spare.0));
        // A held handle or border keeps its starting page.
        let page = self.held_y().unwrap_or(y);
        ((x - self.shift_at(seen, page), y), geom)
    }

    /// The panes of each axis.
    pub(super) fn axes(&self) -> (super::panes::Axis, super::panes::Axis) {
        self.axes_at(self.scroll, self.geom, self.split)
    }

    /// The panes of each axis at `scroll` and `geom`.
    fn axes_at(
        &self,
        scroll: (i32, i32),
        geom: Geom,
        split: Option<Split>,
    ) -> (super::panes::Axis, super::panes::Axis) {
        let ((fx, fy), (lx, ly)) = (self.frozen_at(geom, split), self.lead_at(geom, split));
        let (ox, oy) = split.map_or((0, 0), |split| split.first);
        let (ix, iy) = split.map_or((false, false), |split| split.active);
        let (vx, vy) = (
            geom.twips_of(self.viewport.0),
            geom.twips_of(self.viewport.1),
        );
        let axis = |frozen, first, second, view, first_active| super::panes::Axis {
            frozen,
            first,
            second,
            view,
            first_active,
            split: split.is_some(),
        };
        (
            axis(fx, ox, lx + scroll.0, vx, ix),
            axis(fy, oy, ly + scroll.1, vy, iy),
        )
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

    pub(super) fn tile_visible(
        &self,
        seen @ (scroll, geom, _, split, _): Seen,
        (x, y, w, h): Rect,
    ) -> bool {
        let (ax, ay) = self.axes_at(scroll, geom, split);
        ax.visible(
            x + self.shift_at(seen, y),
            w,
            geom.twips_of(self.viewport.0),
        ) && ay.visible(y, h, geom.twips_of(self.viewport.1))
    }

    /// The window point of a print-twips document point (LOK-04).
    pub fn window_point(&self, at: (i32, i32)) -> gpui::Point<Pixels> {
        let seen = self.seen();
        self.tile_window_at(seen, self.tile_at(seen.1, at))
    }

    /// `at` placed by the page holding `page`; a frame's handles.
    pub(super) fn window_point_on(&self, at: (i32, i32), page: i32) -> gpui::Point<Pixels> {
        let seen = self.seen();
        let (x, y) = self.tile_at(seen.1, at);
        let dx = self.shift_at(seen, page) - self.shift_at(seen, y);
        self.tile_window_at(seen, (x + dx, y))
    }

    /// Where a print-twips point was last drawn, for hit tests.
    pub(super) fn hit_point(&self, at: (i32, i32)) -> gpui::Point<Pixels> {
        let drawn = self.drawn();
        self.tile_window_at(drawn, self.tile_at(drawn.1, at))
    }

    /// The window point of a tile-twips point on screen `seen`.
    fn tile_window_at(
        &self,
        seen @ (scroll, geom, spare, split, _): Seen,
        (x, y): (i32, i32),
    ) -> gpui::Point<Pixels> {
        let (ax, ay) = self.axes_at(scroll, geom, split);
        let (x, y) = (
            geom.px_of(ax.show(x + self.shift_at(seen, y))),
            geom.px_of(ay.show(y)),
        );
        self.flip(self.origin + point(px(spare.0 + x), px(spare.1 + y)))
    }

    /// A document rect in window pixels, panes applied.
    pub fn screen_rect(&self, rect: crate::Rect) -> Bounds<Pixels> {
        let seen = self.seen();
        self.tile_screen_rect(seen, self.tile_rect_at(seen.1, rect))
    }

    /// A tile-twips area in window pixels across every pane.
    pub(super) fn tile_area_rect(&self, seen: Seen, (x, y, w, h): crate::Rect) -> Bounds<Pixels> {
        // Corners in document order; the whole rect flips once.
        let corner = |at| self.flip(self.tile_window_at(seen, at));
        self.flip_bounds(Bounds::from_corners(corner((x, y)), corner((x + w, y + h))))
    }

    /// A tile-twips rect in window pixels on screen `seen`.
    pub(super) fn tile_screen_rect(&self, seen: Seen, (x, y, w, h): crate::Rect) -> Bounds<Pixels> {
        self.placed_rect(seen, (x + self.shift_at(seen, y), y, w, h))
    }

    pub(super) fn placed_rect(
        &self,
        (scroll, geom, spare, split, _): Seen,
        (x, y, w, h): crate::Rect,
    ) -> Bounds<Pixels> {
        let (ax, ay) = self.axes_at(scroll, geom, split);
        let ((x0, x1), (y0, y1)) = (ax.span(x, w), ay.span(y, h));
        let corner = |x: i32, y: i32| {
            self.origin + point(px(spare.0 + geom.px_of(x)), px(spare.1 + geom.px_of(y)))
        };
        self.flip_bounds(Bounds::from_corners(corner(x0, y0), corner(x1, y1)))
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
pub(super) struct Kept(pub(super) Entity<LokView>);

impl ScrollModel for Kept {
    fn place(&self, axis: Axis, cx: &App) -> Option<ScrollPlace> {
        self.0.read(cx).bar_place(axis)
    }

    fn set(&self, axis: Axis, ratio: f32, cx: &mut App) {
        self.0.update(cx, |view, cx| {
            view.stop_glide();
            let (span, full, at) = view.along(axis);
            let shown = view.geom.twips_of(span);
            // A mirrored sheet's bar runs from the right.
            let ratio = match axis {
                Axis::Horizontal if view.mirrored => 1.0 - ratio,
                _ => ratio,
            };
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

    /// Where a bar along `axis` stands.
    pub(super) fn bar_place(&self, axis: Axis) -> Option<ScrollPlace> {
        let (span, full, at) = self.along(axis);
        let shown = self.geom.twips_of(span);
        // Content, or as far as the view went.
        let full = full.max(at + shown);
        let passed = at as f32 / (full - shown) as f32;
        let passed = match axis {
            Axis::Horizontal if self.mirrored => 1.0 - passed,
            _ => passed,
        };
        (span > 0.0 && full > shown).then(|| ScrollPlace {
            span: px(span),
            shown: shown as f32 / full as f32,
            passed,
        })
    }

    /// Both bars; over a page, each stands out on `paper`.
    pub(super) fn bars(this: &Entity<Self>, paper: Hsla, paged: (bool, bool)) -> [Scrollbar; 2] {
        let kept = Rc::new(Kept(this.clone()));
        let id = this.entity_id().as_u64();
        let on = |bar: Scrollbar, paged: bool| if paged { bar.over(paper) } else { bar };
        [
            on(
                Scrollbar::new(
                    ("lok-bar-x", id),
                    ScrollSource::Model(kept.clone()),
                    Axis::Horizontal,
                ),
                paged.0,
            ),
            on(
                Scrollbar::new(("lok-bar-y", id), ScrollSource::Model(kept), Axis::Vertical),
                paged.1,
            ),
        ]
    }

    /// Shared by overlays and their inverse hit tests.
    pub(super) fn shift_at(&self, seen: Seen, y: i32) -> i32 {
        if seen.4 == 0 {
            return 0;
        }
        let pages = self.layout_of(seen);
        let next = pages.partition_point(|p| p.1 <= y);
        pages
            .get(next.saturating_sub(1))
            .map_or(0, |&page| paper_shift(seen, page))
    }

    /// Page frames in window pixels; a sheet is one frame.
    pub(super) fn page_frames(&self) -> Vec<Bounds<Pixels>> {
        self.papers(self.seen()).map(|(bounds, _)| bounds).collect()
    }

    /// Each page clips its own copy of a shared tile.
    pub(super) fn papers(&self, seen: Seen) -> impl Iterator<Item = super::reveal::Paper> {
        let single = self.pages.is_empty().then(|| {
            let (w, h) = self.extent();
            (self.tile_area_rect(seen, (0, 0, w, h)), px(0.0))
        });
        single
            .into_iter()
            .chain(self.pages.iter().map(move |&page| {
                let dx = paper_shift(seen, page);
                let (x, y, w, h) = self.tile_rect_at(seen.1, page);
                (
                    self.placed_rect(seen, (x + dx, y, w, h)),
                    px(seen.1.px_of(dx)),
                )
            }))
    }
}

/// Centre narrower pages within Writer's left-aligned stack.
pub(super) fn paper_shift((scroll, _, _, _, across): Seen, (x, _, width, _): Rect) -> i32 {
    if across > 0 && width <= across {
        scroll.0 + (across - width) / 2 - x
    } else {
        0
    }
}

/// Whether pages lie under most of each thumb: bottom, right.
pub(super) fn paged(
    pages: &[Bounds<Pixels>],
    room: Bounds<Pixels>,
    (track, thickness, least): (Pixels, Pixels, Pixels),
    places: [Option<ScrollPlace>; 2],
) -> (bool, bool) {
    let on = |place: &Option<ScrollPlace>, axis: Axis| {
        let Some(place) = place else {
            return false;
        };
        // Where the bar lays the thumb.
        let length = (place.span * place.shown).max(least).min(place.span);
        let start = (place.span - length) * place.passed;
        // The bar centres its thumb in the track.
        let middle = track.max(thickness) / 2.0;
        let (line, from) = match axis {
            Axis::Horizontal => (room.bottom() - middle, room.left()),
            Axis::Vertical => (room.right() - middle, room.top()),
        };
        let (a, b) = (from + start, from + start + length);
        let covered = pages.iter().fold(Pixels::ZERO, |sum, p| {
            let ((low, high), (lo, hi)) = match axis {
                Axis::Horizontal => ((p.top(), p.bottom()), (p.left(), p.right())),
                Axis::Vertical => ((p.left(), p.right()), (p.top(), p.bottom())),
            };
            match low <= line && line <= high {
                true => sum + (hi.min(b) - lo.max(a)).max(Pixels::ZERO),
                false => sum,
            }
        });
        covered * 2.0 >= length
    };
    (
        on(&places[0], Axis::Horizontal),
        on(&places[1], Axis::Vertical),
    )
}

/// Keeps a span in the middle three fifths, else centres.
fn comfortable(start: i32, len: i32, scroll: i32, view: i32) -> i32 {
    let margin = view / 5;
    let inside = start >= scroll + margin && start + len <= scroll + view - margin;
    if inside {
        scroll
    } else {
        start + len / 2 - view / 2
    }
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
