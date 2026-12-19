use std::time::Duration;

use ely_gpui_component::Assets;
use ely_gpui_component::theme::ActiveTheme;
use ely_platform::{AppId, env, graphics, instance::Start, logging, startup};
use gpui::{
    AnyWindowHandle, App, Bounds, Entity, Render, Task, TitlebarOptions, Window, WindowBounds,
    WindowDecorations, WindowHandle, WindowOptions, px, size,
};

use crate::opener::{Opened, Unopened};
use crate::theme;

/// Builds an app with no window, into its tray.
type TrayStart = Box<dyn FnOnce(AppId, &mut App)>;

/// Starts `app`; `more` builds later windows, if any.
pub fn run<V: Render>(
    app: AppId,
    early: fn(AppId, &[std::path::PathBuf]),
    root: impl FnOnce(AppId, &mut Window, &mut App) -> Entity<V> + 'static,
    more: Option<crate::windows::More>,
) {
    start(app, early, root, more, None)
}

/// Like `run`; a login start (`--tray`) builds no window.
pub fn run_with_tray<V: Render>(
    app: AppId,
    early: fn(AppId, &[std::path::PathBuf]),
    root: impl FnOnce(AppId, &mut Window, &mut App) -> Entity<V> + 'static,
    tray: impl FnOnce(AppId, &mut App) + 'static,
) {
    start(app, early, root, None, Some(Box::new(tray)))
}

fn start<V: Render>(
    app: AppId,
    early: fn(AppId, &[std::path::PathBuf]),
    root: impl FnOnce(AppId, &mut Window, &mut App) -> Entity<V> + 'static,
    more: Option<crate::windows::More>,
    tray: Option<TrayStart>,
) {
    // The AppImage named no app.
    if env::value("ELY_PICK").is_some() {
        return crate::pick::run(app);
    }
    let mut launch = crate::opening::launch_args().unwrap_or_else(|error| {
        // No log of its own yet; the app's takes it.
        if logging::join(app).is_ok() {
            let elevated = ely_platform::user::elevated().map_err(|error| error.kind());
            let count = std::env::args_os().count().saturating_sub(1);
            log::error!("run: a launch argument has no place ({:?}), {count} arguments, elevated {elevated:?}", error.kind());
        }
        // The dialog shows the argument; the log keeps its kind.
        let logged = format!("a launch argument has no place ({:?})", error.kind());
        startup::fail_shown(app, &logged, &format!("a launch argument has no place: {error}"))
    });
    // Apps without a tray start open as usual.
    let unasked = launch.tray && tray.is_none();
    launch.tray &= tray.is_some();
    let tray = tray.filter(|_| launch.tray);
    let set_aside = more.is_none() && crate::opening::one_window(&mut launch);
    // Before any lock is taken in the old folder.
    let (moved, admitted) = ely_platform::folder::at_start().unwrap_or_else(|error| {
        startup::fail(app, &format!("the data folder is not ready: {error}"))
    });
    // Before the log: a second copy must not trim it.
    let door = match ely_platform::instance::hold(app, &launch) {
        Ok(Start::First(door)) => door,
        Ok(Start::Handed) => std::process::exit(0),
        Err(error) => startup::fail(app, &format!("{error}")),
    };
    // Later starts wait until this lock is held.
    drop(admitted);
    if let Err(error) = logging::init(app) {
        startup::fail(app, &format!("logging did not start: {error:#}"));
    }
    moved.log();
    if unasked {
        log::info!("run: {} has no tray start, so it opens", app.name());
    }
    if set_aside {
        log::info!(
            "run: {} opens one window; {} is set aside",
            app.name(),
            crate::opening::NEW_WINDOW
        );
    }
    startup::launched();
    // Paged apps draw files late; the scene waits for them.
    if !launch.files.is_empty() && crate::opening::paged(app) {
        startup::await_document();
    }
    if let Err(error) = graphics::check() {
        startup::fail(app, &format!("{error:#}"));
    }
    startup::guard(app);
    startup::no_window_restore();
    early(app, &launch.files);
    let smoke = match tray {
        // A tray start draws nothing to smoke-test.
        Some(_) => Smoke::Off,
        None => Smoke::from_env(),
    };
    // Nothing would draw, so nothing would quit.
    if smoke == Smoke::Document && !startup::awaiting() {
        startup::fail(app, "ELY_SMOKE=document needs a launch file in a paged app");
    }
    #[allow(clippy::disallowed_methods)] // the one start
    let application = gpui_platform::application().with_assets(Assets);
    let handed =
        crate::opening::listen(app, &application, launch.files, door).unwrap_or_else(|error| {
            startup::fail(
                app,
                &format!("the door for other copies did not open: {error}"),
            )
        });
    // The Dock icon brings back a window the tray kept.
    application.on_reopen(|cx| crate::tray::show_main(cx).detach());
    application.run(move |cx: &mut App| {
        let hands = crate::opening::keep(handed, cx);
        open(app, (smoke, tray), (root, more), hands, cx)
    });
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Smoke {
    Off,
    Once,
    Hold,
    /// Quits once the launch document has drawn.
    Document,
}

impl Smoke {
    fn from_env() -> Self {
        Self::from_value(env::value("ELY_SMOKE").as_deref())
    }

    fn from_value(value: Option<&str>) -> Self {
        match value {
            None => Smoke::Off,
            Some("1") => Smoke::Once,
            Some("hold") => Smoke::Hold,
            Some("document") => Smoke::Document,
            Some(other) => {
                log::warn!("run: ELY_SMOKE={other} is not 1, hold or document, ignored");
                Smoke::Off
            }
        }
    }
}

fn open<V: Render>(
    app: AppId,
    (smoke, tray): (Smoke, Option<TrayStart>),
    (root, more): (
        impl FnOnce(AppId, &mut Window, &mut App) -> Entity<V> + 'static,
        Option<crate::windows::More>,
    ),
    hands: crate::opening::Hands,
    cx: &mut App,
) {
    // Names the app's system notifications.
    cx.set_app_identity(&format!("ElyOffice.{}", app.name()), app.name());
    if let Err(error) = ely_gpui_component::init(cx) {
        startup::fail(app, &format!("the components did not start: {error:#}"));
    }
    crate::settings::install(app, cx);
    // Clears asked for last time; nothing opens what stays.
    if let Err(error) = ely_platform::storage::clear_marked(app) {
        startup::fail(
            app,
            &format!(
                "the data you asked to clear could not be deleted, so it is not opened; the next start tries again: {error}"
            ),
        );
    }
    theme::install(cx);
    crate::i18n::install(cx);
    crate::updates::install(app, cx);
    cx.on_action(|_: &crate::commands::CheckForUpdates, cx| crate::updates::check_now(cx));
    crate::commands::bind_keys(cx);
    crate::commands::bind_quit(cx);
    crate::commands::bind_theme(cx);
    cx.on_action(move |_: &crate::commands::OpenSettings, cx| crate::settings::open(app, cx));
    if let Some(more) = more {
        crate::windows::allow(app, more, cx);
    }
    crate::shell::want_scene();
    let shown = (smoke == Smoke::Document).then(|| {
        let (sent, got) = futures::channel::oneshot::channel();
        startup::when_document_shown(move |why| {
            if sent.send(why.to_string()).is_err() {
                log::warn!("run: the document showed after the smoke run ended");
            }
        });
        got
    });
    // Listens before the window: none closes unheard.
    crate::draining::quit_with_last_window(cx);
    if let Some(tray) = tray {
        crate::opening::home(app, hands, cx);
        return into_tray(app, tray, cx);
    }
    let started = move |opened: Result<AnyWindowHandle, Unopened>, cx: &mut App| {
        crate::opening::home(app, hands, cx);
        match opened {
            Ok(main) => {
                if let Some(shown) = shown {
                    quit_when_shown(app, main, shown, cx);
                }
                if smoke == Smoke::Off {
                    cx.activate(true);
                }
                log::info!("{} window open", app.name());
            }
            Err(Unopened::Failed(error)) => {
                startup::fail(app, &format!("the window did not open: {error}"))
            }
            Err(Unopened::Closed) => log::info!("run: the window closed as it opened"),
        }
        // Benchmarks only: idle apps do nothing (PERF-02).
        if ely_platform::env::flag("ELY_STALLS") == Some(true) {
            crate::stalls::watch(cx);
        }
        if ely_platform::env::flag("ELY_FRAMES") == Some(true) {
            crate::frames::watch(cx);
        }
    };
    main_window(app, smoke, root, started, cx).detach();
}

/// A login start: no window, only the tray.
fn into_tray(app: AppId, tray: TrayStart, cx: &mut App) {
    tray(app, cx);
    // No frame comes to mark the start.
    startup::started();
    if !crate::tray::kept(cx) {
        log::warn!("run: {} has no tray, so its login start ends", app.name());
        return crate::draining::quit_now(cx);
    }
    log::info!("run: {} started at login, in the tray", app.name());
}

/// Quits after the frame that showed the document.
fn quit_when_shown(
    app: AppId,
    main: AnyWindowHandle,
    shown: futures::channel::oneshot::Receiver<String>,
    cx: &mut App,
) {
    cx.spawn(async move |cx| {
        let Ok(why) = shown.await else {
            return log::warn!("run: the smoke run heard no document");
        };
        let updated = main.update(cx, |_, window, _| {
            window.on_next_frame(move |_, cx| {
                println!("document {}: {why}", app.name());
                crate::draining::quit_now(cx);
            });
            window.refresh();
        });
        if let Err(error) = updated {
            log::error!("run: the smoke run lost its window: {error:#}");
        }
    })
    .detach();
}

/// Opens the main window where it last was.
pub(crate) fn main_window<V: Render>(
    app: AppId,
    smoke: Smoke,
    root: impl FnOnce(AppId, &mut Window, &mut App) -> Entity<V> + 'static,
    then: impl FnOnce(Result<AnyWindowHandle, Unopened>, &mut App) + 'static,
    cx: &mut App,
) -> Task<Opened> {
    let mut options = WindowOptions {
        focus: smoke == Smoke::Off,
        inactive_frame_interval: (smoke != Smoke::Hold).then_some(Duration::from_millis(250)),
        ..window_options(app, size(px(1100.0), px(720.0)), cx)
    };
    if let Some(bounds) = crate::settings::restored_frame(app, cx) {
        options.window_bounds = Some(bounds);
    }
    // Windows' launcher stays up; the window draws cloaked.
    let hidden = cfg!(windows) && startup::awaiting() && env::value("ELY_SPLASH").is_some();
    options.show = !hidden;
    let start = move |cx: &mut App| {
        cx.open_window(options, move |window, cx| {
            // The platform shows the window before its root exists.
            log::info!("ui: window shown");
            #[cfg(windows)]
            if hidden {
                crate::shell::cloak(window, true);
                window.activate_window();
                longest(window, cx);
            }
            window.on_next_frame(move |window, cx| {
                // Runs before the next draw: after the first present.
                window.on_next_frame(move |_, _| {
                    log::info!("ui: first frame presented");
                });
                startup::started();
                // The scene may leave now.
                window.refresh();
                if smoke == Smoke::Once {
                    println!("ready {}", app.name());
                    crate::draining::quit_now(cx);
                }
            });
            theme::follow_system(window, cx);
            theme::follow_renderer(window, cx);
            crate::settings::follow_frame(app, window, cx);
            let root = root(app, window, cx);
            crate::windows::follow(&root, window, cx);
            log::info!("ui: root built");
            root
        })
    };
    let then = move |opened: Result<WindowHandle<V>, Unopened>, cx: &mut App| {
        then(opened.map(AnyWindowHandle::from), cx)
    };
    crate::tray::open(app, Some(crate::tray::MAIN), start, then, cx)
}

/// The launcher's longest stay; then the window shows the scene.
#[cfg(windows)]
fn longest(window: &mut Window, cx: &mut App) {
    let wait =
        Duration::from_millis(ely_start::scene::LONGEST.saturating_sub(startup::since_start()));
    window
        .spawn(cx, async move |cx| {
            cx.background_executor().timer(wait).await;
            if startup::awaiting() {
                log::info!("startup: the document is slow, so the window shows");
                cx.update(|window, _| {
                    crate::shell::reveal(window);
                    window.refresh();
                })
                .ok();
            }
        })
        .detach();
}

/// A window of `app`, `size` large, with Ely's title bar.
pub fn window_options(app: AppId, size: gpui::Size<gpui::Pixels>, cx: &App) -> WindowOptions {
    let size = scaled_window_size(
        size,
        theme::text_scale(cx),
        cx.primary_display().map(|display| display.bounds().size),
    );
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, size, cx))),
        titlebar: Some(TitlebarOptions {
            title: Some(app.name().into()),
            appears_transparent: true,
            // AppKit answers on the main thread; tests run off it.
            traffic_light_position: (!cx.is_test()).then(|| cx.theme().traffic_light_origin()),
        }),
        window_decorations: Some(WindowDecorations::Client),
        window_min_size: Some(gpui::size(px(640.0), px(420.0))),
        app_id: Some(app.slug().into()),
        inactive_frame_interval: Some(Duration::from_millis(250)),
        ..Default::default()
    }
}

/// Scales `size` up with `scale`, capped by `display`.
fn scaled_window_size(
    size: gpui::Size<gpui::Pixels>,
    scale: f32,
    display: Option<gpui::Size<gpui::Pixels>>,
) -> gpui::Size<gpui::Pixels> {
    if scale <= 1.0 {
        return size;
    }
    let scaled = gpui::size(size.width * scale, size.height * scale);
    match display {
        Some(limit) => gpui::size(
            scaled
                .width
                .min(limit.width)
                .max(size.width.min(limit.width)),
            scaled
                .height
                .min(limit.height)
                .max(size.height.min(limit.height)),
        ),
        None => scaled,
    }
}

#[cfg(test)]
mod tests {
    use gpui::{px, size};

    use super::{Smoke, scaled_window_size};

    #[test]
    fn only_one_hold_and_document_start_a_smoke_run() {
        assert!(Smoke::from_value(Some("1")) == Smoke::Once);
        assert!(Smoke::from_value(Some("hold")) == Smoke::Hold);
        assert!(Smoke::from_value(Some("document")) == Smoke::Document);
        for other in [None, Some("0"), Some(""), Some("true")] {
            assert!(Smoke::from_value(other) == Smoke::Off, "{other:?}");
        }
    }

    #[test]
    fn window_size_scales_up_and_stays_within_the_display() {
        let base = size(px(720.0), px(520.0));
        assert_eq!(scaled_window_size(base, 1.0, None), base);
        assert_eq!(scaled_window_size(base, 0.8, None), base);
        assert_eq!(
            scaled_window_size(base, 1.5, Some(size(px(2752.0), px(1152.0)))),
            size(px(1080.0), px(780.0))
        );
        assert_eq!(
            scaled_window_size(
                size(px(1100.0), px(720.0)),
                2.0,
                Some(size(px(1920.0), px(1080.0)))
            ),
            size(px(1920.0), px(1080.0))
        );
    }
}
