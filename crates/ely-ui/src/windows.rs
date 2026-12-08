//! Later windows of one app (W.1b).

use ely_platform::AppId;
use gpui::{
    AnyWindowHandle, App, Entity, Global, Render, Task, Window, WindowBounds, point, px, size,
};

use crate::Root;
use crate::opener::{Opened, Unopened};

/// A later window's root, once its records are found.
pub type Build = Box<dyn FnOnce(&mut Window, &mut App) -> Entity<Root>>;

/// Finds the app's records; `fresh` asks for a blank document.
pub type More = fn(&mut App, bool) -> std::io::Result<Build>;

/// The app opens more windows, built so.
struct Windows(AppId, More);

impl Global for Windows {}

/// How far a new window sits from the front one.
const STEP: f32 = 32.0;

/// The app opens more windows; New Window opens one.
pub(crate) fn allow(app: AppId, more: More, cx: &mut App) {
    cx.set_global(Windows(app, more));
    cx.on_action(|_: &crate::commands::NewWindow, cx| {
        // The asking window is busy until its action ends.
        cx.defer(|cx| open(true, |_, _| {}, cx).detach());
    });
}

/// Whether this app opens more than one window.
pub fn allowed(cx: &App) -> bool {
    cx.has_global::<Windows>()
}

/// Opens another window, offset from the front one; `then` gets it.
pub fn open(
    fresh: bool,
    then: impl FnOnce(Opened, &mut App) + 'static,
    cx: &mut App,
) -> Task<Opened> {
    let started = start(fresh, cx);
    let (app, start) = match started {
        Ok(started) => started,
        Err(error) => {
            log::error!("ui: a new window did not open: {error:#}");
            let unopened = Unopened::Failed(format!("{error:#}").into());
            let told = unopened.clone();
            // The asker may be mid-update; it hears next.
            cx.defer(move |cx| then(Err(told), cx));
            return Task::ready(Err(unopened));
        }
    };
    let then = move |opened: Result<gpui::WindowHandle<Root>, Unopened>, cx: &mut App| {
        if opened.is_ok() {
            log::info!("{}: another window opened", app.slug());
        }
        then(opened.map(AnyWindowHandle::from), cx)
    };
    crate::tray::open(app, None, start, then, cx)
}

type Start = Box<dyn FnOnce(&mut App) -> Task<anyhow::Result<gpui::WindowHandle<Root>>>>;

/// The new window's place and root, before it opens.
fn start(fresh: bool, cx: &mut App) -> anyhow::Result<(AppId, Start)> {
    let Some(&Windows(app, more)) = cx.try_global::<Windows>() else {
        anyhow::bail!("this app opens one window");
    };
    let mut options = crate::run::window_options(app, size(px(1100.0), px(720.0)), cx);
    if let Some(front) = crate::tray::main(cx) {
        let mut bounds = front
            .update(cx, |_, window, _| window.window_bounds())?
            .get_bounds();
        bounds.origin += point(px(STEP), px(STEP));
        options.window_bounds = Some(WindowBounds::Windowed(bounds));
    }
    let build = more(cx, fresh)?;
    let start: Start = Box::new(move |cx| {
        cx.open_window(options, move |window, cx| {
            crate::theme::follow_system(window);
            let root = build(window, cx);
            follow(&root, window, cx);
            root
        })
    });
    Ok((app, start))
}

/// The window that takes the keys becomes the front one.
pub(crate) fn follow<V: Render>(root: &Entity<V>, window: &mut Window, cx: &mut App) {
    root.update(cx, |_, cx| {
        cx.observe_window_activation(window, |_, window, cx| {
            if window.is_window_active() {
                crate::tray::raised(window.window_handle(), cx);
            }
        })
        .detach();
    });
}

/// Lets apps' tests open more windows without `run`.
#[cfg(any(test, feature = "test-support"))]
pub fn allow_for_tests(app: AppId, more: More, cx: &mut App) {
    allow(app, more, cx);
}

#[cfg(test)]
mod tests;
