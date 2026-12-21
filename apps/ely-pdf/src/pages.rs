//! Only the pages on screen, drawn in tiles (PDF-01, PERF-05).

use std::sync::Arc;

use ely_gpui_component::theme::ActiveTheme as _;
use gpui::{
    AnyElement, Axis, Bounds, Context, DispatchPhase, HitboxBehavior, InteractiveElement as _,
    IntoElement, MouseButton, MouseDownEvent, ParentElement as _, PinchEvent, Pixels, Point,
    RenderImage, StatefulInteractiveElement as _, Styled as _, Window, canvas, div, point, px,
    size,
};
use image::{Frame, ImageBuffer, Rgba};

use crate::layout::{GAP, Layout, Mode, Placed, layout, pair};
use crate::view::{PdfView, Reported};

/// A tile's side in device pixels.
pub const TILE: i32 = 512;

/// Max pixels in one batched render: 16 MiB BGRA.
const BATCH_PIXELS: u64 = 4 * 1024 * 1024;

/// A page tile at one scale and turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TileKey {
    pub page: usize,
    /// Device pixels a point, times a thousand.
    pub scale: u32,
    pub rotate: i32,
    pub tx: i32,
    pub ty: i32,
}

/// A page point in its turned frame, still in points.
pub fn to_view((x, y): (f32, f32), (w, h): (f32, f32), rotate: i32) -> (f32, f32) {
    match rotate.rem_euclid(360) {
        90 => (h - y, x),
        180 => (w - x, h - y),
        270 => (y, w - x),
        _ => (x, y),
    }
}

/// The page point under a turned-frame point.
pub fn from_view((x, y): (f32, f32), (w, h): (f32, f32), rotate: i32) -> (f32, f32) {
    match rotate.rem_euclid(360) {
        90 => (y, h - x),
        180 => (w - x, h - y),
        270 => (w - y, x),
        _ => (x, y),
    }
}

/// A page rectangle on screen, relative to its placed page.
pub fn rect_on(rect: [f32; 4], size: (f32, f32), rotate: i32, scale: f32) -> (f32, f32, f32, f32) {
    let a = to_view((rect[0], rect[1]), size, rotate);
    let b = to_view((rect[2], rect[3]), size, rotate);
    let (x0, y0) = (a.0.min(b.0), a.1.min(b.1));
    let (x1, y1) = (a.0.max(b.0), a.1.max(b.1));
    (x0 * scale, y0 * scale, (x1 - x0) * scale, (y1 - y0) * scale)
}

/// Tiles covering `[from, to)` view pixels of a `side`-pixel page.
pub(crate) fn span(from: f32, to: f32, sf: f32, side: i32) -> std::ops::RangeInclusive<i32> {
    let first = (from.max(0.0) * sf).floor() as i32 / TILE;
    let last = ((to * sf).ceil() as i32 - 1).min(side - 1).max(0) / TILE;
    first..=last
}

/// Draws `image`, logging failure and first success (PERF-05).
fn drawn_tile(
    image: Arc<RenderImage>,
    page: usize,
    view: gpui::Entity<PdfView>,
) -> gpui::Canvas<()> {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, cx| match window.paint_image(
            bounds,
            bounds,
            Default::default(),
            image.clone(),
            0,
            false,
        ) {
            Ok(()) => view.update(cx, |view, _| {
                if !view.drawn && bounds.size.width > px(0.0) && bounds.size.height > px(0.0) {
                    log::info!("pdf: first tile drawn, page {page}");
                    view.drawn = true;
                    ely_platform::startup::document_shown("the first tile drew");
                    window.refresh();
                }
                view.painted.push((bounds, image));
            }),
            Err(error) => log::error!("pdf: drawing a page failed: {error}"),
        },
    )
}

/// A tile as an image; GPUI takes BGRA.
pub(crate) fn picture((w, h): (u32, u32), bgra: Vec<u8>) -> Option<Arc<RenderImage>> {
    let image = ImageBuffer::<Rgba<u8>, _>::from_raw(w, h, bgra)?;
    Some(Arc::new(RenderImage::new([Frame::new(image)])))
}

/// One batched render box and its missing tiles.
pub(crate) struct Batch {
    pub first: TileKey,
    pub region: [i32; 4],
    pub items: Vec<(TileKey, [i32; 4])>,
}

/// Packs missing tiles of one page into one render box.
pub(crate) fn batch(
    wanted: &[(TileKey, [i32; 4])],
    solo: &std::collections::HashSet<TileKey>,
) -> Option<Batch> {
    let &(first, rect) = wanted.first()?;
    if rect[2] <= 0 || rect[3] <= 0 {
        return None;
    }
    if solo.contains(&first) {
        return Some(Batch {
            first,
            region: rect,
            items: vec![(first, rect)],
        });
    }
    let mut bounds = [rect[0], rect[1], rect[0] + rect[2], rect[1] + rect[3]];
    let mut items = vec![(first, rect)];
    let mut area = (rect[2] as u64) * (rect[3] as u64);
    for &(key, r) in &wanted[1..] {
        if (key.page, key.scale, key.rotate) != (first.page, first.scale, first.rotate) {
            break;
        }
        if r[2] <= 0
            || r[3] <= 0
            || solo.contains(&key)
            || items.iter().any(|(seen, _)| *seen == key)
        {
            continue;
        }
        let next = [
            bounds[0].min(r[0]),
            bounds[1].min(r[1]),
            bounds[2].max(r[0] + r[2]),
            bounds[3].max(r[1] + r[3]),
        ];
        let (w, h) = ((next[2] - next[0]) as u64, (next[3] - next[1]) as u64);
        let next_area = area + (r[2] as u64) * (r[3] as u64);
        if w * h > BATCH_PIXELS || next_area * 2 < w * h {
            continue;
        }
        bounds = next;
        area = next_area;
        items.push((key, r));
    }
    let region = [
        bounds[0],
        bounds[1],
        bounds[2] - bounds[0],
        bounds[3] - bounds[1],
    ];
    Some(Batch {
        first,
        region,
        items,
    })
}

/// Slices a batched BGRA region into per-tile images.
pub(crate) fn slice(
    region: [i32; 4],
    bgra: Vec<u8>,
    items: &[(TileKey, [i32; 4])],
) -> Option<Vec<(TileKey, Arc<RenderImage>)>> {
    if let &[(key, rect)] = items
        && rect == region
    {
        return Some(vec![(
            key,
            picture((rect[2] as u32, rect[3] as u32), bgra)?,
        )]);
    }
    let stride = usize::try_from(region[2]).ok()?.checked_mul(4)?;
    let mut out = Vec::with_capacity(items.len());
    for &(key, rect) in items {
        let x = usize::try_from(rect[0] - region[0]).ok()?;
        let y = usize::try_from(rect[1] - region[1]).ok()?;
        let (w, h) = (
            usize::try_from(rect[2]).ok()?,
            usize::try_from(rect[3]).ok()?,
        );
        let row_bytes = w.checked_mul(4)?;
        let mut buf = Vec::with_capacity(row_bytes.checked_mul(h)?);
        for row in 0..h {
            let start = (y + row)
                .checked_mul(stride)?
                .checked_add(x.checked_mul(4)?)?;
            buf.extend_from_slice(bgra.get(start..start + row_bytes)?);
        }
        out.push((key, picture((w as u32, h as u32), buf)?));
    }
    Some(out)
}

impl PdfView {
    /// The layout in the room last painted.
    pub fn laid_out(&self) -> Layout {
        let room = (
            f32::from(self.room.size.width),
            f32::from(self.room.size.height),
        );
        layout(
            &self.sizes,
            self.rotate,
            (self.mode, self.zoom),
            room,
            self.current,
        )
    }

    /// Percent of actual size, as the default zoom.
    pub fn percent(&self) -> u32 {
        (self.laid_out().scale / crate::layout::ACTUAL * 100.0).round() as u32
    }

    /// A window point as (page, point on it), if any.
    pub fn page_at(&self, at: Point<Pixels>) -> Option<(usize, (f32, f32))> {
        let laid = self.laid_out();
        let offset = self.scroll.offset();
        let x = f32::from(at.x - self.room.origin.x - offset.x);
        let y = f32::from(at.y - self.room.origin.y - offset.y);
        let place = laid
            .placed
            .iter()
            .find(|p| x >= p.x && x < p.x + p.w && y >= p.y && y < p.y + p.h)?;
        let local = ((x - place.x) / laid.scale, (y - place.y) / laid.scale);
        Some((
            place.page,
            from_view(local, self.sizes[place.page], self.rotate),
        ))
    }

    /// Freezes `page`'s place in the window for a gesture.
    pub fn grip(&mut self, page: usize) {
        let (laid, offset) = (self.laid_out(), self.scroll.offset());
        self.grip = laid.placed.iter().find(|p| p.page == page).map(|place| {
            let origin = point(
                self.room.origin.x + offset.x + px(place.x),
                self.room.origin.y + offset.y + px(place.y),
            );
            (page, origin, laid.scale)
        });
    }

    /// A window point on the gripped page, as pressed.
    pub fn held_at(&self, at: Point<Pixels>) -> Option<(usize, (f32, f32))> {
        let (page, origin, scale) = self.grip?;
        let local = (
            f32::from(at.x - origin.x) / scale,
            f32::from(at.y - origin.y) / scale,
        );
        Some((page, from_view(local, self.sizes[page], self.rotate)))
    }

    /// Pages in view, and which; missing tiles asked.
    pub fn page_view(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (AnyElement, Vec<usize>) {
        if self.measured == self.sizes.len()
            && self.room.size.width > px(0.0)
            && self.room.size.height > px(0.0)
            && let Some(reading) = self.restore_view.take()
        {
            self.restore_reading(reading, cx);
        }
        let sf = window.scale_factor();
        self.painted.clear();
        let (sunken, paper) = (cx.theme().colors.sunken, gpui::white());
        let laid = self.laid_out();
        if let Some((x, y)) = self.go_to.take() {
            // A jump ends any glide.
            self.glide = None;
            self.scroll.set_offset(point(px(-x), px(-y)));
        }
        // Before the pages shown are found, so they follow.
        self.glide_frame(window, cx);
        self.autoscroll_frame(window, cx);
        let (left, top) = (
            -f32::from(self.scroll.offset().x),
            -f32::from(self.scroll.offset().y),
        );
        let showing = self.showing(sf);
        // Half a page past a jump's lead counts.
        let ahead = |p: &Placed| match self.mode {
            Mode::Horizontal => p.x + p.w > left + (GAP * 3.0).min(GAP + p.w / 2.0),
            _ => p.y + p.h > top + (GAP * 3.0).min(GAP * 2.0 + p.h / 2.0),
        };
        let room = (
            f32::from(self.room.size.width),
            f32::from(self.room.size.height),
        );
        // Pages past the end never reach the edge.
        let ended = match self.mode {
            Mode::Horizontal => left + room.0 >= laid.size.0 - 0.5,
            _ => top + room.1 >= laid.size.1 - 0.5,
        };
        // The current page: first showing more than a sliver.
        if let Some(first) = showing.iter().map(|s| s.place).find(|p| ahead(p)) {
            let held = showing.iter().any(|s| s.place.page == self.current);
            let now = match self.mode {
                Mode::Single => self.current,
                // Either page of a pair in view may be current.
                Mode::Two | Mode::Book
                    if held && pair(self.mode, first.page) == pair(self.mode, self.current) =>
                {
                    self.current
                }
                _ if ended
                    && showing
                        .iter()
                        .any(|s| s.place.page == self.current && ahead(&s.place)) =>
                {
                    self.current
                }
                _ => first.page,
            };
            if now != self.current {
                self.current = now;
                cx.emit(Reported);
            }
        }
        let missing = |screen: &[crate::backdrop::Showing]| -> Vec<(TileKey, [i32; 4])> {
            let keys = screen.iter().flat_map(|s| s.keys.iter().copied());
            keys.filter(|(key, _)| !self.tiles.contains_key(key) && !self.failed.contains(key))
                .collect()
        };
        let ahead = self.ahead(sf);
        let mut wanted = missing(&showing);
        if wanted.is_empty() {
            if let Some(since) = self.filling.take() {
                log::debug!("pdf: screen complete in {} ms", since.elapsed().as_millis());
            }
            // The screen first; then the next turn's.
            wanted = missing(&ahead);
        } else {
            self.filling.get_or_insert_with(std::time::Instant::now);
        }
        self.lit.begin();
        let pages: Vec<(Placed, Vec<AnyElement>)> = showing
            .iter()
            .map(|s| {
                let (w, h) = (s.place.w, s.place.h);
                let pieces = self.pieces(s);
                let picked = self.picked_text(&s.place, &pieces, laid.scale, cx);
                let mut tiles: Vec<AnyElement> = pieces
                    .into_iter()
                    .map(|(image, at)| {
                        drawn_tile(image, s.place.page, cx.entity())
                            .absolute()
                            .left(px(at[0] * w))
                            .top(px(at[1] * h))
                            .w(px(at[2] * w))
                            .h(px(at[3] * h))
                            .into_any_element()
                    })
                    .collect();
                tiles.extend(picked);
                (s.place, tiles)
            })
            .collect();
        self.lit.end(&mut self.retired);
        self.settle(&showing, &ahead);
        let pages_shown: Vec<usize> = showing.iter().map(|s| s.place.page).collect();
        self.ask_layers(&pages_shown, cx);
        self.ask_notes(pages_shown.iter().copied(), cx);
        self.paint(wanted, cx);
        let pages: Vec<AnyElement> = pages
            .into_iter()
            .map(|(place, tiles)| {
                let mut marks = self.page_marks(&place, laid.scale, cx);
                marks.extend(self.edit_marks(&place, laid.scale, cx));
                marks.extend(self.region_marks(&place, laid.scale, cx));
                marks.extend(self.note_marks(&place, laid.scale, cx));
                div()
                    .absolute()
                    .left(px(place.x))
                    .top(px(place.y))
                    .w(px(place.w))
                    .h(px(place.h))
                    .bg(paper)
                    .children(tiles)
                    .children(marks)
                    .into_any_element()
            })
            .collect();
        let this = cx.entity();
        let (down, moved, up, wheeled) = (this.clone(), this.clone(), this.clone(), this.clone());
        let (right, up_out) = (this.clone(), this.clone());
        let pages = div()
            .id("pdf-pages")
            .size_full()
            // A wheel line, as ElyDoc; the pages hold no text.
            .line_height(px(crate::flip::LINE))
            .overflow_scroll()
            .track_scroll(&self.scroll)
            .bg(sunken)
            .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                down.update(cx, |view, cx| {
                    window.focus(&view.focus, cx);
                    match view.tool {
                        tool if tool.selects() => view.select_from(event.position, cx),
                        tool if tool.edits() => view.press(event.position, cx),
                        _ => view.sketch_from(event.position, cx),
                    }
                })
            })
            .on_mouse_move(move |event, _, cx| {
                if event.dragging() {
                    moved.update(cx, |view, cx| match view.tool {
                        tool if tool.selects() => view.select_to(event.position, cx),
                        tool if tool.edits() => view.drag_to(event.position, cx),
                        _ => view.sketch_to(event.position, cx),
                    })
                }
            })
            .on_mouse_down(
                MouseButton::Middle,
                cx.listener(|view, event: &MouseDownEvent, window, cx| {
                    view.start_autoscroll(event.position, window, cx)
                }),
            )
            .on_mouse_down(MouseButton::Right, move |event, _, cx| {
                right.update(cx, |view, cx| view.point_menu(event.position, cx))
            })
            .on_mouse_up(MouseButton::Left, move |event, _, cx| {
                up.update(cx, |view, cx| view.let_go(Some(event.position), cx))
            })
            // Off the pages, or under the autoscroll's layer.
            .on_mouse_up_out(MouseButton::Left, move |_, _, cx| {
                up_out.update(cx, |view, cx| view.let_go(None, cx))
            })
            .on_scroll(cx.listener(|view, _, _, cx| {
                view.forget_place();
                cx.notify();
            }))
            .child(
                div()
                    .relative()
                    .w(px(laid.size.0))
                    .h(px(laid.size.1))
                    .children(pages),
            );
        // Measures the view itself, which does not scroll.
        let measure = canvas(
            move |bounds, _, cx| {
                this.update(cx, |view, cx| {
                    if view.room != bounds {
                        view.resize_reading(bounds, cx);
                    }
                })
            },
            |_, _, _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full();
        let zoom = ely_ui::wheel::zoom_layer(move |event, _, cx| {
            wheeled.update(cx, |view, cx| view.wheel_zoom(event, cx))
        });
        let rem = window.rem_size();
        let bar = (
            cx.theme().scrollbar_track().to_pixels(rem),
            cx.theme().scrollbar_thickness().to_pixels(rem),
            cx.theme().scrollbar_min_thumb().to_pixels(rem),
        );
        let shown = Bounds::new(point(px(left), px(top)), size(px(room.0), px(room.1)));
        let frames: Vec<Bounds<Pixels>> = (showing.iter())
            .map(|s| {
                Bounds::new(
                    point(px(s.place.x), px(s.place.y)),
                    size(px(s.place.w), px(s.place.h)),
                )
            })
            .collect();
        let places =
            [Axis::Horizontal, Axis::Vertical].map(|axis| crate::bars::place(&self.scroll, axis));
        self.paged = crate::bars::paged(&frames, shown, bar, places);
        let bars = crate::bars::bars(&cx.entity(), paper, self.paged);
        let pinched = cx.entity();
        // Each pinch phase arrives, over the pages or not.
        let pinch = canvas(
            |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
            move |_, hitbox, window, _| {
                window.on_mouse_event(move |event: &PinchEvent, phase, window, cx| {
                    if phase == DispatchPhase::Bubble {
                        let over = hitbox.is_hovered(window);
                        pinched.update(cx, |view, cx| view.pinch_zoom(event, over, cx));
                    }
                })
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full();
        let view = div()
            .relative()
            .size_full()
            .child(pages)
            .child(measure)
            .child(zoom)
            .child(pinch)
            .child(crate::flip::edge_layer(cx.entity()))
            .children(bars)
            .children(self.annot_menu(cx))
            .children(self.autoscroll_layer(cx))
            .into_any_element();
        (view, pages_shown)
    }

    /// The left button came up, `at` if on the pages.
    fn let_go(&mut self, at: Option<Point<Pixels>>, cx: &mut Context<Self>) {
        match self.tool {
            tool if tool.selects() => self.finish_select(at, cx),
            tool if tool.edits() => self.release(cx),
            _ => self.sketch_end(cx),
        }
    }

    /// Asks for one batched region of missing tiles.
    fn paint(&mut self, wanted: Vec<(TileKey, [i32; 4])>, cx: &mut Context<Self>) {
        if self.painting {
            return;
        }
        let Some(Batch {
            first,
            region,
            items,
        }) = batch(&wanted, &self.solo)
        else {
            return;
        };
        self.painting = true;
        let (doc, scale, version) = (self.doc, first.scale as f32 / 1000.0, self.version);
        let keys: Vec<TileKey> = items.iter().map(|(key, _)| *key).collect();
        self.off_map(
            move |worker| worker.render(doc, first.page, (scale, first.rotate), region),
            move |tile| (tile.damaged, slice(region, tile.bgra, &items)),
            move |view, painted, cx| {
                view.painting = false;
                if view.version != version {
                    log::info!("pdf: a tile from before an edit is dropped");
                    return cx.notify();
                }
                match painted {
                    Ok((damaged, Some(tiles))) => {
                        if damaged {
                            view.found_damage(cx);
                        }
                        log::debug!("pdf: {} tiles of page {} came", tiles.len(), first.page);
                        for (key, image) in tiles {
                            view.solo.remove(&key);
                            if let Some(old) = view.tiles.insert(key, image) {
                                view.retired.push(old);
                            }
                        }
                    }
                    Ok((_, None)) => log::error!("pdf: a tile came back the wrong size"),
                    Err(error) if ely_pdf_engine::is_stale(&error) => {
                        log::info!("pdf: a tile from before an edit is dropped")
                    }
                    Err(error) => view.record_paint_error(&keys, &error, cx),
                }
                cx.notify();
            },
            cx,
        );
    }

    /// Splits a failed batch into solo tiles; marks solo failures.
    pub(crate) fn record_paint_error(
        &mut self,
        keys: &[TileKey],
        error: &std::io::Error,
        cx: &mut Context<Self>,
    ) {
        if keys.len() > 1 {
            self.solo.extend(keys.iter().copied());
        } else if let Some(&key) = keys.first() {
            self.solo.remove(&key);
            let first_err = self.failed.is_empty();
            self.failed.insert(key);
            if first_err {
                self.fail("pdf.doing.page", error, cx);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turning_and_back_lands_on_the_same_point() {
        let size = (612.0, 792.0);
        for rotate in [0, 90, 180, 270, -90] {
            let point = (100.0, 50.0);
            let there = to_view(point, size, rotate);
            assert_eq!(from_view(there, size, rotate), point, "{rotate}");
        }
        assert_eq!(
            to_view((0.0, 0.0), size, 90),
            (792.0, 0.0),
            "the top left goes to the right"
        );
        assert_eq!(
            rect_on([0.0, 0.0, 10.0, 20.0], size, 90, 2.0),
            (1544.0, 0.0, 40.0, 20.0)
        );
    }

    #[test]
    fn a_view_edge_on_a_tile_edge_takes_no_tile_beyond() {
        assert_eq!(span(0.0, 512.0, 1.0, 2000), 0..=0);
        assert_eq!(span(256.0, 1024.0, 2.0, 4000), 1..=3);
        assert_eq!(span(0.0, 9000.0, 1.0, 2000), 0..=3, "the page ends first");
    }

    fn key(page: usize, tx: i32, ty: i32) -> (TileKey, [i32; 4]) {
        let tile = TileKey {
            page,
            scale: 2000,
            rotate: 0,
            tx,
            ty,
        };
        (tile, [tx * TILE, ty * TILE, TILE, TILE])
    }

    #[test]
    fn batch_packs_one_page_and_respects_bounds() {
        let none = std::collections::HashSet::new();
        let grid = vec![
            key(0, 0, 0),
            key(0, 1, 0),
            key(0, 0, 1),
            key(0, 1, 1),
            key(0, 0, 0),
            key(1, 0, 0),
        ];
        let got = batch(&grid, &none).expect("a batch");
        assert_eq!(got.first, grid[0].0);
        assert_eq!(got.region, [0, 0, TILE * 2, TILE * 2]);
        assert_eq!(
            got.items.len(),
            4,
            "stops at page boundary and deduplicates"
        );

        let solo = std::collections::HashSet::from([grid[0].0]);
        let got = batch(&grid, &solo).expect("solo batch");
        assert_eq!(got.items.len(), 1, "solo tile renders alone");
        assert_eq!(got.region, grid[0].1);

        let huge: Vec<_> = (0..5)
            .flat_map(|ty| (0..5).map(move |tx| key(0, tx, ty)))
            .collect();
        let got = batch(&huge, &none).expect("capped batch");
        assert!((got.region[2] as u64) * (got.region[3] as u64) <= BATCH_PIXELS);
        assert!(
            got.items.len() >= 12 && got.items.len() <= 16,
            "packs up to cap: {}",
            got.items.len()
        );

        let sparse = vec![key(0, 0, 0), key(0, 4, 4)];
        let got = batch(&sparse, &none).expect("sparse batch");
        assert_eq!(got.region, [0, 0, TILE, TILE]);
        assert_eq!(got.items.len(), 1, "does not bridge empty space");
    }

    #[test]
    fn slice_extracts_exact_tile_pixels_from_a_batch() {
        let region = [0, 0, 4, 3];
        let mut bgra = Vec::with_capacity(4 * 3 * 4);
        for y in 0..3u8 {
            for x in 0..4u8 {
                bgra.extend_from_slice(&[x, y, x + y, 0xff]);
            }
        }
        let a = (
            TileKey {
                page: 0,
                scale: 1000,
                rotate: 0,
                tx: 0,
                ty: 0,
            },
            [0, 0, 2, 2],
        );
        let b = (
            TileKey {
                page: 0,
                scale: 1000,
                rotate: 0,
                tx: 1,
                ty: 0,
            },
            [2, 0, 2, 2],
        );
        let c = (
            TileKey {
                page: 0,
                scale: 1000,
                rotate: 0,
                tx: 0,
                ty: 1,
            },
            [0, 2, 4, 1],
        );
        let parts = slice(region, bgra, &[a, b, c]).expect("sliced");
        assert_eq!(parts.len(), 3);
        assert_eq!(
            parts[0].1.as_bytes(0).expect("a"),
            &[0, 0, 0, 255, 1, 0, 1, 255, 0, 1, 1, 255, 1, 1, 2, 255]
        );
        assert_eq!(
            parts[1].1.as_bytes(0).expect("b"),
            &[2, 0, 2, 255, 3, 0, 3, 255, 2, 1, 3, 255, 3, 1, 4, 255]
        );
        assert_eq!(
            parts[2].1.as_bytes(0).expect("c"),
            &[0, 2, 2, 255, 1, 2, 3, 255, 2, 2, 4, 255, 3, 2, 5, 255]
        );
        assert!(
            slice(region, vec![0; 8], &[a, b]).is_none(),
            "short buffer rejected"
        );
    }
}
