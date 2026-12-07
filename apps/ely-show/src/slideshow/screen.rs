//! The screen shows play on: picked once, remembered.

use std::collections::HashMap;
use std::io;
use std::rc::Rc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use ely_gpui_component::{
    buttons::ButtonVariant,
    menus::{DropdownMenu, Menu, MenuItem},
    primitives::Severity,
};
use ely_office::prelude::*;
use ely_platform::{AppId, settings::Store};
use gpui::{
    App, AppContext as _, BorrowAppContext as _, Context, DisplayEvent, DisplayId, Global,
    IntoElement, PlatformDisplay, SharedString, Window,
};

use crate::deck::Deck;

const KEY: &str = "show_screen";

/// The pick: this session's screen, and the stored one's id.
struct Remembered {
    picked: Option<DisplayId>,
    stored: Option<String>,
    /// The pick not yet on disk, by save number.
    unsaved: Option<(u64, String)>,
    /// Unplugs so far, and the last one of each id.
    unplugs: u64,
    gone: HashMap<DisplayId, u64>,
}

impl Global for Remembered {}

/// The newest save; an older one that runs late skips.
static NEWEST: AtomicU64 = AtomicU64::new(0);
static SAVING: Mutex<()> = Mutex::new(());

fn id_of(display: &Rc<dyn PlatformDisplay>) -> Option<String> {
    match display.uuid() {
        Ok(id) => Some(id.to_string()),
        Err(error) => {
            log::warn!(
                "show: screen {:?} has no id to remember: {error}",
                display.id()
            );
            None
        }
    }
}

/// Writes save `mine`; false when a newer one came.
fn write(mine: u64, uuid: &str) -> io::Result<bool> {
    let _saving = SAVING.lock().expect("the screen save lock");
    if NEWEST.load(Ordering::SeqCst) != mine {
        return Ok(false);
    }
    Store::app(AppId::Show)?.set(KEY, uuid.into())?;
    Ok(true)
}

/// Reads the stored pick once, at startup.
pub fn load(cx: &mut App) {
    let stored = match Store::app(AppId::Show).and_then(|store| store.read()) {
        Ok(fields) => fields
            .get(KEY)
            .and_then(|value| value.as_str())
            .map(String::from),
        Err(error) => {
            log::error!(
                "show: the chosen screen is unreadable: {}",
                ely_lok::logged(&error)
            );
            None
        }
    };
    cx.set_global(Remembered {
        picked: None,
        stored,
        unsaved: None,
        unplugs: 0,
        gone: HashMap::new(),
    });
    cx.observe_displays(|event, cx| {
        // Wayland may reuse a gone screen's number.
        if let DisplayEvent::Removed(id) = event {
            log::info!("show: screen {id:?} is unplugged");
            cx.update_global(|kept: &mut Remembered, _| {
                kept.unplugs += 1;
                kept.gone.insert(id, kept.unplugs);
                kept.picked.take_if(|picked| *picked == id);
            });
        }
        cx.refresh_windows();
    })
    .detach();
    // Quitting right after a pick still keeps it.
    cx.on_app_quit(|cx| {
        if let Some((mine, uuid)) = cx.global_mut::<Remembered>().unsaved.take()
            && let Err(error) = write(mine, &uuid)
        {
            log::error!(
                "show: the chosen screen was not saved at quit: {}",
                ely_lok::logged(&error)
            );
        }
        async {}
    })
    .detach();
}

/// Unplugs so far; a start notes it beside its screen.
pub fn unplugs(cx: &App) -> u64 {
    cx.global::<Remembered>().unplugs
}

/// Whether `display` is still the screen seen at `since`.
pub fn same(display: DisplayId, since: u64, cx: &App) -> bool {
    cx.global::<Remembered>()
        .gone
        .get(&display)
        .is_none_or(|at| *at <= since)
}

/// Whether `display` is plugged in and unchanged since `since`.
pub fn live(display: DisplayId, since: u64, cx: &App) -> bool {
    list(cx).iter().any(|screen| screen.id() == display) && same(display, since, cx)
}

/// The screens, numbered left to right, then down.
pub fn list(cx: &App) -> Vec<Rc<dyn PlatformDisplay>> {
    let mut screens = cx.displays();
    screens.sort_by(|a, b| {
        let (a, b) = (a.bounds().origin, b.bounds().origin);
        f32::from(a.x)
            .total_cmp(&f32::from(b.x))
            .then(f32::from(a.y).total_cmp(&f32::from(b.y)))
    });
    screens
}

/// This session's pick, the stored one, or a secondary.
fn pick_among(
    ids: &[(DisplayId, Option<String>)],
    picked: Option<DisplayId>,
    stored: Option<&str>,
    secondary: impl Fn(usize) -> bool,
) -> usize {
    let now = picked.and_then(|picked| ids.iter().position(|(id, _)| *id == picked));
    let kept = stored.and_then(|kept| {
        ids.iter()
            .position(|(_, uuid)| uuid.as_deref() == Some(kept))
    });
    now.or(kept)
        .or_else(|| (0..ids.len()).find(|at| secondary(*at)))
        .unwrap_or(0)
}

/// The chosen screen; None with no screens.
pub fn chosen(cx: &mut App) -> Option<DisplayId> {
    let kept = cx.global::<Remembered>();
    let (picked, stored) = (kept.picked, kept.stored.clone());
    let screens = list(cx);
    let primary = cx.primary_display().map(|display| display.id());
    let ids: Vec<_> = screens
        .iter()
        .map(|display| (display.id(), id_of(display)))
        .collect();
    let at = pick_among(&ids, picked, stored.as_deref(), |at| {
        primary.is_some_and(|primary| ids[at].0 != primary)
    });
    ids.get(at).map(|(id, _)| *id)
}

/// Keeps `display`; its pending save, if it has an id.
fn keep(display: DisplayId, cx: &mut App) -> Option<(u64, String)> {
    let uuid = list(cx)
        .iter()
        .find(|screen| screen.id() == display)
        .and_then(id_of);
    let save = uuid.map(|uuid| (NEWEST.fetch_add(1, Ordering::SeqCst) + 1, uuid));
    cx.update_global(|kept: &mut Remembered, _| {
        kept.picked = Some(display);
        if let Some((_, uuid)) = &save {
            kept.stored = Some(uuid.clone());
            kept.unsaved = save.clone();
        }
    });
    cx.refresh_windows();
    save
}

/// A screen's number and size, as listed.
pub fn name(at: usize, display: &Rc<dyn PlatformDisplay>, cx: &App) -> SharedString {
    let size = display.bounds().size;
    Deck::text(
        cx,
        "show.play.screen",
        &[
            ("number", &(at + 1).to_string()),
            ("width", &f32::from(size.width).round().to_string()),
            ("height", &f32::from(size.height).round().to_string()),
        ],
    )
}

/// The status bar's screen list; None with one screen.
pub fn picker(cx: &mut Context<Deck>) -> Option<impl IntoElement + use<>> {
    let screens = list(cx);
    if screens.len() < 2 {
        return None;
    }
    let current = chosen(cx)?;
    let deck = cx.entity();
    let menu = screens
        .iter()
        .enumerate()
        .fold(Menu::new(), |menu, (at, display)| {
            let (deck, id, seen) = (deck.clone(), display.id(), unplugs(cx));
            let item = MenuItem::radio(name(at, display, cx), id == current);
            menu.item(item.on_click(move |window, cx| {
                deck.update(cx, |deck, cx| deck.choose_screen(id, seen, window, cx))
            }))
        });
    let at = screens.iter().position(|display| display.id() == current)?;
    let label = name(at, &screens[at], cx);
    Some(DropdownMenu::new("show-screen", label, menu).variant(ButtonVariant::Ghost))
}

impl Deck {
    /// Keeps a live `display`; says when it is not saved.
    pub fn remember_screen(
        &mut self,
        display: DisplayId,
        since: u64,
        cx: &mut Context<Self>,
    ) -> bool {
        if !live(display, since, cx) {
            log::warn!("show: screen {display:?} was unplugged; not kept");
            return false;
        }
        let Some((mine, uuid)) = keep(display, cx) else {
            log::warn!("show: screen {display:?} is kept for this session only");
            let text = Deck::text(cx, "show.play.screen_session", &[]);
            self.toast(text, Severity::Info, cx);
            return true;
        };
        let written = cx.background_spawn(async move { write(mine, &uuid) });
        cx.spawn(async move |deck, cx| {
            let written = written.await;
            let shown = deck.update(cx, |deck, cx| match written {
                Ok(_) => {
                    cx.global_mut::<Remembered>()
                        .unsaved
                        .take_if(|(at, _)| *at == mine);
                }
                Err(error) => {
                    log::error!(
                        "show: the chosen screen was not saved: {}",
                        ely_lok::logged(&error)
                    );
                    // A newer pick has its own save to report.
                    if NEWEST.load(Ordering::SeqCst) != mine {
                        return;
                    }
                    let text = Deck::text(cx, "settings.unsaved", &[("error", &error.to_string())]);
                    deck.toast(text, Severity::Danger, cx);
                }
            });
            if let Err(error) = shown {
                log::warn!("show: the window closed before the screen save: {error}");
            }
        })
        .detach();
        true
    }

    /// Remembers `display` and takes this window there.
    pub fn choose_screen(
        &mut self,
        display: DisplayId,
        since: u64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.remember_screen(display, since, cx) {
            return;
        }
        ely_ui::move_to_display(window, display, cx).detach();
        cx.notify();
    }
}

/// Tests that write the saved screen take turns.
#[cfg(test)]
pub(crate) static DISK: Mutex<()> = Mutex::new(());

#[cfg(test)]
pub(crate) mod tests;
