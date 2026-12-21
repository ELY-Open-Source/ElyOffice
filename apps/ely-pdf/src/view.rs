//! One open PDF: its pages, tiles, text and picks (PDF-01).

use std::{
    collections::{BTreeSet, HashMap, HashSet, VecDeque},
    io,
    sync::{Arc, Mutex},
};

use ely_gpui_component::primitives::FocusRing as _;
use ely_pdf_engine::{Bookmark, Char, Doc, Worker};
use gpui::{
    Context, EventEmitter, FocusHandle, InteractiveElement as _, IntoElement, ParentElement as _,
    Render, RenderImage, Role, ScrollHandle, StatefulInteractiveElement as _, Styled as _, Window,
    div, prelude::FluentBuilder as _,
};

use crate::engine::{Loaded, MEASURE, Mupdf};
use crate::layout::{Mode, Zoom};
use crate::pages::{TileKey, rect_on};
use crate::select::Selection;

/// Pinch magnification one zoom step takes.
const PINCH_STEP: f32 = 0.2;

/// A failure to show; the window toasts it.
pub struct Failed(pub String);

/// The document changed what it shows.
pub struct Reported;

/// A page or document read that failed once.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Unread {
    Notes(usize),
    Layer(usize),
    Names,
    Files,
    /// The signatures of the file at this path.
    Signatures(std::path::PathBuf),
}

pub struct PdfView {
    worker: Arc<Mutex<Mupdf>>,
    pub doc: Doc,
    /// Page sizes in points; unmeasured ones copy the first.
    pub sizes: Vec<(f32, f32)>,
    pub mode: Mode,
    pub zoom: Zoom,
    pub rotate: i32,
    /// The page at the top, or the one shown.
    pub current: usize,
    pub restore_view: Option<crate::history::Reading>,
    pub layout_anchor: Option<crate::history::Reading>,
    pub sidebar: Option<crate::history::Sidebar>,
    pub measured: usize,
    pub scroll: ScrollHandle,
    pub tiles: HashMap<TileKey, Arc<RenderImage>>,
    /// Images no longer drawn, freed at the next render.
    pub retired: ely_gpui_component::primitives::Retired,
    /// Tiles painted since the last render, where and which.
    pub painted: Vec<(gpui::Bounds<gpui::Pixels>, Arc<RenderImage>)>,
    /// A tile has painted; the first is logged (PERF-05).
    pub drawn: bool,
    /// Tiles the worker could not draw; not asked again.
    pub failed: HashSet<TileKey>,
    /// Tiles retried alone after a multi-tile batch failed.
    pub solo: HashSet<TileKey>,
    /// Reads that failed; not asked again until an edit.
    pub unread: HashSet<Unread>,
    pub text: HashMap<usize, Arc<Vec<Char>>>,
    pub asking_text: HashSet<usize>,
    pub marks: Vec<Bookmark>,
    pub selection: Option<Selection>,
    pub lit: crate::highlight::Lit,
    /// Found words by page, each with its quads.
    pub found: Vec<(usize, Vec<[f32; 8]>)>,
    /// The found word chosen.
    pub chosen: Option<usize>,
    /// Where to scroll once laid out, (x, y) content pixels.
    pub go_to: Option<(f32, f32)>,
    /// Wheel notches gliding the pages; any other scroll ends it.
    pub glide: Option<crate::glide::Glide>,
    /// A middle click's scroll, while it lasts.
    pub autoscroll: Option<ely_ui::autoscroll::Autoscroll>,
    /// A tile is on its way from the worker.
    pub painting: bool,
    /// The way pages last turned: 1 on, -1 back.
    pub heading: isize,
    /// Since when the screen has lacked tiles.
    pub filling: Option<std::time::Instant>,
    /// Each shown page's last whole draw, and its size then.
    pub whole: HashMap<usize, Vec<crate::backdrop::Drawn>>,
    /// The view's size and place, as last painted.
    pub room: gpui::Bounds<gpui::Pixels>,
    /// A page lies under the bottom bar, the right one.
    pub paged: (bool, bool),
    /// Trackpad pixels toward the next zoom step.
    pub wheel: f32,
    /// Pinch magnification toward the next zoom step.
    pub pinch: f32,
    pub flip: crate::flip::Flip,
    pub focus: FocusHandle,
    /// Counts edits; replies from before one are dropped.
    pub version: u64,
    /// Edits landed so far.
    pub edited: u64,
    /// Edits waiting their turn, and whether one runs.
    pub queue: VecDeque<crate::edits::Queued>,
    pub editing: bool,
    /// The running edit may move pages.
    pub moving: bool,
    /// History marks: now, and at the last load or save.
    pub mark: String,
    pub saved: String,
    /// Saves so far: a read from before one is stale.
    pub saves: u64,
    /// Page pictures for the side panel, by page.
    pub thumbs: HashMap<usize, Arc<RenderImage>>,
    pub thumbs_failed: HashSet<usize>,
    /// Pictures from before an edit; shown until repainted.
    pub thumbs_stale: HashSet<usize>,
    /// A picture is on its way from the worker.
    pub thumbing: bool,
    /// Pages picked in the side panel, and the anchor.
    pub picked: BTreeSet<usize>,
    pub anchor: Option<usize>,
    /// The drop zone under a drag: page, lower half.
    pub aimed: Option<(usize, bool)>,
    pub tool: crate::content::Tool,
    /// What pages hold, read while editing.
    pub layers: crate::content::Layers,
    pub reading_layer: bool,
    pub aim: Option<crate::content::Aim>,
    pub offer: Option<ely_ui::menu::Offer<crate::pointed::Pointed>>,
    pub drag: Option<crate::content::Drag>,
    /// The gesture's page, its window origin and scale.
    pub grip: Option<(usize, gpui::Point<gpui::Pixels>, f32)>,
    /// The aim when a gesture began; the panel keeps it.
    pub held: Option<crate::content::Aim>,
    /// Annotations and fields by page, for every tool.
    pub notes: crate::annotate::Notes,
    pub reading_notes: bool,
    /// Links by page, read with the notes.
    pub links: HashMap<usize, Vec<ely_pdf_engine::Link>>,
    /// Every field name in the form, read for new fields.
    pub form_names: Option<Vec<String>>,
    pub reading_names: bool,
    /// The bookmark picked in the side panel, depth first.
    pub mark_pick: Option<usize>,
    /// Attachments, read when listed, and the one picked.
    pub files: Option<Vec<ely_pdf_engine::Attachment>>,
    pub reading_files: bool,
    pub file_pick: Option<String>,
    /// Regions marked to remove; never in the document.
    pub redactions: Vec<ely_pdf_engine::Region>,
    pub sketch: Option<crate::annotate::Sketch>,
    /// A pick to mark once its text is read.
    pub marking: Option<crate::select::Selection>,
    /// Where the last text pick was pressed, in the window.
    pub pressed: Option<gpui::Point<gpui::Pixels>>,
    /// What the document allows, `proto::may` bits.
    pub allowed: u32,
    /// The file read, and its checked signature fields.
    pub signatures: Option<(std::path::PathBuf, Vec<crate::sign::Checked>)>,
    pub reading_signatures: bool,
    pub sign_at: Option<crate::sign::SignAt>,
    /// A visible signature waiting for its place.
    pub stamp: Option<crate::visible::Stamp>,
    /// MuPDF's words, when it repaired the file.
    pub repair: Option<String>,
    /// A draw met damage; the tab hears once.
    pub damage_seen: bool,
}

/// Why a request was refused, by what it needs.
pub fn restricted(needed: &str, cx: &gpui::App) -> gpui::SharedString {
    if needed == "pdf" {
        return ely_ui::i18n::text(cx, "pdf.epub.read_only", &[]);
    }
    let what = ely_ui::i18n::text(cx, &format!("pdf.may.{needed}"), &[]);
    ely_ui::i18n::text(cx, "pdf.restricted", &[("what", &what)])
}

/// Page sizes in points; unmeasured pages copy the first.
pub fn sizes(pages: usize, first: &[[f32; 4]]) -> Vec<(f32, f32)> {
    let size = |b: &[f32; 4]| (b[2] - b[0], b[3] - b[1]);
    let mut sizes = vec![size(&first[0]); pages];
    for (at, bounds) in first.iter().enumerate() {
        sizes[at] = size(bounds);
    }
    sizes
}

impl EventEmitter<Failed> for PdfView {}
impl EventEmitter<Reported> for PdfView {}

impl PdfView {
    /// All its images, for a closing tab to free.
    pub fn retire_all(&mut self) -> ely_gpui_component::primitives::Retired {
        let mut images = std::mem::take(&mut self.retired);
        let tiles = self.tiles.drain().map(|(_, image)| image);
        // Its images also sit in tiles or retired.
        self.whole.clear();
        self.lit.retire(&mut images);
        for image in tiles.chain(self.thumbs.drain().map(|(_, image)| image)) {
            images.push(image);
        }
        images
    }

    pub fn new(worker: Arc<Mutex<Mupdf>>, loaded: Loaded, cx: &mut Context<Self>) -> Self {
        let sizes = sizes(loaded.pages, &loaded.first);
        log::info!("pdf: a view of {} pages", loaded.pages);
        let measured = loaded.first.len();
        let mut view = PdfView {
            worker,
            doc: loaded.doc,
            sizes,
            mode: Mode::Continuous,
            zoom: Zoom::Width,
            rotate: 0,
            current: 0,
            restore_view: None,
            layout_anchor: None,
            sidebar: None,
            measured,
            scroll: ScrollHandle::new(),
            tiles: HashMap::new(),
            retired: Default::default(),
            painted: Vec::new(),
            drawn: false,
            failed: HashSet::new(),
            solo: HashSet::new(),
            unread: HashSet::new(),
            text: HashMap::new(),
            asking_text: HashSet::new(),
            marks: loaded.marks,
            selection: None,
            lit: Default::default(),
            found: Vec::new(),
            chosen: None,
            go_to: None,
            glide: None,
            autoscroll: None,
            painting: false,
            heading: 1,
            filling: None,
            whole: HashMap::new(),
            room: gpui::Bounds::default(),
            paged: (false, false),
            wheel: 0.0,
            pinch: 0.0,
            flip: Default::default(),
            focus: cx.focus_handle().tab_stop(true),
            version: 0,
            edited: 0,
            queue: VecDeque::new(),
            editing: false,
            moving: false,
            saved: loaded.mark.clone(),
            saves: 0,
            mark: loaded.mark,
            thumbs: HashMap::new(),
            thumbs_failed: HashSet::new(),
            thumbs_stale: HashSet::new(),
            thumbing: false,
            picked: BTreeSet::new(),
            anchor: None,
            aimed: None,
            tool: crate::content::Tool::Read,
            layers: HashMap::new(),
            reading_layer: false,
            aim: None,
            offer: None,
            drag: None,
            held: None,
            grip: None,
            notes: HashMap::new(),
            reading_notes: false,
            links: HashMap::new(),
            form_names: None,
            reading_names: false,
            mark_pick: None,
            files: None,
            reading_files: false,
            file_pick: None,
            redactions: Vec::new(),
            sketch: None,
            marking: None,
            pressed: None,
            allowed: loaded.allowed,
            signatures: None,
            reading_signatures: false,
            sign_at: None,
            stamp: None,
            repair: loaded.repaired.clone(),
            damage_seen: false,
        };
        view.measure(measured, cx);
        view
    }

    /// Says the step keyed `what` failed; the window shows it.
    pub fn fail(&self, what: &str, error: &io::Error, cx: &mut Context<Self>) {
        log::error!("pdf: {what} failed ({:?})", error.kind());
        let text = match ely_pdf_engine::refused(error) {
            _ if ely_pdf_engine::is_stale(error) => {
                ely_ui::i18n::text(cx, "pdf.object.changed", &[])
            }
            Some(needed) => restricted(needed, cx),
            None => ely_ui::i18n::text(
                cx,
                "pdf.failed",
                &[
                    ("what", &ely_ui::i18n::text(cx, what, &[])),
                    ("error", &crate::reason::reason(cx, error)),
                ],
            ),
        };
        cx.emit(Failed(text.to_string()));
    }

    /// Runs `work` off the window; edits between drop `then`.
    pub fn read<T: Send + 'static>(
        &self,
        work: impl FnOnce(&mut Worker) -> io::Result<T> + Send + 'static,
        then: impl FnOnce(&mut Self, io::Result<T>, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) {
        let version = self.version;
        self.off(
            work,
            move |view, done, cx| match view.version == version {
                true => then(view, done, cx),
                false => log::info!("pdf: a read from before an edit is dropped"),
            },
            cx,
        );
    }

    /// Runs `work` off the window, then `then` here.
    pub fn off<T: Send + 'static>(
        &self,
        work: impl FnOnce(&mut Worker) -> io::Result<T> + Send + 'static,
        then: impl FnOnce(&mut Self, io::Result<T>, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) {
        self.off_map(work, |done| done, then, cx);
    }

    /// Runs `work` under the worker lock, then `map` off it.
    pub fn off_map<W: Send + 'static, T: Send + 'static>(
        &self,
        work: impl FnOnce(&mut Worker) -> io::Result<W> + Send + 'static,
        map: impl FnOnce(W) -> T + Send + 'static,
        then: impl FnOnce(&mut Self, io::Result<T>, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) {
        let worker = self.worker.clone();
        cx.spawn(async move |this, cx| {
            let done = cx
                .background_executor()
                .spawn(async move {
                    let raw = work(worker.lock().expect("the worker lock").get()?)?;
                    Ok(map(raw))
                })
                .await;
            if this.update(cx, |view, cx| then(view, done, cx)).is_err() {
                log::info!("pdf: a reply outlived its view");
            }
        })
        .detach();
    }

    /// Measures the other pages, a batch at a time.
    pub fn measure(&mut self, from: usize, cx: &mut Context<Self>) {
        let (doc, count) = (self.doc, (self.sizes.len() - from).min(MEASURE));
        if count == 0 {
            return;
        }
        self.read(
            move |worker| worker.bounds(doc, from, count),
            move |view, read, cx| match read {
                Ok(boxes) => {
                    for (at, b) in boxes.iter().enumerate() {
                        view.sizes[from + at] = (b[2] - b[0], b[3] - b[1]);
                    }
                    view.measured = from + boxes.len();
                    cx.emit(Reported);
                    cx.notify();
                    view.measure(from + count, cx);
                }
                Err(error) => view.fail("pdf.doing.sizes", &error, cx),
            },
            cx,
        );
    }

    /// The reader moved; no kept place comes back.
    pub(crate) fn forget_place(&mut self) {
        self.glide = None;
        self.restore_view = None;
        self.layout_anchor = None;
    }

    /// Scrolls `page` into view, `y` points near the top.
    pub fn show(&mut self, page: usize, y: f32, cx: &mut Context<Self>) {
        let changed = self.current != page;
        self.forget_place();
        self.current = page;
        if let Some(at) = self.landing(&self.laid_out(), page, y) {
            self.go_to = Some(at);
            self.filling.get_or_insert_with(std::time::Instant::now);
        }
        if changed {
            cx.emit(Reported);
        }
        cx.notify();
    }

    /// Where a jump to `page`, `y` points down, scrolls.
    pub fn landing(&self, laid: &crate::layout::Layout, page: usize, y: f32) -> Option<(f32, f32)> {
        let place = laid.placed.iter().find(|place| place.page == page)?;
        let (_, top, _, _) = rect_on([0.0, y, 0.0, y], self.sizes[page], self.rotate, laid.scale);
        let x = match self.mode {
            Mode::Horizontal => (place.x - crate::layout::GAP).max(0.0),
            _ => self.across(place),
        };
        let y = (place.y + top - crate::layout::GAP * 2.0).max(0.0);
        // The scroll stops at the content's end.
        let (room_w, room_h) = (
            f32::from(self.room.size.width),
            f32::from(self.room.size.height),
        );
        Some((
            x.min((laid.size.0 - room_w).max(0.0)),
            y.min((laid.size.1 - room_h).max(0.0)),
        ))
    }

    /// Across: stay while the page shows whole or fills.
    fn across(&self, place: &crate::layout::Placed) -> f32 {
        let (left, wide) = (
            -f32::from(self.scroll.offset().x),
            f32::from(self.room.size.width),
        );
        let seen = (place.x + place.w).min(left + wide) - place.x.max(left);
        match seen + crate::layout::GAP >= place.w.min(wide) {
            true => left,
            false => (place.x - crate::layout::GAP).max(0.0),
        }
    }

    /// Every page tile goes; images are freed next render.
    pub fn retire_tiles(&mut self) {
        self.solo.clear();
        for (_, image) in self.tiles.drain() {
            self.retired.push(image);
        }
    }

    /// Changes how pages show; the spot read stays put.
    pub fn change(&mut self, change: impl FnOnce(&mut Self, f32), cx: &mut Context<Self>) {
        self.forget_place();
        // A scroll not yet drawn counts.
        let offset = self.scroll.offset();
        let (left, top) = self
            .go_to
            .unwrap_or((-f32::from(offset.x), -f32::from(offset.y)));
        let was = self.laid_out();
        let row = was
            .placed
            .iter()
            .filter(|place| place.y + place.h > top)
            .map(|place| place.row)
            .min();
        let in_row: Vec<_> = was
            .placed
            .iter()
            .filter(|place| Some(place.row) == row)
            .collect();
        // The row's tallest page starts it.
        let row_top = in_row
            .iter()
            .map(|place| place.y)
            .fold(f32::INFINITY, f32::min);
        let mode = self.mode;
        change(self, was.scale);
        // The menu ticks the mode shown.
        if self.mode != mode {
            cx.emit(Reported);
        }
        self.retire_tiles();
        let laid = self.laid_out();
        // In that row: still shown, then nearest the left.
        let shown: std::collections::HashSet<usize> =
            laid.placed.iter().map(|place| place.page).collect();
        let gone = |place: &crate::layout::Placed| !shown.contains(&place.page);
        let across =
            |place: &crate::layout::Placed| (place.x - left).max(left - place.x - place.w).max(0.0);
        let anchor = in_row
            .into_iter()
            .min_by(|a, b| gone(a).cmp(&gone(b)).then(across(a).total_cmp(&across(b))));
        // In the row as a share; above it in pixels.
        let (anchor, spot) = anchor.map_or((self.current, (0.0, 0.0, 0.0)), |place| {
            let down = (top.max(row_top) - place.y) / place.h;
            (
                place.page,
                ((left - place.x) / place.w, down, (top - row_top).min(0.0)),
            )
        });
        // Else the page read, at its top.
        let held = match laid.placed.iter().find(|place| place.page == anchor) {
            Some(place) => Some((place, spot)),
            None => laid
                .placed
                .iter()
                .find(|place| place.page == self.current)
                .map(|place| (place, (spot.0, 0.0, 0.0))),
        };
        if let Some((place, (x, down, above))) = held {
            self.go_to = Some((
                (place.x + x * place.w).max(0.0),
                (place.y + down * place.h + above).max(0.0),
            ));
            log::info!(
                "pdf: view changed; page {} held at {x:.2}, {down:.2}, {above:.0} px at scale {:.2}",
                place.page + 1,
                laid.scale
            );
        }
        cx.notify();
    }

    /// Ctrl (Cmd on macOS) and the wheel step the zoom.
    pub fn wheel_zoom(&mut self, event: &gpui::ScrollEvent, cx: &mut Context<Self>) {
        let steps = ely_ui::wheel::steps(event, &mut self.wheel);
        for _ in 0..steps.unsigned_abs() {
            self.change(
                |view, now| view.zoom = Zoom::Scale(crate::keys::stepped(now, steps > 0)),
                cx,
            );
        }
    }

    /// A pinch over the pages steps the zoom.
    pub fn pinch_zoom(&mut self, event: &gpui::PinchEvent, over: bool, cx: &mut Context<Self>) {
        if event.phase != gpui::TouchPhase::Moved {
            self.pinch = 0.0;
            return;
        }
        if !over {
            return;
        }
        self.pinch += event.delta;
        let steps = (self.pinch / PINCH_STEP).trunc();
        self.pinch -= steps * PINCH_STEP;
        for _ in 0..steps.abs() as u32 {
            let now = self.laid_out().scale;
            let next = crate::keys::stepped(now, steps > 0.0);
            // A fitted scale past the last step stays put.
            if (next - now) * steps.signum() <= 0.001 {
                break;
            }
            self.change(|view, _| view.zoom = Zoom::Scale(next), cx);
        }
    }

    /// Shown pages' text for a reader; missing text asked.
    fn reading(
        &mut self,
        shown: Vec<usize>,
        cx: &mut Context<Self>,
    ) -> impl FnOnce(&mut gpui::A11ySubtreeBuilder) + 'static {
        let texts = shown
            .into_iter()
            .filter_map(|page| Some((page, self.page_text(page, cx)?)))
            .collect();
        let span = self.selection.and_then(|selection| {
            selection.span(|page| self.text.get(&page).map(|chars| chars.as_slice()))
        });
        crate::reading::pages(texts, span)
    }

    /// Moves `by` pages; side by side, a pair.
    pub fn turn(&mut self, by: isize, cx: &mut Context<Self>) {
        let last = self.sizes.len().saturating_sub(1) as isize;
        let page = match self.mode {
            Mode::Two | Mode::Book if by.abs() == 1 => {
                let rows = crate::layout::pair(self.mode, last as usize) as isize;
                let row =
                    (crate::layout::pair(self.mode, self.current) as isize + by).clamp(0, rows);
                crate::layout::pair_start(self.mode, row as usize) as isize
            }
            _ => self.current as isize + by,
        }
        .clamp(0, last) as usize;
        self.heading = by.signum();
        self.show(page, 0.0, cx);
    }
}

impl Render for PdfView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.retired.release(window);
        let (pages, shown) = self.page_view(window, cx);
        let reading = window.is_a11y_active().then(|| self.reading(shown, cx));
        div()
            .id("pdf-view")
            .role(Role::Document)
            .aria_label(ely_ui::i18n::text(cx, "pdf.document", &[]))
            .size_full()
            .border_1()
            .border_color(gpui::transparent_black())
            .focus_ring(cx)
            .track_focus(&self.focus)
            .when_some(reading, |view, reading| {
                view.a11y_synthetic_children(reading)
            })
            .child(pages)
    }
}
