//! LokView's element tree and paint (LOK-03, §7 tail).

use ely_gpui_component::theme::ActiveTheme;
use gpui::{
    Axis, BorderStyle, Bounds, ContentMask, Context, Corners, CursorStyle, DispatchPhase, Edges,
    ElementInputHandler, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    MouseMoveEvent, ParentElement, Render, Role, StatefulInteractiveElement, Styled, Window,
    canvas, div, fill, outline, px, quad, size, transparent_black,
};

use std::sync::Arc;

mod a11y;

use gpui::{Pixels, RenderImage, point, prelude::FluentBuilder as _};

use super::{CONTEXT, LokView, TILE_TWIPS, ants, handles, input};
use crate::Rect;

/// Calc widens its range this early: ten columns, 25 rows.
const EXTRA_COLS: i32 = 10 * 1280;
const EXTRA_ROWS: i32 = 25 * 256;

/// The document's first tile is on screen.
pub struct Drawn;

impl gpui::EventEmitter<Drawn> for LokView {}

/// Ely's kernel color scheme, from `ely.xcd`.
pub const SCHEME: &str = "COLOR_SCHEME_ELY_LIGHT";
/// The scheme whose page colour a reading tint sets.
pub const READING: &str = "COLOR_SCHEME_ELY_READING";

/// A page's colour, the scheme's `DocColor`.
pub fn paper() -> gpui::Hsla {
    gpui::white()
}

impl LokView {
    /// Content keeps the file's colours in any app theme.
    pub(super) fn paint_light(&mut self) {
        if !self.lit {
            self.lit = true;
            log::info!(
                "lok: paints with {}",
                self.tint.as_deref().unwrap_or(SCHEME)
            );
            self.send(input::Input::Theme(self.tint.clone()));
        }
    }

    /// Pages show `tint` on screen; none keeps the file's.
    pub fn set_tint(&mut self, tint: Option<String>, cx: &mut Context<Self>) {
        if self.tint != tint {
            self.tint = tint;
            self.lit = false;
            cx.notify();
        }
    }

    /// The page colour drawn under the tiles.
    fn page_color(&self) -> gpui::Hsla {
        self.tint
            .as_deref()
            .and_then(|tint| gpui::Rgba::try_from(tint).ok())
            .map_or_else(paper, gpui::Hsla::from)
    }
}

impl Render for LokView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dpi = window.scale_factor();
        if dpi != self.geom.dpi {
            self.keep_scroll(|view| view.geom.dpi = dpi);
            self.retire_tiles();
        }
        if self.glide_on() | self.autoscroll_on() {
            window.request_animation_frame();
        }
        self.paint_light();
        self.hear(window, cx);
        let this = cx.entity().clone();
        let shade = self.shade_layer(this.clone());
        let paper = self.page_color();
        let room = Bounds::new(self.origin, size(px(self.viewport.0), px(self.viewport.1)));
        let rem = window.rem_size();
        let bar = (
            cx.theme().scrollbar_track().to_pixels(rem),
            cx.theme().scrollbar_thickness().to_pixels(rem),
            cx.theme().scrollbar_min_thumb().to_pixels(rem),
        );
        let places = [Axis::Horizontal, Axis::Vertical].map(|axis| self.bar_place(axis));
        let paged = super::scroll::paged(&self.page_frames(), room, bar, places);
        let bars = Self::bars(&this, paper, paged);
        let focus = self.focus.clone();
        let colors = &cx.theme().colors;
        // Opaque overlays hide glyphs already painted in the tiles.
        let selection_color = colors.selection.alpha(colors.selection.a.min(0.3));
        let found_color = colors.focus.alpha(0.35);
        let caret_color = colors.focus;
        let canvas_color = colors.sunken;
        let caret_width = cx.theme().caret_width().to_pixels(window.rem_size());
        self.handle_size = cx.theme().handle_hit().to_pixels(window.rem_size());
        let (frame_color, handle_fill) = (colors.focus, colors.bg);
        div()
            .id("lok-view")
            .role(Role::MultilineTextInput)
            .aria_label(self.name.clone())
            .aria_value(self.a11y.text.clone())
            .when(window.is_a11y_active(), |view| {
                view.a11y_synthetic_children(a11y::paragraphs(&self.a11y, self.body()))
            })
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .cursor(self.border_pointer().unwrap_or(self.pointer))
            .size_full()
            .relative()
            .overflow_hidden()
            .bg(canvas_color)
            .on_action(cx.listener(Self::on_copy))
            .on_action(cx.listener(Self::on_cut))
            .on_action(cx.listener(Self::on_next_field))
            .on_action(cx.listener(Self::on_previous_field))
            .on_action(cx.listener(Self::on_paste))
            .on_action(cx.listener(Self::on_paste_text))
            .on_key_down(cx.listener(Self::on_key_down))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
            .on_mouse_down(MouseButton::Right, cx.listener(Self::on_mouse_down))
            .on_mouse_down(MouseButton::Middle, cx.listener(Self::on_mouse_down))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_up(MouseButton::Right, cx.listener(Self::on_mouse_up))
            .on_mouse_up(MouseButton::Middle, cx.listener(Self::on_mouse_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_mouse_up_out))
            .on_mouse_move(cx.listener(Self::on_mouse_move))
            .on_scroll(cx.listener(Self::on_wheel))
            .on_drop(cx.listener(Self::on_drop))
            .on_pinch(cx.listener(Self::on_pinch))
            .child(
                canvas(
                    {
                        let this = this.clone();
                        move |bounds, window, app| {
                            this.update(app, |view, _| {
                                view.retired.release(window);
                                view.prepare(bounds)
                            })
                        }
                    },
                    move |bounds, painted, window, app| {
                        let (mut drawn, mut failed) = (false, false);
                        for (page, dx) in &painted.pages {
                            window.paint_quad(fill(*page, paper));
                            window.with_content_mask(
                                Some(ContentMask { bounds: *page }),
                                |window| {
                                    for (rect, image, clip) in &painted.tiles {
                                        // A tile can straddle pages of different widths.
                                        let (mut rect, mut clip) = (*rect, *clip);
                                        rect.origin.x += *dx;
                                        clip.origin.x += *dx;
                                        let mask = Some(ContentMask { bounds: clip });
                                        let painted = window.with_content_mask(mask, |window| {
                                            window.paint_image(
                                                rect,
                                                rect,
                                                Corners::default(),
                                                image.clone(),
                                                0,
                                                false,
                                            )
                                        });
                                        match painted {
                                            Ok(()) => drawn = true,
                                            Err(error) => {
                                                failed = true;
                                                log::error!("lok: tile paint failed: {error}")
                                            }
                                        }
                                    }
                                },
                            );
                        }
                        let shade = painted.shade.map(|(from, to)| {
                            let page = painted
                                .pages
                                .iter()
                                .find(|(page, _)| page.intersects(&from));
                            let dx = page.map_or(px(0.0), |(_, dx)| *dx);
                            super::shade::Shade::cut(&painted.tiles, dx, (from, to))
                        });
                        this.update(app, |view, _| view.shade = shade);
                        if this.read(app).clock.waiting() {
                            this.update(app, |view, _| view.clock.painted(painted.shows, failed));
                        }
                        if drawn && !this.read(app).clock.drew() {
                            this.update(app, |view, cx| {
                                view.clock.first_drawn();
                                cx.emit(Drawn);
                            });
                            log::info!("lok: first tile drawn");
                            ely_platform::startup::document_shown("the first tile drew");
                            window.refresh();
                        }
                        window.with_content_mask(Some(ContentMask { bounds }), |window| {
                            for (rect, wash) in painted.notes {
                                window.paint_quad(fill(rect, wash));
                            }
                            let wash = if painted.found {
                                found_color
                            } else {
                                selection_color
                            };
                            for rect in painted.selection {
                                window.paint_quad(fill(rect, wash));
                            }
                            for (mark, color) in painted.marks {
                                window.paint_quad(quad(
                                    mark,
                                    Corners::default(),
                                    transparent_black(),
                                    Edges::all(px(2.0)),
                                    color,
                                    BorderStyle::Solid,
                                ));
                            }
                            if let Some(range) = painted.ants {
                                ants::paint(window, range, frame_color, paper);
                            }
                            if let Some(cell) = painted.cell {
                                window.paint_quad(quad(
                                    cell,
                                    Corners::default(),
                                    transparent_black(),
                                    Edges::all(px(2.0)),
                                    frame_color,
                                    BorderStyle::Solid,
                                ));
                            }
                            if let Some((frame, handles, cropping)) = painted.frame {
                                // Crop mode: dashed frame, solid handles.
                                let style = if cropping {
                                    BorderStyle::Dashed
                                } else {
                                    BorderStyle::Solid
                                };
                                window.paint_quad(outline(frame, frame_color, style));
                                for handle in handles {
                                    window.paint_quad(quad(
                                        handle,
                                        Corners::default(),
                                        if cropping { frame_color } else { handle_fill },
                                        Edges::all(px(1.0)),
                                        frame_color,
                                        BorderStyle::Solid,
                                    ));
                                }
                            }
                            for line in painted.lines {
                                let upright = line.size.width < line.size.height;
                                let edges = match upright {
                                    true => Edges {
                                        left: px(1.0),
                                        ..Edges::default()
                                    },
                                    false => Edges {
                                        top: px(1.0),
                                        ..Edges::default()
                                    },
                                };
                                let line = Bounds {
                                    size: size(
                                        line.size.width.max(px(1.0)),
                                        line.size.height.max(px(1.0)),
                                    ),
                                    ..line
                                };
                                window.paint_quad(quad(
                                    line,
                                    Corners::default(),
                                    transparent_black(),
                                    edges,
                                    frame_color,
                                    BorderStyle::Dashed,
                                ));
                            }
                            if let Some(guide) = painted.guide {
                                window.paint_quad(fill(guide, frame_color));
                            }
                            if let Some(caret) = painted.caret.filter(|_| focus.is_focused(window))
                            {
                                let caret = Bounds {
                                    size: size(caret_width, caret.size.height),
                                    ..caret
                                };
                                window.paint_quad(fill(caret, caret_color));
                            }
                        });
                        {
                            // Always on: press and moves may share one frame.
                            let this = this.clone();
                            window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, app| {
                                let button = event.pressed_button;
                                // No button, or a dragged file: the release was lost.
                                if phase == DispatchPhase::Capture
                                    && (button.is_none() || app.has_active_drag())
                                    && this.read(app).holds()
                                {
                                    this.update(app, |view, cx| view.forget_press(cx));
                                }
                                let left = button == Some(MouseButton::Left);
                                if phase == DispatchPhase::Bubble && left && this.read(app).dragging
                                {
                                    this.update(app, |view, cx| {
                                        view.drag_to(event.position, event.modifiers, cx)
                                    });
                                }
                            });
                        }
                        {
                            // Beside the view too: a release may be lost.
                            let this = this.clone();
                            window.on_mouse_event(move |event: &MouseDownEvent, phase, _, app| {
                                if phase == DispatchPhase::Capture
                                    && event.button == MouseButton::Left
                                {
                                    this.update(app, |view, cx| view.forget_press(cx));
                                }
                            });
                        }
                        if painted.guide.is_some() {
                            // A held border follows the pointer out of the view.
                            let this = this.clone();
                            window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, app| {
                                if phase == DispatchPhase::Bubble {
                                    this.update(app, |view, cx| {
                                        if view.move_border(event.position) {
                                            cx.notify();
                                        }
                                    });
                                }
                            });
                        }
                        window.handle_input(&focus, ElementInputHandler::new(bounds, this), app);
                    },
                )
                .size_full(),
            )
            .children(shade)
            .children(self.tip_areas())
            .children(self.hints(cx))
            .children(bars)
            .children(self.autoscroll_layer(cx))
    }
}

/// The page mask, tiles, selection and caret to paint.
pub(super) struct Painted {
    /// Page frames on screen; tiles show only inside them.
    pub(super) pages: Vec<super::reveal::Paper>,
    /// Each tile, its place and the pane that clips it.
    pub(super) tiles: Vec<(Bounds<Pixels>, Arc<RenderImage>, Bounds<Pixels>)>,
    pub(super) selection: Vec<Bounds<Pixels>>,
    /// The selection is a find step's match.
    pub(super) found: bool,
    /// Commented words, washed.
    pub(super) notes: Vec<(Bounds<Pixels>, gpui::Hsla)>,
    pub(super) caret: Option<Bounds<Pixels>>,
    /// A spreadsheet's cell cursor.
    pub(super) cell: Option<Bounds<Pixels>>,
    /// The selected object's frame and handle squares.
    pub(super) frame: Option<(Bounds<Pixels>, Vec<Bounds<Pixels>>, bool)>,
    /// A carried object's pressed and carried frames.
    pub(super) shade: Option<(Bounds<Pixels>, Bounds<Pixels>)>,
    /// The references of a formula being typed.
    pub(super) marks: Vec<(Bounds<Pixels>, gpui::Hsla)>,
    /// A held table border's guide line.
    pub(super) guide: Option<Bounds<Pixels>>,
    /// A carried object's alignment lines.
    pub(super) lines: Vec<Bounds<Pixels>>,
    /// The generation a whole screen shows; None while waiting.
    pub(super) shows: Option<u64>,
    /// The copied cells' outline.
    pub(super) ants: Option<Bounds<Pixels>>,
}

impl LokView {
    /// The zoom that fits the page, with a margin.
    fn fit_zoom(&mut self) {
        let Some(zoom) = super::zoom::fit_page_zoom(self.viewport, self.doc_size) else {
            return;
        };
        if (zoom - self.geom.zoom).abs() > 0.001 {
            self.keep_scroll(|view| view.geom.zoom = zoom);
            self.retire_tiles();
            self.failed.clear();
        }
    }

    /// All its images, for a closing tab to free.
    pub fn retire_all(&mut self) -> ely_gpui_component::primitives::Retired {
        self.retire_tiles();
        std::mem::take(&mut self.retired)
    }

    /// Every tile goes; their images are freed next paint.
    pub(super) fn retire_tiles(&mut self) {
        for (_, tile) in self.tiles.drain() {
            self.retired.push(tile.image);
        }
    }

    /// Drops tiles over a screen away from any shown one.
    fn keep_near(&mut self, (vw, vh): (i32, i32)) {
        let reach = (vw / TILE_TWIPS + 1, vh / TILE_TWIPS + 1);
        let shown = &self.on_screen;
        let before = self.tiles.len();
        let retired = &mut self.retired;
        self.tiles.retain(|key, tile| {
            let near = shown
                .iter()
                .any(|at| (key.0 - at.0).abs() <= reach.0 && (key.1 - at.1).abs() <= reach.1);
            if !near {
                retired.push(tile.image.clone());
            }
            near
        });
        if self.tiles.len() < before {
            log::debug!("lok: dropped {} far tiles", before - self.tiles.len());
        }
    }

    /// Room beside a narrow document, which sits centred.
    pub(super) fn slack(&self) -> (f32, f32) {
        // A sheet's grid grows with the view; it starts left.
        if self.doc.is_sheet() {
            return (0.0, 0.0);
        }
        let extent = self.extent();
        let slack = |view: f32, doc: i32| (view - self.geom.px_of(doc)).max(0.0) / 2.0;
        // A fitted page sits centred both ways.
        let down = if self.fit {
            slack(self.viewport.1, extent.1)
        } else {
            0.0
        };
        (slack(self.viewport.0, extent.0), down)
    }

    /// The page mask and visible tiles; requests the missing ones.
    pub(super) fn prepare(&mut self, bounds: Bounds<Pixels>) -> Painted {
        self.viewport = (bounds.size.width.into(), bounds.size.height.into());
        self.origin = bounds.origin;
        if self.fit {
            self.fit_zoom();
        }
        self.clamp_scroll();
        let geom = self.geom;
        let extent = self.extent();
        self.spare = self.slack();
        let pages = self.papers(self.target()).collect();
        let (visible, scale) = self.asked();
        let (_, sy, vw, vh) = visible;
        let mut scroll = None;
        if self.moved() {
            // Only up and down moves set the heading.
            if let Some(((_, before, _, _), _)) = self
                .shown
                .filter(|&((_, y, _, _), was)| was == scale && sy != y)
            {
                self.heading = (sy - before).signum();
            }
            // Near the kernel's extent, it widens what tiles show.
            let grew = self.doc.is_sheet()
                && self.shown.is_some_and(|((x, y, w, h), _)| {
                    let (right, bottom) = (visible.0.saturating_add(vw), sy.saturating_add(vh));
                    let near = |end: i32, span: i32, least: i32, edge: i32| {
                        end.saturating_add(span.max(least)) > edge
                    };
                    (near(right, vw, EXTRA_COLS, self.doc_size.0) && right > x.saturating_add(w))
                        || (near(bottom, vh, EXTRA_ROWS, self.doc_size.1)
                            && bottom > y.saturating_add(h))
                });
            let scrolled = !grew
                && self
                    .shown
                    .is_some_and(|((_, _, w, h), was)| was == scale && (w, h) == (vw, vh));
            self.shown = Some((visible, scale));
            self.filling.get_or_insert_with(std::time::Instant::now);
            self.landed = false;
            self.failed.clear();
            match scrolled {
                true => scroll = Some(input::Input::Scrolled(visible, scale)),
                false => self.send(input::Input::Visible(visible, scale)),
            }
        }
        let side = px(geom.px_of(TILE_TWIPS));
        let at = |vx: i32, vy: i32| {
            bounds.origin
                + point(
                    px(self.spare.0 + geom.px_of(vx)),
                    px(self.spare.1 + geom.px_of(vy)),
                )
        };
        let mut slots = Vec::new();
        self.on_screen.clear();
        for (((dx0, dx1, vx), (dy0, dy1, vy)), keys) in self.tiling((vw, vh), extent) {
            let clip = Bounds::from_corners(at(vx, vy), at(vx + dx1 - dx0, vy + dy1 - dy0));
            let clip = self.flip_bounds(clip);
            for key in keys {
                self.on_screen.push(key);
                let origin = at(vx + key.0 * TILE_TWIPS - dx0, vy + key.1 * TILE_TWIPS - dy0);
                let place = Bounds {
                    origin,
                    size: size(side, side),
                };
                slots.push((key, self.flip_bounds(place), clip));
            }
        }
        self.keep_near((vw, vh));
        self.reveal_if_whole();
        self.clock.showing();
        self.want(vh / TILE_TWIPS + 1, extent);
        // After this frame's tiles, which do not need it.
        if let Some(scroll) = scroll {
            self.send(scroll);
        }
        self.note_hold();
        // Passing screens show only current tiles.
        let passing = self.passing();
        let ready = slots
            .into_iter()
            .filter_map(|(key, place, clip)| {
                self.tiles
                    .get(&key)
                    .filter(|tile| !(passing && tile.stale))
                    .map(|tile| (place, Arc::clone(&tile.image), clip))
            })
            .collect();
        // A failed tile leaves the screen short.
        let fresh = self
            .on_screen
            .iter()
            .all(|key| self.tiles.get(key).is_some_and(|tile| !tile.stale));
        let shows = fresh.then_some(self.generation);
        let (pages, tiles) = self.screen(bounds.origin, pages, ready);
        let rect = |rect: Rect| self.screen_rect(rect);
        let caret = self.text_caret(self.seen()).filter(|_| self.cursor_visible);
        let half = self.handle_size / 2.0;
        // Sheets and decks keep their pane clipping.
        let place = |frame: Rect, page: i32| {
            let (x, y, w, h) = frame;
            match self.seen().4 {
                0 => rect(frame),
                _ => Bounds::from_corners(
                    self.window_point_on((x, y), page),
                    self.window_point_on((x + w, y + h), page),
                ),
            }
        };
        let frame = self.frame().map(|frame| {
            // A dragged frame keeps the page it was pressed on.
            let page = self.grip.map_or(frame.1, |grip| grip.from.1);
            let squares = handles::points(frame)
                .iter()
                .map(|&(x, y)| Bounds {
                    origin: self.window_point_on((x, y), page) - point(half, half),
                    size: size(self.handle_size, self.handle_size),
                })
                .collect();
            (place(frame, page), squares, self.cropping)
        });
        let shade = self
            .shadow()
            .map(|(from, to)| (place(from, from.1), place(to, from.1)));
        Painted {
            pages,
            tiles,
            selection: self.text_selection(),
            found: self.selects_found(),
            notes: self.note_washes(),
            caret,
            cell: self.cell.cursor.map(rect),
            frame,
            shade,
            marks: self.marks(),
            guide: self.guide(),
            lines: self
                .carried()
                .map(|(_, lines)| lines.iter().map(|&line| rect(line)).collect())
                .unwrap_or_default(),
            shows,
            ants: self.ants(),
        }
    }
}

/// The cursor for a kernel CSS pointer name.
pub(super) fn pointer(css: &str) -> CursorStyle {
    match css {
        "default" | "wait" | "help" => CursorStyle::Arrow,
        "text" => CursorStyle::IBeam,
        "vertical-text" => CursorStyle::IBeamCursorForVerticalLayout,
        "crosshair" | "fill" => CursorStyle::Crosshair,
        "move" => CursorStyle::ClosedHand,
        "grab" => CursorStyle::OpenHand,
        "pointer" => CursorStyle::PointingHand,
        "n-resize" | "s-resize" => CursorStyle::ResizeUpDown,
        "e-resize" | "w-resize" => CursorStyle::ResizeLeftRight,
        "ne-resize" | "sw-resize" => CursorStyle::ResizeUpRightDownLeft,
        "nw-resize" | "se-resize" => CursorStyle::ResizeUpLeftDownRight,
        "col-resize" => CursorStyle::ResizeColumn,
        "row-resize" => CursorStyle::ResizeRow,
        "copy" => CursorStyle::DragCopy,
        "alias" => CursorStyle::DragLink,
        "not-allowed" => CursorStyle::OperationNotAllowed,
        _ => {
            log::warn!("lok: unknown pointer {css}");
            CursorStyle::Arrow
        }
    }
}
