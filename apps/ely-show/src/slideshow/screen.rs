//! The screen shows play on: picked once, remembered.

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
use gpui::{App, AppContext as _, BorrowAppContext as _, Context, DisplayId, Global, IntoElement, PlatformDisplay, SharedString, Window};

use crate::deck::Deck;

const KEY: &str = "show_screen";

/// The pick: this session's screen, and the stored one's id.
struct Remembered {
    picked: Option<DisplayId>,
    stored: Option<String>,
}

impl Global for Remembered {}

/// The newest save; an older one that runs late skips.
static NEWEST: AtomicU64 = AtomicU64::new(0);
static SAVING: Mutex<()> = Mutex::new(());

fn id_of(display: &Rc<dyn PlatformDisplay>) -> Option<String> {
    match display.uuid() {
        Ok(id) => Some(id.to_string()),
        Err(error) => {
            log::warn!("show: screen {:?} has no id to remember: {error}", display.id());
            None
        }
    }
}

/// Reads the stored pick once, at startup.
pub fn load(cx: &mut App) {
    let stored = match Store::app(AppId::Show).and_then(|store| store.read()) {
        Ok(fields) => fields.get(KEY).and_then(|value| value.as_str()).map(String::from),
        Err(error) => {
            log::error!("show: the chosen screen is unreadable: {error}");
            None
        }
    };
    cx.set_global(Remembered { picked: None, stored });
    // A screen plugged in or out changes every status bar.
    cx.observe_displays(|_, cx| cx.refresh_windows()).detach();
}

/// The screens, numbered left to right, then down.
pub fn list(cx: &App) -> Vec<Rc<dyn PlatformDisplay>> {
    let mut screens = cx.displays();
    screens.sort_by(|a, b| {
        let (a, b) = (a.bounds().origin, b.bounds().origin);
        f32::from(a.x).total_cmp(&f32::from(b.x)).then(f32::from(a.y).total_cmp(&f32::from(b.y)))
    });
    screens
}

/// This session's pick, the stored one, or a secondary.
fn pick_among(ids: &[(DisplayId, Option<String>)], picked: Option<DisplayId>, stored: Option<&str>, secondary: impl Fn(usize) -> bool) -> usize {
    let now = picked.and_then(|picked| ids.iter().position(|(id, _)| *id == picked));
    let kept = stored.and_then(|kept| ids.iter().position(|(_, uuid)| uuid.as_deref() == Some(kept)));
    now.or(kept).or_else(|| (0..ids.len()).find(|at| secondary(*at))).unwrap_or(0)
}

/// The chosen screen; None with no screens.
pub fn chosen(cx: &mut App) -> Option<DisplayId> {
    let kept = cx.global::<Remembered>();
    let (picked, stored) = (kept.picked, kept.stored.clone());
    let screens = list(cx);
    let primary = cx.primary_display().map(|display| display.id());
    let ids: Vec<_> = screens.iter().map(|display| (display.id(), id_of(display))).collect();
    let at = pick_among(&ids, picked, stored.as_deref(), |at| primary.is_some_and(|primary| ids[at].0 != primary));
    ids.get(at).map(|(id, _)| *id)
}

/// Keeps `display` now, and later if it has an id.
pub fn remember(display: DisplayId, cx: &mut App) -> bool {
    let uuid = list(cx).iter().find(|screen| screen.id() == display).and_then(id_of);
    cx.update_global(|kept: &mut Remembered, _| {
        kept.picked = Some(display);
        if uuid.is_some() {
            kept.stored = uuid.clone();
        }
    });
    cx.refresh_windows();
    let Some(uuid) = uuid else {
        log::warn!("show: screen {display:?} is kept for this session only");
        return false;
    };
    let mine = NEWEST.fetch_add(1, Ordering::SeqCst) + 1;
    cx.background_spawn(async move {
        let _saving = SAVING.lock().expect("the screen save lock");
        if NEWEST.load(Ordering::SeqCst) != mine {
            return;
        }
        if let Err(error) = Store::app(AppId::Show).and_then(|store| store.set(KEY, uuid.into())) {
            log::error!("show: the chosen screen was not saved: {error}");
        }
    })
    .detach();
    true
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
    let menu = screens.iter().enumerate().fold(Menu::new(), |menu, (at, display)| {
        let (deck, id) = (deck.clone(), display.id());
        let item = MenuItem::radio(name(at, display, cx), id == current);
        menu.item(item.on_click(move |window, cx| deck.update(cx, |deck, cx| deck.choose_screen(id, window, cx))))
    });
    let at = screens.iter().position(|display| display.id() == current)?;
    let label = name(at, &screens[at], cx);
    Some(DropdownMenu::new("show-screen", label, menu).variant(ButtonVariant::Ghost))
}

impl Deck {
    /// Says a screen with no id is not saved.
    pub fn remembered_for_now(&self, kept: bool, cx: &mut App) {
        if !kept {
            let text = Deck::text(cx, "show.play.screen_session", &[]);
            self.toast(text, Severity::Info, cx);
        }
    }

    /// Remembers `display` and takes this window there.
    pub fn choose_screen(&mut self, display: DisplayId, window: &mut Window, cx: &mut Context<Self>) {
        let kept = remember(display, cx);
        self.remembered_for_now(kept, cx);
        ely_ui::move_to_display(window, display, cx).detach();
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::Cell, rc::Rc};

    use ely_platform::{AppId, settings::Store};
    use gpui::{Context, DisplayId, IntoElement, Render, TestAppContext, Window};

    use super::pick_among;

    /// Counts its frames.
    struct Drawn(Rc<Cell<usize>>);

    impl Render for Drawn {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            self.0.set(self.0.get() + 1);
            gpui::div()
        }
    }

    #[test]
    fn the_saved_screen_holds_from_the_start_and_every_window_follows() {
        ely_platform::test_root();
        let mut cx = TestAppContext::single();
        let (first, second) = (DisplayId::new(1), DisplayId::new(2));
        cx.simulate_display_added(second, None);
        let uuid = cx.update(|cx| super::list(cx).iter().find(|screen| screen.id() == second).and_then(super::id_of));
        let saved = Store::app(AppId::Show).and_then(|store| store.set(super::KEY, uuid.expect("a test screen's id").into()));
        saved.expect("an earlier run saved the second screen");
        cx.update(super::load);
        assert_eq!(cx.update(super::chosen), Some(second), "F5 at once plays on the saved screen");
        let drawn = Rc::new(Cell::new(0));
        let count = drawn.clone();
        cx.add_window(move |_, _| Drawn(count));
        cx.run_until_parked();
        let before = drawn.get();
        assert!(cx.update(|cx| super::remember(first, cx)), "a screen with an id is saved");
        cx.run_until_parked();
        assert!(drawn.get() > before, "a pick redraws every window");
        let before = drawn.get();
        cx.simulate_display_removed(first);
        cx.run_until_parked();
        assert!(drawn.get() > before, "an unplug redraws every window");
        assert_eq!(cx.update(super::chosen), Some(second), "the picked screen is gone: the other one plays");
    }

    #[test]
    fn this_session_s_pick_then_the_stored_one_then_a_secondary_one() {
        let ids: Vec<_> = (1..=3).map(|n| (DisplayId::new(n), Some(format!("u{n}")))).collect();
        let secondary = |at| at != 1;
        assert_eq!(pick_among(&ids, None, Some("u2"), secondary), 1, "stored, even if primary");
        assert_eq!(pick_among(&ids, Some(DisplayId::new(3)), Some("u2"), secondary), 2, "this session's pick first");
        assert_eq!(pick_among(&ids, None, None, |at| at != 0), 1, "first time: a secondary one");
        assert_eq!(pick_among(&ids, Some(DisplayId::new(9)), Some("gone"), secondary), 0, "unplugged: a secondary one");
        let unnamed = [(DisplayId::new(1), None), (DisplayId::new(2), None)];
        assert_eq!(pick_among(&unnamed, Some(DisplayId::new(2)), None, |_| true), 1, "a screen without an id is kept this session");
    }
}
