//! The shared settings: read at start, followed while running (§18.1).

use std::{
    collections::BTreeMap,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::Duration,
};

use ely_platform::settings::{Shared, Store};
use futures::{StreamExt, channel::mpsc};
use gpui::{App, AsyncApp, Global, SharedString};
use notify::{RecursiveMode, Watcher as _};
use serde_json::Value;

pub mod app_theme;
mod diagnostics;
mod folder;
pub mod fonts;
mod frame;
pub mod highlight;
pub mod panels;
mod picks;
pub(crate) mod said;
mod storage;
pub mod switches;
#[cfg(test)]
mod tests;
pub(crate) mod theme_ui;
pub mod tint;
mod window;
mod writes;

pub use frame::{follow as follow_frame, restore as restored_frame};
pub use storage::{AppStorage, Drawn, add_rows as add_storage_rows};
pub use window::open;

const SETTLE: Duration = Duration::from_millis(150);

/// Tests touching the shared settings file take turns.
#[cfg(test)]
pub(crate) static SHARED_FILE: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Rereads asked, and the newest one taken.
#[derive(Default)]
struct Rereads {
    asked: u64,
    taken: u64,
}

impl Global for Rereads {}

/// A number for a reread begun now.
fn ask(cx: &mut App) -> u64 {
    let rereads = cx.default_global::<Rereads>();
    rereads.asked += 1;
    rereads.asked
}

/// The settings in force, why reading failed, why saving failed.
pub struct Current {
    pub shared: Shared,
    pub error: Option<SharedString>,
    /// Each save kind's last failure, cleared by its success.
    pub unsaved: BTreeMap<&'static str, SharedString>,
    /// Why each kind of app setting was unreadable.
    pub app_error: BTreeMap<&'static str, SharedString>,
}

impl Global for Current {}

/// An app's own rows on the documents page.
pub struct DocumentRows(pub Drawn<Vec<gpui::AnyElement>>);

impl Global for DocumentRows {}

/// The app's rows join every settings window's documents page.
pub fn add_document_rows(rows: Drawn<Vec<gpui::AnyElement>>, cx: &mut App) {
    cx.set_global(DocumentRows(rows));
}

/// ElyMail's own rows on the mail page.
pub struct MailRows(pub Drawn<Vec<gpui::AnyElement>>);

impl Global for MailRows {}

/// The app's rows join every settings window's mail page.
pub fn add_mail_rows(rows: Drawn<Vec<gpui::AnyElement>>, cx: &mut App) {
    cx.set_global(MailRows(rows));
}

/// The settings every app follows.
pub fn current(cx: &App) -> &Shared {
    &cx.global::<Current>().shared
}

/// Defaults in force without reading the file, for tests.
#[cfg(any(test, feature = "test-support"))]
pub fn install_defaults(cx: &mut App) {
    cx.set_global(Current {
        shared: Shared::default(),
        error: None,
        unsaved: BTreeMap::new(),
        app_error: BTreeMap::new(),
    });
    writes::install(cx);
    app_theme::install_defaults(cx);
    panels::install_defaults(cx);
    switches::install_defaults(cx);
    tint::install_defaults(cx);
    highlight::install_defaults(cx);
    // The theme menu reads it, as after `theme::install`.
    crate::theme::applied(cx);
}

/// Reads the shared file and follows later writes to it.
pub fn install(app: ely_platform::AppId, cx: &mut App) {
    // Watched first: a write between read and watch is seen.
    let followed = follow(cx);
    let (shared, error) = read();
    cx.set_global(Current {
        shared,
        error,
        unsaved: BTreeMap::new(),
        app_error: BTreeMap::new(),
    });
    writes::install(cx);
    app_theme::install(app, cx);
    panels::install(app, cx);
    switches::install(app, cx);
    tint::install(app, cx);
    highlight::install(app, cx);
    if let Err(error) = followed {
        log::error!("settings: changes from other apps are not followed: {error}");
    }
}

/// The file's settings; defaults with the reason when unreadable.
fn read() -> (Shared, Option<SharedString>) {
    match Shared::load() {
        Ok(shared) => (shared, None),
        Err(error) => {
            log::error!("settings: unreadable, defaults in force: {error}");
            (Shared::default(), Some(error.to_string().into()))
        }
    }
}

fn follow(cx: &mut App) -> std::io::Result<()> {
    let path = Store::shared()?.path().to_path_buf();
    let dir = path.parent().expect("the settings folder").to_path_buf();
    std::fs::create_dir_all(&dir)?;
    let (sender, mut changes) = mpsc::unbounded();
    let mut watcher =
        notify::recommended_watcher(move |event: notify::Result<notify::Event>| match event {
            // Reads, ours included, are no change.
            Ok(event) if crate::watching::only_read(&event.kind) => {}
            Ok(event)
                if event
                    .paths
                    .iter()
                    .any(|changed| changed.file_name() == path.file_name()) =>
            {
                let _ = sender.unbounded_send(());
            }
            Ok(_) => {}
            Err(error) => log::warn!("settings: watching failed: {error}"),
        })
        .map_err(std::io::Error::other)?;
    watcher
        .watch(&dir, RecursiveMode::NonRecursive)
        .map_err(std::io::Error::other)?;
    cx.spawn(async move |cx: &mut AsyncApp| {
        let _watcher = watcher;
        while changes.next().await.is_some() {
            cx.background_executor().timer(SETTLE).await;
            while changes.try_recv().is_ok() {}
            cx.update(reread).await;
        }
    })
    .detach();
    Ok(())
}

/// Takes reread `asked`, unless a newer one was taken.
fn changed(asked: u64, (shared, error): (Shared, Option<SharedString>), cx: &mut App) {
    let rereads = cx.default_global::<Rereads>();
    // A read begun later saw every write before it.
    if asked <= rereads.taken {
        return log::info!("settings: an older reread is dropped");
    }
    rereads.taken = asked;
    let current = cx.global::<Current>();
    if current.shared == shared && current.error == error {
        return;
    }
    log::info!("settings: changed on disk");
    let (unsaved, app_error) = (current.unsaved.clone(), current.app_error.clone());
    cx.set_global(Current {
        shared,
        error,
        unsaved,
        app_error,
    });
    crate::theme::settings_changed(cx);
    cx.refresh_windows();
}

/// Save kinds, each with its own failure; shared keys too.
pub(crate) const APP_THEME_KEY: &str = "app_theme";
pub(crate) const PANELS: &str = "panels";
pub(crate) const WINDOW: &str = "window";

/// Records and shows how `kind`'s last save went.
pub(crate) fn unsaved(kind: &'static str, failed: Option<SharedString>, cx: &mut App) {
    let current = cx.global_mut::<Current>();
    match failed {
        Some(error) => {
            current.unsaved.insert(kind, error);
        }
        // A good write also mends what could not be read.
        None => {
            current.unsaved.remove(kind);
            current.app_error.remove(kind);
        }
    }
    cx.refresh_windows();
}

/// Writes one shared field in the background; others stay.
pub fn set(key: &'static str, value: Value, cx: &mut App) {
    saved(key, value, None, cx).detach();
}

/// Reads the file again, in the queue, as asked now.
fn reread(cx: &mut App) -> gpui::Task<()> {
    let asked = ask(cx);
    let sample = writes::in_turn(read, cx);
    cx.spawn(async move |cx: &mut AsyncApp| {
        if let Some(read) = sample.await {
            cx.update(|cx| changed(asked, read, cx));
        }
    })
}

/// A field's latest commit number, and this commit's.
pub(crate) type Turn = (Arc<AtomicU64>, u64);

/// As `set`; whether written, a later turn skipping it.
pub(crate) fn saved(
    key: &'static str,
    value: Value,
    turn: Option<Turn>,
    cx: &mut App,
) -> gpui::Task<bool> {
    let current = turn.clone();
    let write = writes::in_turn(
        move || {
            let still =
                || turn.is_none_or(|(latest, asked)| latest.load(Ordering::SeqCst) == asked);
            let written = Store::shared().and_then(|store| store.set_if(key, value, still));
            // Logged here: the app may have gone when it ends.
            if let Err(error) = &written {
                log::error!("settings: {key} not saved: {error}");
            }
            written
        },
        cx,
    );
    cx.spawn(async move |cx: &mut AsyncApp| {
        let Some(written) = write.await else {
            return false;
        };
        cx.update(reread).await;
        cx.update(|cx| {
            let ok = matches!(written, Ok(true));
            // Only the latest choice's outcome shows.
            if current.is_none_or(|(latest, asked)| latest.load(Ordering::SeqCst) == asked) {
                // The reread must not hide this write's failure.
                unsaved(key, written.err().map(|error| error.to_string().into()), cx);
            }
            ok
        })
    })
}
