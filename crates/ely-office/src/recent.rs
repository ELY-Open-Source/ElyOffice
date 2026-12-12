//! Recently opened and saved files, shared across windows.

use std::{
    io,
    path::{Path, PathBuf},
};

use ely_gpui_component::primitives::Severity;
use gpui::{App, AppContext as _, Context};

use crate::{Host, Stopping as _, Tabs as _, files::file_name, text};

/// Recent paths and their serialized disk updates.
#[derive(Default)]
pub struct Store {
    pub files: Vec<PathBuf>,
    pub file: Option<PathBuf>,
    pub started: bool,
    /// The last disk change, off the window; quitting waits.
    disk: Option<ely_ui::draining::Write>,
    /// Changes asked, and the newest one shown.
    asked: u64,
    shown: u64,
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
                log::error!(
                    "{}: the recent list has no folder: {error}",
                    Self::KIND.app.slug()
                );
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
        let (drained, forced) = (self.core().shared.clone(), self.core().shared.clone());
        let slug = Self::KIND.app.slug();
        let app: &mut App = cx;
        // A quit waits for the last change.
        ely_ui::draining::hold(move || drained.get().recent.disk.clone(), app);
        // A system end gets the little time gpui gives.
        app.on_app_quit(move |_| {
            let disk = forced
                .get()
                .recent
                .disk
                .clone()
                .filter(|disk| disk.peek().is_none());
            async move {
                if let Some(disk) = disk {
                    log::warn!("{slug}: the recent list was still writing at quit");
                    disk.await;
                    log::info!("{slug}: the recent list's last change ended");
                }
            }
        })
        .detach();
        self.change_recent(ely_files::recent::recent, |_, _, _| {}, cx);
    }

    /// The recent paths, newest first.
    fn recent_files(&self) -> Vec<PathBuf> {
        self.core().shared.get().recent.files.clone()
    }

    /// Whether `path` sits in the recent list.
    fn has_recent(&self, path: &Path) -> bool {
        self.core()
            .shared
            .get()
            .recent
            .files
            .iter()
            .any(|known| known == path)
    }

    /// Puts `path` first in the recent list.
    fn remember_recent(&mut self, path: &Path, cx: &mut Context<Self>) {
        let path = path.to_path_buf();
        self.change_recent(
            move |file| ely_files::recent::remember(file, &spelled(&path)?),
            |_, _, _| {},
            cx,
        );
    }

    /// Removes `path` from the recent list, then runs `done`.
    fn forget_recent(
        &mut self,
        path: &Path,
        done: impl FnOnce(&mut Self, bool, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) {
        let path = path.to_path_buf();
        let slug = Self::KIND.app.slug();
        self.change_recent(
            move |file| {
                ely_files::recent::forget(file, &path)?;
                log::info!("{slug}: a file left the recent list");
                ely_files::recent::recent(file)
            },
            done,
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
            |_, _, _| {},
            cx,
        );
    }

    /// A failed open; a missing recent entry leaves the list.
    fn failed_path(&mut self, path: &Path, error: &io::Error, cx: &mut Context<Self>) {
        if error.kind() != io::ErrorKind::NotFound || !self.has_recent(path) {
            return crate::Starting::failed_open(self, &path.display().to_string(), error, cx);
        }
        let failed = crate::Starting::failure(self, &path.display().to_string(), error, cx);
        let (gone, why) = (
            path.to_path_buf(),
            io::Error::new(error.kind(), error.to_string()),
        );
        // Said once the list on disk lost it.
        self.forget_recent(
            path,
            move |host, forgot, cx| {
                if !forgot {
                    return host.toast_unlogged(failed, Severity::Danger, cx);
                }
                let name = file_name(&gone);
                let reason = ely_ui::i18n::error(cx, &why);
                host.toast(
                    text(
                        cx,
                        "office.error.recent_gone",
                        &[("name", &name), ("error", &reason)],
                    ),
                    Severity::Warning,
                    cx,
                );
            },
            cx,
        );
    }

    /// Queues one recent-list read or write off the window.
    fn change_recent(
        &mut self,
        change: impl FnOnce(&Path) -> io::Result<Vec<PathBuf>> + Send + 'static,
        done: impl FnOnce(&mut Self, bool, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) {
        let slug = Self::KIND.app.slug();
        let (sent, got) = futures::channel::oneshot::channel();
        let turn = {
            let mut shared = self.core().shared.get_mut();
            let Some(file) = shared.recent.file.clone() else {
                return;
            };
            let before = shared.recent.disk.clone();
            // Changes reach the disk in the order asked.
            shared.recent.disk = Some(ely_ui::draining::write(cx.background_spawn(async move {
                if let Some(before) = before {
                    before.await;
                }
                let changed = change(&file);
                // Logged here: no window may be left to say it.
                if let Err(error) = &changed {
                    log::error!("{slug}: the recent list failed: {}", ely_lok::logged(error));
                }
                if sent.send(changed).is_err() {
                    log::info!("{slug}: a recent change landed after its windows closed");
                }
            })));
            shared.recent.asked += 1;
            shared.recent.asked
        };
        let shared = self.core().shared.clone();
        cx.spawn(async move |this, cx| {
            let Ok(updated) = got.await else {
                return log::warn!("{slug}: a recent change was dropped before it ran");
            };
            let Some(heir) = shared.heir(&this) else {
                return;
            };
            let shown = heir.update(cx, |host, cx| match updated {
                Ok(files) => {
                    let newest = {
                        let mut shared = host.core().shared.get_mut();
                        // An older answer never hides a newer one.
                        let newest = turn > shared.recent.shown;
                        if newest {
                            (shared.recent.shown, shared.recent.files) = (turn, files);
                        }
                        newest
                    };
                    if newest {
                        host.notify_windows(cx);
                    }
                    done(host, true, cx);
                }
                Err(error) => {
                    host.recent_failed(&error, cx);
                    done(host, false, cx);
                }
            });
            if let Err(error) = shown {
                log::warn!("{slug}: a recent change found no window: {error}");
            }
        })
        .detach();
    }

    /// Says a logged recent-list failure.
    fn recent_failed(&self, error: &io::Error, cx: &mut Context<Self>) {
        let reason = ely_ui::i18n::error(cx, error);
        let said = text(cx, "office.error.recent", &[("error", &reason)]);
        self.toast(said, Severity::Danger, cx);
    }
}

impl<H: Host> Recent for H {}

/// The folder's real path, the name as opened.
fn spelled(path: &Path) -> io::Result<PathBuf> {
    let (Some(folder), Some(name)) = (path.parent(), path.file_name()) else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "a recent file needs a folder and a name",
        ));
    };
    // The name stays: its suffix chooses how it opens.
    Ok(ely_files::real_path(folder)?.join(name))
}

#[cfg(test)]
pub(crate) mod tests;
