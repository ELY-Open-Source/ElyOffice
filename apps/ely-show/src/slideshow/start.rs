//! Starting a show: a copy read, screens picked, windows open.

use std::{
    io,
    path::PathBuf,
    rc::Rc,
    sync::{Arc, Mutex},
};

use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    data_display::DescriptionList,
    forms::{Choice, Select, Switch},
    overlays::Dialog as Card,
    primitives::Severity,
};
use ely_lok::{Doc, Worker, show::ShowSlide};
use ely_office::prelude::*;
use ely_platform::AppId;
use ely_ui::opener::{Opened, Unopened};
use gpui::{
    AnyElement, AnyWindowHandle, App, AppContext as _, Bounds, Context, DisplayId, Entity,
    EntityId, IntoElement, ParentElement as _, Pixels, PlatformDisplay, Task, WeakEntity, Window,
    WindowBounds, WindowHandle, WindowOptions,
};

use super::{
    Show,
    audience::Audience,
    links::{self, Link},
    presenter::Presenter,
};
use crate::deck::Deck;
use crate::dialog::{Dialog, edit};

/// Layer pixels never pass this width.
const WIDEST: f32 = 1920.0;

/// A show waiting for its screens.
pub struct Starting {
    tab: u64,
    slides: Box<[ShowSlide]>,
    links: Box<[Vec<Link>]>,
    first: usize,
    /// The source's slide ids, read with the copy.
    ids: Vec<u64>,
    /// The copy the show plays, and its file.
    doc: Doc,
    copy: PathBuf,
    /// The audience's screen; None when none is left.
    audience: Option<DisplayId>,
    /// Unplugs when the audience was set.
    seen: u64,
    presenter: bool,
}

/// Closes and deletes the show's copy, off the window.
pub fn discard(worker: Arc<Mutex<Worker>>, doc: Doc, copy: PathBuf, cx: &App) {
    cx.background_spawn(async move {
        if let Err(error) = worker.lock().expect("the worker lock").close_doc(doc) {
            log::error!("show: the copy did not close: {}", ely_lok::logged(&error));
        }
        if let Err(error) = std::fs::remove_file(&copy) {
            log::warn!(
                "show: {} stays: {}",
                copy.display(),
                ely_lok::logged(&error)
            );
        }
    })
    .detach();
}

/// Current slide, copy, slides, links and slide ids.
type Copied = (usize, Doc, Vec<ShowSlide>, Vec<Vec<Link>>, Vec<u64>);

/// Saves `doc` as the show's copy and reads it.
fn copy(worker: &mut Worker, doc: &Doc, copy: &std::path::Path) -> io::Result<Copied> {
    let (current, ids) = (doc.sheets(worker)?.current, doc.slide_ids(worker)?);
    let url = ely_lok::file_url(copy);
    doc.save_as(worker, &url, "odp")?;
    let links = links::read(copy)?;
    let shown = worker.load(&url)?;
    let read = |worker: &mut Worker| -> io::Result<Vec<ShowSlide>> {
        worker.run(&shown, "view.theme", &[ely_lok::SCHEME])?;
        let slides = ely_lok::show::slide_show(&worker.values(&shown, ely_lok::show::SLIDE_SHOW)?)?;
        paired(&slides, &links)?;
        Ok(slides)
    };
    match read(worker) {
        Ok(slides) => Ok((current, shown, slides, links, ids)),
        Err(error) => {
            worker.close_doc(shown)?;
            Err(error)
        }
    }
}

/// Each shown slide must have its own links.
fn paired(slides: &[ShowSlide], links: &[Vec<Link>]) -> io::Result<()> {
    match slides.len() == links.len() {
        true => Ok(()),
        false => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("{} slides but links for {}", slides.len(), links.len()),
        )),
    }
}

/// macOS covers its menu bar and Dock by simple fullscreen.
const SIMPLE: bool = cfg!(target_os = "macos");

/// A show window's bounds: fullscreen, or macOS's simple kind.
fn bounds(area: Bounds<Pixels>) -> WindowBounds {
    match SIMPLE {
        true => WindowBounds::Windowed(area),
        false => WindowBounds::Fullscreen(area),
    }
}

fn options(display: &Rc<dyn PlatformDisplay>) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(bounds(display.bounds())),
        display_id: Some(display.id()),
        titlebar: None,
        focus: true,
        app_id: Some(AppId::Show.slug().into()),
        ..Default::default()
    }
}

/// Hides the menu bar and Dock over a macOS show.
fn cover(window: &mut Window) {
    if SIMPLE {
        window.toggle_simple_fullscreen();
    }
}

/// Logs whether a show window holds the keyboard.
fn log_keys<V: 'static>(view: &Entity<V>, name: &'static str, window: &mut Window, cx: &mut App) {
    view.update(cx, |_, cx| {
        cx.observe_window_activation(window, move |_, window, _| {
            let has = if window.is_window_active() {
                "has"
            } else {
                "lost"
            };
            log::info!("show: the {name} window {has} the keyboard");
        })
        .detach();
    });
}

/// Opens one show window, which joins `show` as it opens.
pub fn show_window(
    show: &Entity<Show>,
    display: &Rc<dyn PlatformDisplay>,
    presenter: bool,
    cx: &mut App,
) -> Task<Opened> {
    let options = options(display);
    let (built, joins, ends) = (show.clone(), show.clone(), show.downgrade());
    // An ended show closes a late window.
    let join = move |opened: Opened, cx: &mut App| {
        if let Ok(window) = opened {
            joins.update(cx, |show, cx| show.opened(window, cx));
        }
    };
    match presenter {
        true => {
            let start = move |cx: &mut App| {
                cx.open_window(options, |window, cx| {
                    ely_ui::scale_window(window, cx);
                    cover(window);
                    let view = cx.new(|cx| Presenter::new(built, cx));
                    end_with(ends, &view, window, cx);
                    window.focus(&view.read(cx).focus.clone(), cx);
                    log_keys(&view, "presenter", window, cx);
                    view
                })
            };
            let done = move |opened: Result<WindowHandle<Presenter>, Unopened>, cx: &mut App| {
                join(opened.map(AnyWindowHandle::from), cx)
            };
            ely_ui::opener::open(None, start, done, cx)
        }
        false => {
            let start = move |cx: &mut App| {
                cx.open_window(options, |window, cx| {
                    ely_ui::scale_window(window, cx);
                    cover(window);
                    let view = cx.new(|cx| Audience::new(built, cx));
                    end_with(ends, &view, window, cx);
                    window.focus(&view.read(cx).focus.clone(), cx);
                    log_keys(&view, "audience", window, cx);
                    view
                })
            };
            let done = move |opened: Result<WindowHandle<Audience>, Unopened>, cx: &mut App| {
                join(opened.map(AnyWindowHandle::from), cx)
            };
            ely_ui::opener::open(None, start, done, cx)
        }
    }
}

/// The show ends when the system closes `view`'s window.
fn end_with<V: 'static>(show: WeakEntity<Show>, view: &Entity<V>, window: &Window, cx: &mut App) {
    let handle = window.window_handle();
    cx.observe_release(view, move |_, cx| {
        if let Err(error) = show.update(cx, |show, cx| show.window_gone(handle, cx)) {
            log::info!("show: gone before its window: {error}");
        }
    })
    .detach();
}

impl Deck {
    /// Plays a copy from the first or shown slide.
    pub fn start_show(&mut self, here: bool, cx: &mut Context<Self>) {
        self.begin_show(here, false, cx)
    }

    /// Plays from the first slide with a presenter view.
    pub fn start_console(&mut self, cx: &mut Context<Self>) {
        self.begin_show(false, true, cx)
    }

    fn begin_show(&mut self, here: bool, console: bool, cx: &mut Context<Self>) {
        if self.show.is_some() || self.show_starting {
            log::info!("show: already playing or starting");
            let text = Deck::text(cx, "show.play.busy", &[]);
            return self.toast(text, Severity::Warning, cx);
        }
        let Some(id) = self.core.active() else {
            return;
        };
        self.show_starting = true;
        log::info!("show: starts, here {here}");
        if !self.settled(id, cx) {
            return self.when_settled(id, move |deck, _, cx| deck.read_show(id, here, console, cx));
        }
        self.read_show(id, here, console, cx);
    }

    fn read_show(&mut self, id: u64, here: bool, console: bool, cx: &mut Context<Self>) {
        let Some(tab) = self.tab(id) else {
            self.show_starting = false;
            return;
        };
        let path = tab.work.join(format!("show-{}.odp", self.shows));
        self.shows += 1;
        let into = path.clone();
        let worker = self.core.worker.clone();
        self.read_in(
            id,
            move |worker, doc| copy(worker, doc, &into),
            move |deck, read, window, cx| {
                deck.show_starting = false;
                let (current, doc, slides, links, ids) = match read {
                    Ok(read) => read,
                    Err(error) => return deck.engine_failed(&format!("the show: {error}"), cx),
                };
                let first = match here {
                    true => Some(current).filter(|at| *at < slides.len()),
                    false => slides.iter().position(|slide| !slide.hidden),
                };
                let Some(first) = first.filter(|_| deck.core.active() == Some(id)) else {
                    discard(worker, doc, path, cx);
                    if deck.core.active() != Some(id) {
                        log::info!("show: tab {id} is no longer shown");
                        let text = Deck::text(cx, "show.play.gone", &[]);
                        return deck.toast(text, Severity::Warning, cx);
                    }
                    let text = Deck::text(cx, "show.play.none", &[]);
                    return deck.toast(text, Severity::Warning, cx);
                };
                let starting = Starting {
                    tab: id,
                    slides: slides.into(),
                    links: links.into(),
                    first,
                    ids,
                    doc,
                    copy: path,
                    audience: super::screen::chosen(cx),
                    seen: super::screen::unplugs(cx),
                    presenter: console,
                };
                match console && cx.displays().len() > 1 {
                    false => deck.play_on_screen(starting, window, cx),
                    true => match deck.open_dialog(Dialog::Show(starting), cx) {
                        Ok(()) => deck.show_starting = true,
                        Err(refused) => match *refused {
                            Dialog::Show(refused) => discard(worker, refused.doc, refused.copy, cx),
                            _ => unreachable!("the show dialog comes back"),
                        },
                    },
                }
            },
            cx,
        );
    }

    /// Takes the window to the audience's screen, then plays.
    fn play_on_screen(&mut self, starting: Starting, window: &mut Window, cx: &mut Context<Self>) {
        if starting
            .audience
            .is_none_or(|display| !super::screen::live(display, starting.seen, cx))
        {
            return self.drop_start(starting, cx);
        }
        self.show_starting = true;
        // With a console, this window stays by it.
        let target = starting.audience.filter(|_| !starting.presenter);
        let moved = target.map(|display| ely_ui::move_to_display(window, display, cx));
        let worker = self.core.worker.clone();
        cx.spawn(async move |deck, cx| {
            if let Some(moved) = moved {
                moved.await;
            }
            // The source window may have closed while it moved.
            let mut waiting = Some(starting);
            let shown = ely_office::in_window(&deck, cx, |deck, _, cx| {
                if let Some(starting) = waiting.take() {
                    deck.open_show(starting, cx);
                }
            });
            if let (Err(error), Some(starting)) = (shown, waiting) {
                log::warn!("show: the window closed before the show: {error}");
                cx.update(|cx| discard(worker, starting.doc, starting.copy, cx));
            }
        })
        .detach();
    }

    /// Says the tab or screen is gone; drops the copy.
    fn drop_start(&mut self, starting: Starting, cx: &mut Context<Self>) {
        self.show_starting = false;
        log::warn!("show: the tab or screen {:?} is gone", starting.audience);
        let text = Deck::text(cx, "show.play.gone", &[]);
        self.toast(text, Severity::Warning, cx);
        discard(self.core.worker.clone(), starting.doc, starting.copy, cx);
    }

    fn open_show(&mut self, starting: Starting, cx: &mut Context<Self>) {
        let worker = self.core.worker.clone();
        let displays = super::screen::list(cx);
        let audience = (displays.iter())
            .find(|display| Some(display.id()) == starting.audience)
            .filter(|display| super::screen::same(display.id(), starting.seen, cx));
        let (Some(tab), Some(audience)) = (self.tab(starting.tab), audience) else {
            return self.drop_start(starting, cx);
        };
        let presenter = (displays.iter())
            .find(|display| display.id() != audience.id())
            .filter(|_| starting.presenter);
        let held = &tab.extra.scoreboards;
        let scores: Vec<_> = starting
            .ids
            .iter()
            .map(|slide| held.get(slide).cloned())
            .collect();
        let timers: Vec<_> = starting
            .ids
            .iter()
            .map(|slide| tab.extra.timers.get(slide).copied())
            .collect();
        let clocks = tab.extra.clocks.clone();
        let slide = crate::design::mm100(tab.extra.size);
        let slide = (slide.0 as f32, slide.1 as f32);
        let room = audience.bounds().size;
        let fitted = super::stage::fit(slide, (room.width, room.height));
        let width = (f32::from(fitted.0) * 2.0).min(WIDEST).round() as u32;
        let pixels = (width, (width as f32 * slide.1 / slide.0).round() as u32);
        let deck = cx.weak_entity();
        let played = (worker, starting.doc, starting.copy);
        let show = cx.new(|cx| {
            Show::new(
                deck,
                played,
                (
                    starting.slides.into_vec(),
                    starting.links.into_vec(),
                    starting.first,
                ),
                (slide, pixels),
                cx,
            )
        });
        // The audience window opens last, so it is in front.
        let screens = presenter
            .map(|d| (d, true))
            .into_iter()
            .chain([(audience, false)]);
        let openings: Vec<_> = screens
            .map(|(display, presenter)| show_window(&show, display, presenter, cx))
            .collect();
        cx.spawn(async move |deck, cx| {
            // Each window joined the show as it opened.
            let (mut opened, mut failed) = (0, None);
            for opening in openings {
                match opening.await {
                    Ok(_) => opened += 1,
                    Err(error) => failed = Some(error),
                }
            }
            // Read now: the show or deck may have gone meanwhile.
            let playing = show.clone();
            let shown = deck.update(cx, |deck, cx| {
                deck.show_starting = false;
                if show.read(cx).ended() {
                    return log::info!("show: ended while its windows opened");
                }
                if let Some(error) = failed {
                    show.update(cx, |show, cx| show.close(cx));
                    return match error {
                        Unopened::Closed => log::info!("show: a window closed as it opened"),
                        Unopened::Failed(error) => {
                            deck.engine_failed(&format!("the show window: {error}"), cx)
                        }
                    };
                }
                // A window may have closed since it opened.
                let open = (show.read(cx).windows.iter())
                    .filter(|window| cx.windows().contains(window))
                    .count();
                if open < opened {
                    show.update(cx, |show, cx| show.close(cx));
                    return log::info!("show: a window closed before the show began");
                }
                log::info!("show: {open} windows open");
                show.update(cx, |show, _| show.presenter = open > 1);
                show.update(cx, |show, cx| {
                    show.follow_scores(scores, super::scoreboard::ask_table, cx)
                });
                if let Some(clocks) = clocks {
                    show.update(cx, |show, cx| show.time_slides(timers, clocks, cx));
                }
                deck.show = Some(show);
                cx.notify();
            });
            if let Err(error) = shown {
                log::warn!("show: the deck closed while its show opened: {error}");
                cx.update(|cx| playing.update(cx, |show, cx| show.close(cx)));
            }
        })
        .detach();
    }

    /// Show `id` closed its windows.
    pub fn show_ended(&mut self, id: EntityId, cx: &mut Context<Self>) {
        if self
            .show
            .as_ref()
            .is_some_and(|show| show.entity_id() == id)
        {
            self.show = None;
            cx.notify();
        }
    }

    /// Picks screens before the show opens.
    pub fn show_dialog(&self, starting: &Starting, cx: &mut Context<Self>) -> AnyElement {
        let this = cx.entity();
        let label = |key: &str| Deck::text(cx, key, &[]);
        let screens: Vec<Choice> = (super::screen::list(cx).iter().enumerate())
            .map(|(at, display)| {
                Choice::new(
                    u64::from(display.id()).to_string(),
                    super::screen::name(at, display, cx),
                )
            })
            .collect();
        let (pick, flip) = (this.clone(), this.clone());
        let screen = Select::new("show-play-screen", screens)
            .label(label("show.play.audience"))
            .selected(
                starting
                    .audience
                    .map_or_else(String::new, |id| u64::from(id).to_string()),
            )
            .on_change(move |value, _, cx| {
                let Ok(id) = value.parse().map(DisplayId::new) else {
                    return log::error!("show: the screen list gave {value:?}, not a screen id");
                };
                let seen = super::screen::unplugs(cx);
                edit(&pick, cx, |dialog, _| {
                    if let Dialog::Show(starting) = dialog {
                        (starting.audience, starting.seen) = (Some(id), seen);
                    }
                })
            });
        let presenter = Switch::new("show-play-presenter", starting.presenter)
            .name(label("show.play.presenter"))
            .on_change(move |on, _, cx| {
                edit(&flip, cx, |dialog, _| {
                    if let Dialog::Show(starting) = dialog {
                        starting.presenter = on;
                    }
                })
            });
        let rows = DescriptionList::new()
            .item(label("show.play.audience"), screen)
            .item(label("show.play.presenter"), presenter);
        let closing = this.clone();
        let dismiss = move |_: &mut Window, cx: &mut App| {
            closing.update(cx, |deck, cx| {
                if let Some(Dialog::Show(starting)) = deck.dialog.take() {
                    deck.show_starting = false;
                    discard(deck.core.worker.clone(), starting.doc, starting.copy, cx);
                }
                cx.notify();
            })
        };
        let go = label("show.play.start");
        Card::new("show-play", label("show.play.title"), dismiss)
            .child(rows)
            .action(ely_office::cancel(cx))
            .action(move |_| {
                Button::new("show-play-go", go)
                    .variant(ButtonVariant::Primary)
                    .on_click(move |_, window, cx| {
                        this.update(cx, |deck, cx| {
                            if let Some(Dialog::Show(starting)) = deck.dialog.take() {
                                if let Some(display) = starting.audience {
                                    deck.remember_screen(display, starting.seen, cx);
                                }
                                deck.play_on_screen(starting, window, cx);
                            }
                        })
                    })
            })
            .into_any_element()
    }
}

#[cfg(test)]
mod tests;
