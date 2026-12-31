//! The GPUI tile canvas for one document (LOK-03, LOK-04, LOK-06).

use std::{
    collections::{HashMap, HashSet},
    io,
    sync::{Arc, Mutex},
};

use gpui::{
    App, AppContext as _, Context, Entity, EventEmitter, FocusHandle, Pixels, Point, Task, px,
};

use crate::{Doc, Events, Rect, Worker};

mod ants;
mod borders;
mod carry;
pub use carry::Slide;
mod autoscroll;
mod clip;
mod clock;
mod edge;
mod formula;
mod geom;
mod glide;
pub use geom::Geom;
mod handles;
mod held;
pub use held::bound_keys;
mod ime;
mod input;
mod lane;
mod math;
pub use math::{ChartOpened, FormulaOpened};
mod mirror;
mod notes;
mod off;
mod panes;
mod reading;
mod reads;
mod relay;
pub use relay::{Closed, Dropped, Linked};
mod render;
mod reveal;
mod zoom;
pub use zoom::{ViewPlace, ZOOM_STEPS, Zoomed};
mod scroll;
mod shade;
mod sheet;
mod snap;
mod states;
mod text;
mod tips;
pub use input::{CONTEXT, Copy, Cut, Paste, PasteText, init, types};
pub use off::{behind, read_off};
pub use render::{Drawn, READING, SCHEME, paper};
mod turn;
pub use turn::notch;

pub(crate) use crate::TILE_TWIPS;
/// An input request the engine refused; apps show it.
#[derive(Clone, Debug)]
pub struct LokError(pub String);

/// The kernel reported, or queued input landed.
#[derive(Clone, Debug)]
pub struct Reported;

/// Paints one LOK document as a cached tile grid (LOK-03).
pub struct LokView {
    worker: Arc<Mutex<Worker>>,
    doc: Doc,
    geom: Geom,
    scroll: (i32, i32),
    /// A wheel notch still gliding to its place.
    glide: Option<glide::Glide>,
    /// A middle click's scroll, while it lasts.
    autoscroll: Option<ely_ui::autoscroll::Autoscroll>,
    doc_size: (i32, i32),
    generation: u64,
    tiles: HashMap<(i32, i32), TileEntry>,
    /// Tiles no longer drawn, freed at the next paint.
    retired: ely_gpui_component::primitives::Retired,
    fetching: HashSet<(i32, i32)>,
    opening: reveal::Opening,
    /// A report held until shown tiles land.
    unreported: bool,
    /// The generation a landed input reached; frames wait for it.
    awaited: u64,
    /// Events the last batch carried; inputs still awaiting more.
    heard: (u64, Vec<(u64, u64)>),
    /// Parts edits landed on, until the app takes them.
    edited_parts: HashSet<usize>,
    /// The last Replace All sent; landing, it edits any part.
    replacing_all: u64,
    edited_all: bool,
    failed: HashSet<((i32, i32), u64)>,
    /// The area last told to the kernel.
    shown: Option<(Rect, (u32, i32))>,
    viewport: (f32, f32),
    origin: Point<Pixels>,
    /// Pixels a small document sits in: left, top.
    spare: (f32, f32),
    /// A right-to-left sheet: x flips at the screen.
    mirrored: bool,
    /// Frozen columns and rows in twips, or a plain split.
    frozen: (i32, i32),
    split: Option<panes::Split>,
    /// A spreadsheet's rows and columns, in print twips.
    sheet: Option<crate::sheet::Geometry>,
    /// The farthest point a jump needed; Calc grows to it.
    reach: (i32, i32),
    pages: Vec<Rect>,
    focus: FocusHandle,
    lane: lane::Lane,
    sent: u64,
    applied: u64,
    edited: u64,
    moves: u64,
    /// Back holds the view until the user acts.
    holding: bool,
    last_edit: u64,
    clock: clock::EditClock,
    /// Since when the screen has lacked tiles.
    filling: Option<std::time::Instant>,
    /// A tile landed since the last move.
    landed: bool,
    /// The last part switch's input and ask time, until taken.
    switching: Option<(u64, std::time::Instant)>,
    /// An earlier switch's time while a later ask is out.
    passed: Option<std::time::Instant>,
    /// The way the view last moved: 1 down, -1 up.
    heading: i32,
    wanted: reveal::Wanted,
    /// Tiles the last frame showed.
    on_screen: Vec<(i32, i32)>,
    whole: Option<reveal::Whole>,
    /// A wait for a whole screen the scroll keeps passing.
    hold: Option<reveal::Hold>,
    /// The copied cells, dashed until an edit or Escape.
    ants: Option<ants::Ants>,
    /// The last copy sent was a cut.
    cutting: bool,
    /// The event watch; it ends with the view.
    watching: Option<Task<()>>,
    cursor: Option<Rect>,
    text: text::TextGeometry,
    cursor_visible: bool,
    pointer: gpui::CursorStyle,
    selection: Vec<Rect>,
    /// The step's match, and whether it was selected.
    found: (Vec<Rect>, bool),
    cell: crate::Cell,
    completion: formula::Completion,
    /// The bar's draft owns the hints; its last input.
    drafting: (bool, u64),
    /// Whether the kernel was told Ely's scheme.
    lit: bool,
    /// The reading colour, `#rrggbb`; none keeps the file's (#189).
    tint: Option<String>,
    /// The zoom follows the viewport so a page fits.
    fit: bool,
    /// A page Go to Page or a fit picked.
    chosen: Option<zoom::Chosen>,
    /// Set when the wheel and Up, Down turn parts.
    turning: Option<turn::Turning>,
    /// The sheet shown, and the offered function chosen.
    part: usize,
    picked: usize,
    marked: Option<ime::Marked>,
    dragging: bool,
    edge: edge::Edge,
    grip: Option<handles::Grip>,
    slide: Option<carry::Slide>,
    carry: Option<carry::Carry>,
    /// The carried copy this frame paints.
    shade: Option<shade::Shade>,
    borders: borders::Borders,
    handle_size: Pixels,
    states: states::States,
    object: bool,
    graphic: Option<Rect>,
    cropping: bool,
    math: math::Math,
    review: u64,
    /// Commented words and the wash over each.
    notes: Vec<(Rect, gpui::Hsla)>,
    /// Rects whose hover tells who changed them.
    tips: Vec<(Rect, gpui::SharedString)>,
    /// The last search outcome: its count and matches.
    search: (u64, Vec<crate::Found>),
    /// Replace All's last report: its bump and count.
    replaced: (u64, u64),
    menu: Option<String>,
    right_at: Option<Point<Pixels>>,
    fonts: Vec<(String, Vec<String>)>,
    a11y: crate::A11y,
    reading: reading::Reading,
    /// What readers call the view.
    name: gpui::SharedString,
    /// The paragraph's tab stops and the revision that read them.
    tabs: (Vec<crate::TabStop>, u64),
    /// Something read-only covers it: no edit is sent.
    covered: bool,
}

/// A document's size and page frames, in twips.
pub type Layout = ((i64, i64), Vec<Rect>);

use reveal::TileEntry;
use sheet::{Measured, measure};

/// Reads `doc`'s size and page frames.
pub fn layout(worker: &mut Worker, doc: &Doc) -> io::Result<Layout> {
    Ok((doc.size(worker)?, doc.pages(worker)?))
}

impl EventEmitter<LokError> for LokView {}

impl EventEmitter<Reported> for LokView {}

impl LokView {
    /// A view of `doc` at `layout`; starts the event watch.
    pub fn open(
        worker: Arc<Mutex<Worker>>,
        doc: Doc,
        (size, pages): Layout,
        (feed, waiter): (crate::Feed, crate::Waiter),
        cx: &mut App,
    ) -> Entity<Self> {
        cx.new(|cx| Self::sized(worker, doc, size, pages, (feed, waiter), cx))
    }

    fn sized(
        worker: Arc<Mutex<Worker>>,
        doc: Doc,
        (width, height): (i64, i64),
        pages: Vec<Rect>,
        (feed, waiter): (crate::Feed, crate::Waiter),
        cx: &mut Context<Self>,
    ) -> Self {
        log::info!("lok: {} pages", pages.len());
        let wanted: reveal::Wanted = Arc::new(Mutex::new((
            Geom {
                zoom: 1.0,
                dpi: 1.0,
            },
            HashSet::new(),
        )));
        let lane = Self::lane(
            (Arc::clone(&worker), waiter),
            doc.clone(),
            Arc::clone(&wanted),
            cx,
        );
        let clock = clock::EditClock::ahead_of(off::Ahead::of(&worker));
        let mut view = Self {
            worker,
            doc,
            geom: Geom {
                zoom: 1.0,
                dpi: 1.0,
            },
            scroll: (0, 0),
            glide: None,
            autoscroll: None,
            doc_size: (width as i32, height as i32),
            generation: 0,
            tiles: HashMap::new(),
            retired: Default::default(),
            fetching: HashSet::new(),
            opening: Default::default(),
            unreported: false,
            awaited: 0,
            heard: (0, Vec::new()),
            edited_parts: HashSet::new(),
            replacing_all: 0,
            edited_all: false,
            failed: HashSet::new(),
            shown: None,
            viewport: (0.0, 0.0),
            origin: Point::default(),
            spare: (0.0, 0.0),
            mirrored: false,
            frozen: (0, 0),
            split: None,
            sheet: None,
            reach: (0, 0),
            pages,
            focus: cx.focus_handle().tab_stop(true),
            lane,
            sent: 0,
            applied: 0,
            edited: 0,
            moves: 0,
            holding: false,
            last_edit: 0,
            clock,
            filling: None,
            landed: false,
            switching: None,
            passed: None,
            heading: 1,
            wanted,
            on_screen: Vec::new(),
            whole: None,
            hold: None,
            ants: None,
            cutting: false,
            cursor: None,
            text: text::TextGeometry::default(),
            cursor_visible: true,
            pointer: gpui::CursorStyle::Arrow,
            selection: Vec::new(),
            found: (Vec::new(), false),
            cell: crate::Cell::default(),
            completion: formula::Completion::default(),
            drafting: (false, 0),
            lit: false,
            tint: None,
            fit: false,
            chosen: None,
            turning: None,
            part: 0,
            picked: 0,
            marked: None,
            dragging: false,
            edge: Default::default(),
            grip: None,
            slide: None,
            carry: None,
            shade: None,
            borders: Default::default(),
            handle_size: px(6.0),
            states: Default::default(),
            object: false,
            graphic: None,
            cropping: false,
            math: Default::default(),
            review: 0,
            notes: Vec::new(),
            tips: Vec::new(),
            search: (0, Vec::new()),
            replaced: (0, 0),
            menu: None,
            right_at: None,
            fonts: Vec::new(),
            a11y: crate::A11y::default(),
            reading: reading::Reading::default(),
            name: gpui::SharedString::default(),
            tabs: (Vec::new(), 0),
            covered: false,
            watching: None,
        };
        view.watching = Some(view.watch(feed, cx));
        view
    }

    /// Repaints every tile; the kernel sent no notice.
    pub fn invalidate(&mut self, cx: &mut Context<Self>) {
        for tile in self.tiles.values_mut() {
            tile.stale = true;
        }
        self.failed.clear();
        cx.notify();
    }

    /// Zooms so one page fits the viewport, from now on.
    pub fn fit_page(&mut self, cx: &mut Context<Self>) {
        if !self.fit {
            self.stop_glide();
            self.fit = true;
            cx.emit(Zoomed);
            cx.notify();
        }
    }

    /// Runs a table command; arguments are checked now (LOK-02).
    pub fn run(&mut self, id: &str, values: &[&str]) -> io::Result<()> {
        let command = crate::commands::find(id)?;
        if command.addressed(values) {
            return Err(io::Error::other(format!(
                "{id} names something by number; run it at the state it was read"
            )));
        }
        self.send(input::Input::Run {
            commands: vec![command.owned(values)?],
            at: None,
        });
        Ok(())
    }

    /// The document as the view last saw it.
    pub fn read_at(&self) -> Doc {
        self.doc.clone()
    }

    /// Revision and redraw count; edits move one or both.
    pub fn changes(&self) -> (u64, u64) {
        (self.doc.rev, self.generation)
    }

    /// Runs `id` against `at`, the document as it was read.
    pub fn run_at(&mut self, at: &crate::Doc, id: &str, values: &[&str]) -> io::Result<()> {
        self.run_all_at(at, &[(id, values)])
    }

    /// Runs `commands` in order, all made from the read `at`.
    pub fn run_all_at(&mut self, at: &crate::Doc, commands: &[(&str, &[&str])]) -> io::Result<()> {
        let commands = commands
            .iter()
            .map(|(id, values)| crate::commands::find(id)?.owned(values))
            .collect::<io::Result<_>>()?;
        self.send(input::Input::Run {
            commands,
            at: Some(at.clone()),
        });
        Ok(())
    }

    /// Takes pushed events; the worker lock stays free (LOK-03).
    fn watch(&self, feed: crate::Feed, cx: &mut Context<Self>) -> Task<()> {
        let (worker, doc) = (Arc::clone(&self.worker), self.doc.clone());
        cx.spawn(async move |this, cx| {
            // The resize count measured; none yet.
            let (mut known, mut resized) = (0u64, None);
            loop {
                if this.upgrade().is_none() {
                    break;
                }
                // Awaited, not blocked: no thread waits for events.
                let batch = match feed.next(&doc, known).await {
                    Ok(batch) => {
                        let measured = if resized != Some(batch.resized) {
                            let (worker, doc) = (Arc::clone(&worker), doc.clone());
                            let read = async move { measure(&worker, &doc) };
                            Some(cx.background_executor().spawn(read).await)
                        } else {
                            None
                        };
                        Ok((batch, measured))
                    }
                    Err(error) => Err(error),
                };
                let batch = match batch {
                    Ok(batch) => batch,
                    // Ely closed it with its tab.
                    Err(error) if error.kind() == io::ErrorKind::NotFound => {
                        break log::info!("lok: event watch ends: the document closed");
                    }
                    Err(error) => {
                        log::error!("lok: event watch ends: {}", crate::logged(&error));
                        let message = format!("the document engine stopped: {error}");
                        if this.update(cx, |_, cx| cx.emit(LokError(message))).is_err() {
                            log::info!("lok: the view went first");
                        }
                        break;
                    }
                };
                let (batch, measured) = batch;
                (known, resized) = (batch.seq, Some(batch.resized));
                if this
                    .update(cx, |view, cx| view.apply_batch(batch, measured, cx))
                    .is_err()
                {
                    break;
                }
            }
        })
    }

    /// Takes the cursor; drops the tiles a batch dirties (LOK-03).
    fn apply_batch(
        &mut self,
        mut batch: Events,
        measured: Option<Measured>,
        cx: &mut Context<Self>,
    ) {
        let moved = self.read_text(&mut batch);
        // What the view shows is the document at this revision.
        self.seen_revision(batch.revision);
        self.heard.0 = self.heard.0.max(batch.seq);
        self.heard.1.retain(|&(_, wanted)| wanted > batch.seq);
        match measured {
            Some(Ok((((width, height), pages), zoom))) => {
                self.doc_size = self.at_scale((width as i32, height as i32), zoom);
                if pages.len() != self.pages.len() {
                    log::info!("lok: {} pages", pages.len());
                }
                self.pages = pages;
                self.clamp_scroll();
            }
            Some(Err(error)) => log::warn!("lok: document size lost: {}", crate::logged(&error)),
            None => {}
        }
        if moved {
            self.moves += 1;
            // A moved cursor stays in view, but not mid-drag.
            if self.viewport.1 > 0.0
                && !self.dragging
                && !self.holding
                && let Some(cursor) = batch.cursor
            {
                self.show(cursor, cx);
            }
        }
        // A moved cell cursor stays in view too.
        if batch.cell.cursor != self.cell.cursor
            && self.viewport.1 > 0.0
            && !self.dragging
            && let Some(cell) = batch.cell.cursor
        {
            self.show(cell, cx);
        }
        self.take_math(&batch, cx);
        self.follow_graphic(batch.graphic, cx);
        self.cursor = batch.cursor;
        self.cursor_visible = batch.cursor_visible;
        if !batch.pointer.is_empty() {
            self.pointer = render::pointer(&batch.pointer);
        }
        self.take_selection(batch.selection);
        if batch.cell.functions != self.cell.functions {
            self.picked = 0;
        }
        self.cell = batch.cell;
        self.completion.reported(batch.revision);
        (self.object, self.graphic) = (batch.object, batch.graphic);
        if self.cropping != batch.cropping {
            log::info!("lok: crop mode {}", batch.cropping);
        }
        self.cropping = batch.cropping;
        self.read_borders(batch.table, batch.revision);
        self.review = batch.review;
        self.search = (batch.searched, batch.found);
        self.replaced = batch.replaced;
        self.fonts = batch.fonts;
        if batch.menu.is_some() {
            self.menu = batch.menu;
        }
        for fault in batch.faults {
            cx.emit(LokError(fault));
        }
        let changed = batch.generation != self.generation || batch.all || !batch.rects.is_empty();
        self.take_a11y(batch.a11y, changed, cx);
        self.tabs = (batch.tabs, batch.revision);
        self.states.take(batch.states, batch.revision);
        self.relay(batch.blocked, batch.links, cx);
        self.unreported = true;
        if !changed {
            self.repaint(cx);
            return;
        }
        self.generation = batch.generation;
        let rects = &batch.rects;
        for (&(kx, ky), tile) in &mut self.tiles {
            let (tx, ty) = (kx * TILE_TWIPS, ky * TILE_TWIPS);
            tile.stale |= batch.all
                || rects.iter().any(|&(x, y, w, h)| {
                    tx < x + w && x < tx + TILE_TWIPS && ty < y + h && y < ty + TILE_TWIPS
                });
        }
        // Shown tiles repaint now, not a frame later.
        let dirty: Vec<_> = self
            .on_screen
            .iter()
            .copied()
            .filter(|key| self.tiles.get(key).is_some_and(|tile| tile.stale))
            .collect();
        for key in dirty {
            self.request_tile(key);
        }
        self.repaint(cx);
    }
}

#[cfg(test)]
mod tests;
