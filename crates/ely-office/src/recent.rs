//! Recently opened and saved files, shared across windows.

use std::{
    io,
    path::{Path, PathBuf},
};

use ely_gpui_component::primitives::Severity;
use gpui::{AppContext as _, Context, Task};

use crate::{Host, Stopping as _, Tabs as _, files::file_name, text};

/// Recent paths and their serialized disk updates.
#[derive(Default)]
pub struct Store {
    pub files: Vec<PathBuf>,
    pub file: Option<PathBuf>,
    pub started: bool,
    queue: Option<Task<()>>,
}

/// Recent-file tracking shared by every window of an app.
pub trait Recent: Host {
    /// Loads the app's recent list once, off the window.
    fn start_recent(&mut self, cx: &mut Context<Self>) {
        if self.core().shared.get().recent.started {
            return;
        }
        match ely_platform::data_dir(Self::KIND.app) {
            Ok(dir) => self.start_recent_at(dir.join("recent.json"), cx),
            Err(error) => {
                self.core().shared.get_mut().recent.started = true;
                self.recent_failed(&io::Error::other(error.to_string()), cx);
            }
        }
    }

    /// Loads and keeps recent files at `file`.
    fn start_recent_at(&mut self, file: PathBuf, cx: &mut Context<Self>) {
        {
            let mut shared = self.core().shared.get_mut();
            shared.recent.file = Some(file);
            shared.recent.started = true;
        }
        self.change_recent(ely_files::recent::recent, cx);
    }

    /// The recent paths, newest first.
    fn recent_files(&self) -> Vec<PathBuf> {
        self.core().shared.get().recent.files.clone()
    }

    /// Whether `path` sits in the recent list.
    fn has_recent(&self, path: &Path) -> bool {
        self.core().shared.get().recent.files.iter().any(|known| known == path)
    }

    /// Puts `path` first in the recent list.
    fn remember_recent(&mut self, path: &Path, cx: &mut Context<Self>) {
        let path = path.to_path_buf();
        self.change_recent(
            move |file| {
                let real = dunce::canonicalize(&path).unwrap_or(path);
                ely_files::recent::remember(file, &real)
            },
            cx,
        );
    }

    /// Removes `path` from the recent list.
    fn forget_recent(&mut self, path: &Path, cx: &mut Context<Self>) {
        let path = path.to_path_buf();
        let slug = Self::KIND.app.slug();
        self.change_recent(
            move |file| {
                ely_files::recent::forget(file, &path)?;
                log::info!("{slug}: a file left the recent list");
                ely_files::recent::recent(file)
            },
            cx,
        );
    }

    /// Empties the recent list.
    fn clear_recent(&mut self, cx: &mut Context<Self>) {
        let slug = Self::KIND.app.slug();
        self.change_recent(
            move |file| {
                ely_files::recent::clear(file)?;
                log::info!("{slug}: the recent list is cleared");
                Ok(Vec::new())
            },
            cx,
        );
    }

    /// Drops a missing recent entry and reports why.
    fn missed_recent(&mut self, path: &Path, error: &io::Error, cx: &mut Context<Self>) -> bool {
        if error.kind() != io::ErrorKind::NotFound || !self.has_recent(path) {
            return false;
        }
        self.forget_recent(path, cx);
        let name = file_name(path);
        let reason = ely_ui::i18n::error(cx, error);
        let said = text(cx, "office.error.recent_gone", &[("name", &name), ("error", &reason)]);
        self.toast(said, Severity::Warning, cx);
        true
    }

    /// Queues one recent-list read or write off the window.
    fn change_recent(
        &mut self,
        change: impl FnOnce(&Path) -> io::Result<Vec<PathBuf>> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        let (file, before) = {
            let mut shared = self.core().shared.get_mut();
            let Some(file) = shared.recent.file.clone() else {
                return;
            };
            (file, shared.recent.queue.take())
        };
        let shared = self.core().shared.clone();
        let task = cx.spawn(async move |this, cx| {
            if let Some(before) = before {
                before.await;
            }
            let updated = cx.background_spawn(async move { change(&file) }).await;
            let Some(heir) = shared.heir(&this) else {
                return;
            };
            let _ = heir.update(cx, |host, cx| match updated {
                Ok(files) => {
                    host.core().shared.get_mut().recent.files = files;
                    host.notify_windows(cx);
                }
                Err(error) => host.recent_failed(&error, cx),
            });
        });
        self.core().shared.get_mut().recent.queue = Some(task);
    }

    fn recent_failed(&self, error: &io::Error, cx: &mut Context<Self>) {
        log::error!("{}: recent list failed: {error}", Self::KIND.app.slug());
        let reason = ely_ui::i18n::error(cx, error);
        let said = text(cx, "office.error.recent", &[("error", &reason)]);
        self.toast(said, Severity::Danger, cx);
    }
}

impl<H: Host> Recent for H {}

#[cfg(test)]
mod tests;
