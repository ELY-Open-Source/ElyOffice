//! Presenting: pages full screen, a presenter view (PDF-15).

use std::{collections::HashMap, io, rc::Rc, sync::Arc, time::Instant};

use ely_gpui_component::primitives::{Retired, Severity};
use ely_office::prelude::*;
use ely_office::present::{DIGITS, Step, fit, pick, step};
use ely_ui::commands;
use gpui::{
    AnyWindowHandle, App, AppContext as _, Context, DisplayEvent, DisplayId, Div, Entity, Global,
    InteractiveElement as _, KeyBinding, Keystroke, MenuItem, Pixels, PlatformDisplay, RenderImage,
    SharedString, Subscription, Task, WeakEntity, Window, actions,
};

use crate::view::PdfView;
use crate::viewer::Viewer;

mod screens;

actions!(pdf, [PresentFromStart, PresentFromHere]);

/// A page picture's longest side, in pixels.
const LONGEST: f32 = 2560.0;

/// The app's one show, across its windows.
#[derive(Default)]
struct Playing(Option<WeakEntity<Present>>);

impl Global for Playing {}

/// Whether a show plays in any window.
fn playing(cx: &App) -> bool {
    let show = cx
        .try_global::<Playing>()
        .and_then(|p| p.0.as_ref()?.upgrade());
    show.is_some_and(|show| !show.read(cx).ended())
}

/// The menu rows, for the View menu.
pub fn items(cx: &App) -> [MenuItem; 2] {
    let label = |key: &str| Viewer::text(cx, key, &[]);
    [
        MenuItem::action(label("pdf.present.from_start"), PresentFromStart),
        MenuItem::action(label("pdf.present.from_here"), PresentFromHere),
    ]
}

pub fn bind(cx: &mut App) {
    let at = Some(commands::CONTEXT);
    cx.bind_keys([
        KeyBinding::new("f5", PresentFromStart, at),
        KeyBinding::new("shift-f5", PresentFromHere, at),
    ]);
}

pub fn on(root: Div, cx: &mut Context<Viewer>) -> Div {
    root.on_action(cx.listener(|v, _: &PresentFromStart, window, cx| v.present(false, window, cx)))
        .on_action(cx.listener(|v, _: &PresentFromHere, window, cx| v.present(true, window, cx)))
}

/// A page's size in points, turned by `rotate`.
fn turned((w, h): (f32, f32), rotate: i32) -> (f32, f32) {
    match rotate.rem_euclid(360) {
        90 | 270 => (h, w),
        _ => (w, h),
    }
}

/// Beamer's notes-on-the-right pages: twice as wide as high.
fn split(beamer: bool, (w, h): (f32, f32)) -> bool {
    beamer && w > 2.0 * h
}

/// The part of a page the audience sees.
fn seen((w, h): (f32, f32), split: bool) -> (f32, f32) {
    match split {
        true => (w / 2.0, h),
        false => (w, h),
    }
}

/// A page's picture scale and tile for an audience `room`.
fn scaled((w, h): (f32, f32), split: bool, room: (Pixels, Pixels)) -> (f32, [i32; 4]) {
    let part = seen((w, h), split);
    let shown = fit(part, room);
    let wide = (f32::from(shown.0) * 2.0).max(1.0);
    let scale = (wide / part.0).min(LONGEST / w.max(h));
    (
        scale,
        [0, 0, (w * scale).ceil() as i32, (h * scale).ceil() as i32],
    )
}

/// A drawn page: turned size, picture, Beamer's; None when stale.
type Drawn = Option<io::Result<((f32, f32), Arc<RenderImage>, bool)>>;

pub struct Present {
    view: WeakEntity<PdfView>,
    viewer: WeakEntity<Viewer>,
    /// The view's edits when the show began.
    version: u64,
    pub count: usize,
    rotate: i32,
    /// The audience's screen, in pixels.
    room: (Pixels, Pixels),
    pub page: usize,
    pub black: bool,
    pub laser: bool,
    /// The pointer on the page, as shares.
    pub pointer: Option<(f32, f32)>,
    /// Digits typed toward a jump.
    pub typed: String,
    pub began: Instant,
    pub windows: Vec<AnyWindowHandle>,
    pub presenter: bool,
    pictures: HashMap<usize, Arc<RenderImage>>,
    /// Turned page sizes, read with their pictures.
    sizes: HashMap<usize, (f32, f32)>,
    asking: Option<usize>,
    /// Whether Beamer made it; read with the first page.
    beamer: Option<bool>,
    /// Pages that could not be drawn, and why.
    failed: HashMap<usize, io::Error>,
    /// Per window, audience then presenter: images to free.
    pub(crate) retired: [Retired; 2],
    /// The screens shown on; unplugging one ends the show.
    screens: Vec<DisplayId>,
    _displays: Subscription,
    ended: bool,
}

impl Present {
    fn new(
        (view, viewer): (Entity<PdfView>, WeakEntity<Viewer>),
        (page, room, screens): (usize, (Pixels, Pixels), Vec<DisplayId>),
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&view, |present: &mut Self, view, cx| {
            if view.read(cx).version != present.version {
                log::info!("pdf: the document changed, so the show ends");
                present.end_saying("pdf.present.changed", cx);
            }
        })
        .detach();
        // A reload swaps the view; a closed tab drops it.
        cx.observe_release(&view, |present: &mut Self, _, cx| {
            log::info!("pdf: the document closed, so the show ends");
            present.end_saying("pdf.present.closed", cx);
        })
        .detach();
        let me = cx.weak_entity();
        let displays = cx.observe_displays(move |event, cx| {
            if let DisplayEvent::Removed(id) = event
                && let Err(error) = me.update(cx, |present, cx| present.unplugged(id, cx))
            {
                log::info!("pdf: a screen went after the show: {error}");
            }
        });
        let read = view.read(cx);
        let mut present = Present {
            view: view.downgrade(),
            viewer,
            version: read.version,
            count: read.sizes.len(),
            rotate: read.rotate,
            room,
            page: page.min(read.sizes.len().saturating_sub(1)),
            black: false,
            laser: false,
            pointer: None,
            typed: String::new(),
            began: Instant::now(),
            windows: Vec::new(),
            presenter: screens.len() > 1,
            pictures: HashMap::new(),
            sizes: HashMap::new(),
            asking: None,
            beamer: None,
            failed: HashMap::new(),
            retired: Default::default(),
            screens,
            _displays: displays,
            ended: false,
        };
        present.fetch(cx);
        present
    }

    /// The page after this one, if any.
    pub fn upcoming(&self) -> Option<usize> {
        Some(self.page + 1).filter(|next| *next < self.count)
    }

    /// Page `page`'s size in points, as turned.
    pub fn size(&self, page: usize, cx: &App) -> (f32, f32) {
        if let Some(size) = self.sizes.get(&page) {
            return *size;
        }
        let size = (self.view.upgrade())
            .and_then(|view| view.read(cx).sizes.get(page).copied())
            .unwrap_or((612.0, 792.0));
        turned(size, self.rotate)
    }

    /// Whether page `page`'s right half is notes.
    pub fn split(&self, page: usize, cx: &App) -> bool {
        split(self.beamer == Some(true), self.size(page, cx))
    }

    /// Page `page`'s size as the audience sees it.
    pub fn seen(&self, page: usize, cx: &App) -> (f32, f32) {
        seen(self.size(page, cx), self.split(page, cx))
    }

    pub fn picture(&self, page: usize) -> Option<Arc<RenderImage>> {
        self.pictures.get(&page).cloned()
    }

    /// The pages worth holding: this, the next, the last.
    fn wanted(&self) -> [Option<usize>; 3] {
        [Some(self.page), self.upcoming(), self.page.checked_sub(1)]
    }

    /// Hands an image to each window that drew it.
    fn retire(&mut self, image: Arc<RenderImage>) {
        if self.presenter {
            self.retired[1].push(image.clone());
        }
        self.retired[0].push(image);
    }

    /// Asks the worker for the first wanted page missing.
    fn fetch(&mut self, cx: &mut Context<Self>) {
        let wanted = self.wanted();
        let gone: Vec<_> = (self.pictures.keys())
            .filter(|page| !wanted.contains(&Some(**page)))
            .copied()
            .collect();
        for page in gone {
            if let Some(image) = self.pictures.remove(&page) {
                self.retire(image);
            }
        }
        if self.asking.is_some() || self.ended {
            return;
        }
        let Some(page) = wanted
            .into_iter()
            .flatten()
            .find(|page| !self.pictures.contains_key(page) && !self.failed.contains_key(page))
        else {
            return;
        };
        let Some(view) = self.view.upgrade() else {
            return;
        };
        let (room, rotate, version, me) = (self.room, self.rotate, self.version, cx.weak_entity());
        let known = self.beamer;
        self.asking = Some(page);
        view.update(cx, |view, cx| {
            let doc = view.doc;
            // Its true size: pages past the first hundred are guessed.
            let work = move |worker: &mut ely_pdf_engine::Worker| {
                let bounds = worker.bounds(doc, page, 1)?;
                let b = bounds
                    .first()
                    .ok_or_else(|| io::Error::other("a page without bounds"))?;
                let size = turned((b[2] - b[0], b[3] - b[1]), rotate);
                let beamer = match known {
                    Some(beamer) => beamer,
                    None => (worker.properties(doc)?.creator)
                        .is_some_and(|by| by.starts_with("LaTeX with Beamer class")),
                };
                let (scale, tile) = scaled(size, split(beamer, size), room);
                let painted = worker.render(doc, page, (scale, rotate), tile)?;
                Ok((size, tile, painted, beamer))
            };
            view.off(
                work,
                move |view, drawn, cx| {
                    let drawn: Drawn = match drawn {
                        _ if view.version != version => None,
                        Err(error) if ely_pdf_engine::is_stale(&error) => None,
                        Err(error) => Some(Err(error)),
                        Ok((size, tile, painted, beamer)) => {
                            if painted.damaged {
                                view.found_damage(cx);
                            }
                            let pixels = (tile[2] as u32, tile[3] as u32);
                            Some(match crate::pages::picture(pixels, painted.bgra) {
                                Some(image) => Ok((size, image, beamer)),
                                None => Err(io::Error::other("a page picture of the wrong size")),
                            })
                        }
                    };
                    // The show reads this view: wait until it is free.
                    cx.defer(move |cx| {
                        if let Err(error) =
                            me.update(cx, |present, cx| present.landed(page, drawn, cx))
                        {
                            log::info!("pdf: the show ended before its page came: {error}");
                        }
                    });
                },
                cx,
            )
        });
    }

    fn landed(&mut self, page: usize, drawn: Drawn, cx: &mut Context<Self>) {
        self.asking = None;
        match drawn {
            // Asking again would meet the same stale mark.
            None => {
                log::info!("pdf: a show page is stale, so the show ends");
                return self.end_saying("pdf.present.changed", cx);
            }
            Some(Ok((size, image, beamer))) => {
                if self.beamer.is_none() {
                    log::info!("pdf: the show reads Beamer notes: {beamer}");
                }
                self.beamer = Some(beamer);
                self.sizes.insert(page, size);
                if let Some(old) = self.pictures.insert(page, image) {
                    self.retire(old);
                }
            }
            Some(Err(error)) => {
                log::error!("pdf: show page {} failed ({:?})", page + 1, error.kind());
                self.failed.insert(page, error);
            }
        }
        if !self.failed_here(cx) {
            self.fetch(cx);
        }
        cx.notify();
    }

    /// A failed page ends the show; its window says why.
    fn failed_here(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(error) = self.failed.remove(&self.page) else {
            return false;
        };
        self.close(cx);
        let view = self.view.clone();
        cx.defer(move |cx| {
            if let Err(gone) =
                view.update(cx, |view, cx| view.fail("pdf.doing.present", &error, cx))
            {
                log::info!("pdf: the view went before its show's error: {gone}");
            }
        });
        true
    }

    /// Frees images window `which` no longer draws.
    pub fn free(&mut self, which: usize, window: &mut Window) {
        self.retired[which].release_all(window);
    }

    fn go(&mut self, page: usize, cx: &mut Context<Self>) {
        self.typed.clear();
        if page != self.page {
            log::info!("pdf: the show goes to page {}", page + 1);
        }
        self.page = page;
        if !self.failed_here(cx) {
            self.fetch(cx);
        }
        cx.notify();
    }

    pub fn next(&mut self, cx: &mut Context<Self>) {
        match self.upcoming() {
            Some(next) => self.go(next, cx),
            None => self.close(cx),
        }
    }

    pub fn previous(&mut self, cx: &mut Context<Self>) {
        self.go(self.page.saturating_sub(1), cx);
    }

    /// Goes to page `number`, counted from one.
    pub fn jump(&mut self, number: usize, cx: &mut Context<Self>) {
        match (1..=self.count).contains(&number) {
            true => self.go(number - 1, cx),
            false => {
                log::info!("pdf: the show has no page {number}");
                self.typed.clear();
                cx.notify();
            }
        }
    }

    pub fn toggle_black(&mut self, cx: &mut Context<Self>) {
        self.black = !self.black;
        log::info!("pdf: black screen {}", self.black);
        cx.notify();
    }

    pub fn toggle_laser(&mut self, cx: &mut Context<Self>) {
        self.laser = !self.laser;
        self.pointer = None;
        log::info!("pdf: laser pointer {}", self.laser);
        cx.notify();
    }

    pub fn point(&mut self, at: Option<(f32, f32)>, cx: &mut Context<Self>) {
        if self.laser && self.pointer != at {
            self.pointer = at;
            cx.notify();
        }
    }

    pub fn reset_timer(&mut self, cx: &mut Context<Self>) {
        self.began = Instant::now();
        cx.notify();
    }

    /// Show keys; true when taken.
    pub fn key(&mut self, keystroke: &Keystroke, cx: &mut Context<Self>) -> bool {
        let Some(step) = step(keystroke, &self.typed) else {
            return false;
        };
        match step {
            Step::Next => self.next(cx),
            Step::Previous => self.previous(cx),
            Step::First => self.go(0, cx),
            Step::Last => self.go(self.count.saturating_sub(1), cx),
            Step::Jump(number) => self.jump(number, cx),
            Step::Digit(digit) => {
                if self.typed.len() < DIGITS {
                    self.typed.push(digit);
                    cx.notify();
                }
            }
            Step::Clear => {
                self.typed.clear();
                cx.notify();
            }
            Step::Black => self.toggle_black(cx),
            Step::Laser => self.toggle_laser(cx),
            Step::Close => self.close(cx),
        }
        true
    }

    /// A show window opened; a show already over closes it.
    fn opened(&mut self, window: AnyWindowHandle, cx: &mut Context<Self>) {
        if !self.ended {
            return self.windows.push(window);
        }
        cx.defer(move |cx| {
            if let Err(error) = window.update(cx, |_, window, _| window.remove_window()) {
                log::error!("pdf: a show window did not close: {error}");
            }
        });
    }

    fn unplugged(&mut self, id: DisplayId, cx: &mut Context<Self>) {
        if self.screens.contains(&id) {
            log::info!("pdf: a show screen was unplugged, so the show ends");
            self.end_saying("pdf.present.unplugged", cx);
        }
    }

    /// Ends the show and says why in a toast.
    fn end_saying(&mut self, why: &'static str, cx: &mut Context<Self>) {
        if self.ended {
            return;
        }
        self.close(cx);
        let (viewer, text): (_, SharedString) = (self.viewer.clone(), Viewer::text(cx, why, &[]));
        // The viewer may be the one closing the tab.
        cx.defer(move |cx| {
            if let Err(error) =
                viewer.update(cx, |viewer, cx| viewer.toast(text, Severity::Info, cx))
            {
                log::info!("pdf: the viewer went before its show ended: {error}");
            }
        });
    }

    /// A window closed; the show ends with it.
    fn window_gone(&mut self, window: AnyWindowHandle, cx: &mut Context<Self>) {
        self.windows.retain(|open| *open != window);
        self.close(cx);
    }

    pub fn ended(&self) -> bool {
        self.ended
    }

    /// Closes the windows; the viewer forgets the show.
    pub fn close(&mut self, cx: &mut Context<Self>) {
        if std::mem::replace(&mut self.ended, true) {
            return;
        }
        log::info!("pdf: the show ends");
        let (windows, viewer, me) = (
            std::mem::take(&mut self.windows),
            self.viewer.clone(),
            cx.entity_id(),
        );
        // A key may come from a window being closed.
        cx.defer(move |cx| {
            for window in windows {
                if let Err(error) = window.update(cx, |_, window, _| window.remove_window()) {
                    log::error!("pdf: a show window did not close: {error}");
                }
            }
            if let Some(viewer) = viewer.upgrade() {
                viewer.update(cx, |viewer, cx| {
                    if viewer.present.as_ref().is_some_and(|p| p.entity_id() == me) {
                        viewer.present = None;
                        cx.notify();
                    }
                });
            }
        });
        cx.notify();
    }
}

/// Opens one show window, which joins `present` as it opens.
fn open(
    present: &Entity<Present>,
    display: &Rc<dyn PlatformDisplay>,
    presenter: bool,
    cx: &mut App,
) -> Task<ely_ui::opener::Opened> {
    let options = ely_office::present::options(display, ely_platform::AppId::Pdf);
    let (built, joins, ends) = (present.clone(), present.clone(), present.downgrade());
    let start = move |cx: &mut App| {
        cx.open_window(options, move |window, cx| {
            ely_ui::scale_window(window, cx);
            ely_office::present::cover(window);
            let handle = window.window_handle();
            let view = cx.new(|cx| screens::Screen::new(built, presenter, cx));
            cx.observe_release(&view, move |_, cx| {
                if let Err(error) = ends.update(cx, |p, cx| p.window_gone(handle, cx)) {
                    log::info!("pdf: the show went before its window: {error}");
                }
            })
            .detach();
            window.focus(&view.read(cx).focus.clone(), cx);
            view
        })
    };
    let done = move |opened: Result<gpui::WindowHandle<screens::Screen>, _>, cx: &mut App| {
        if let Ok(window) = opened {
            joins.update(cx, |present, cx| present.opened(window.into(), cx));
        }
    };
    ely_ui::opener::open(None, start, done, cx)
}

impl Viewer {
    /// Presents the active tab from the first or shown page.
    pub fn present(&mut self, here: bool, window: &mut Window, cx: &mut Context<Self>) {
        if playing(cx) {
            log::info!("pdf: already presenting");
            let text = Self::text(cx, "pdf.present.busy", &[]);
            return self.toast(text, Severity::Warning, cx);
        }
        let Some(view) = self.active_view() else {
            return;
        };
        let all = cx.displays();
        let own = window.display(cx).map(|display| display.id());
        let origins: Vec<_> = (all.iter())
            .map(|d| {
                (
                    f32::from(d.bounds().origin.x),
                    f32::from(d.bounds().origin.y),
                )
            })
            .collect();
        let own = own.and_then(|own| all.iter().position(|d| d.id() == own));
        let Some((audience, presenter)) = pick(&origins, own) else {
            return log::warn!("pdf: no screen to present on");
        };
        let (audience, presenter) = (all[audience].clone(), presenter.map(|at| all[at].clone()));
        let page = match here {
            true => view.read(cx).current,
            false => 0,
        };
        log::info!(
            "pdf: presents from page {}, {} screens",
            page + 1,
            all.len()
        );
        let room = audience.bounds().size;
        let viewer = cx.weak_entity();
        let used = [Some(audience.id()), presenter.as_ref().map(|d| d.id())];
        let start = (
            page,
            (room.width, room.height),
            used.into_iter().flatten().collect(),
        );
        let present = cx.new(|cx| Present::new((view, viewer), start, cx));
        cx.set_global(Playing(Some(present.downgrade())));
        // The audience window opens last, so it is in front.
        let openings: Vec<_> = (presenter.iter().map(|d| (d, true)))
            .chain([(&audience, false)])
            .map(|(display, presenter)| open(&present, display, presenter, cx))
            .collect();
        self.present = Some(present.clone());
        cx.spawn(async move |viewer, cx| {
            let mut failed = None;
            for opening in openings {
                if let Err(error) = opening.await {
                    failed = Some(error);
                }
            }
            let done = viewer.update(cx, |viewer, cx| {
                if let Some(error) = failed {
                    present.update(cx, |present, cx| present.close(cx));
                    if let ely_ui::opener::Unopened::Failed(error) = error {
                        let text = Self::text(
                            cx,
                            "pdf.failed",
                            &[
                                ("what", &Self::text(cx, "pdf.doing.present", &[])),
                                ("error", &error),
                            ],
                        );
                        viewer.toast(text, Severity::Danger, cx);
                    }
                }
            });
            if done.is_err() {
                log::info!("pdf: the viewer closed while its show opened");
                cx.update(|cx| present.update(cx, |present, cx| present.close(cx)));
            }
        })
        .detach();
    }
}

#[cfg(test)]
mod tests;
