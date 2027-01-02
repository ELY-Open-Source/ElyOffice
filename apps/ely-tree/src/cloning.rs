//! Cloning with progress and a stop (TREE-01).

use std::{io, path::PathBuf};

use ely_gpui_component::{forms::TextInput, primitives::Severity};
use gpui::{AppContext as _, Context, Window};

use crate::{
    asks::Ask,
    ending::{Shown, shown},
    leaving::Live,
    running::{Ended, Left},
    tree::{Tree, text},
};

/// A clone on its way.
pub struct Cloning {
    pub into: PathBuf,
    pub run: Live,
}

/// A URL's last part, less `.git`.
pub fn suggested(url: &str) -> Option<&str> {
    let last = url.trim_end_matches('/').rsplit(['/', ':', '\\']).next()?;
    Some(last.strip_suffix(".git").unwrap_or(last)).filter(|name| !name.is_empty())
}

impl Tree {
    /// Whether a clone is under way; then it says so.
    fn clones(&self, cx: &mut Context<Self>) -> bool {
        if self.cloning.is_some() {
            let words = text(cx, "tree.clone.busy", &[]);
            self.toast(words, Severity::Warning, cx);
        }
        self.cloning.is_some()
    }

    pub fn ask_url(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.clones(cx) {
            return;
        }
        self.ask = Some(Ask::Url(cx.new(|cx| TextInput::new(window, cx))));
        cx.notify();
    }

    /// Asks where the clone goes, beside the last repository opened.
    pub fn pick_clone_folder(&mut self, url: String, cx: &mut Context<Self>) {
        let near = self
            .recent
            .first()
            .and_then(|last| last.parent())
            .map(PathBuf::from)
            .or_else(std::env::home_dir);
        let Some(near) = near else {
            return self.failed(
                "tree.error.clone",
                &ely_ipc::Worded::error(io::ErrorKind::NotFound, "error.no_home", &[]),
                cx,
            );
        };
        let picked = cx.prompt_for_new_path(&near, suggested(&url));
        cx.spawn(async move |this, cx| {
            let picked = picked
                .await
                .map_err(io::Error::other)
                .and_then(|picked| picked.map_err(io::Error::other));
            this.update(cx, |tree, cx| match picked {
                Ok(Some(into)) => tree.start_clone(url, into, cx),
                Ok(None) => log::info!("tree: the clone folder panel was cancelled"),
                Err(error) => tree.failed("tree.error.panel", &error, cx),
            })
            .ok();
        })
        .detach();
    }

    pub(crate) fn start_clone(&mut self, url: String, into: PathBuf, cx: &mut Context<Self>) {
        if !self.starts(true) {
            return;
        }
        // Another may have begun while the folder was picked.
        if self.clones(cx) {
            return;
        }
        let Some(git) = self.git(cx) else { return };
        let running = match git.clone_repo(&url, &into) {
            Ok(running) => running,
            Err(error) => return self.failed("tree.error.clone", &error, cx),
        };
        let (run, heard) = Live::new(running, |_| Left::default());
        self.cloning = Some(Cloning { into, run });
        self.follow(None, heard, cx);
    }

    /// Shows how the clone ended.
    pub(crate) fn cloned(&mut self, ended: Ended, cx: &mut Context<Self>) {
        let Some(cloning) = self.cloning.take() else {
            return;
        };
        cx.notify();
        match shown("clone", cloning.run.asked(), ended, cx) {
            Shown::Done(unsure) => {
                if let Some(words) = unsure {
                    self.toast(words, Severity::Warning, cx);
                }
                self.open_path(cloning.into, cx);
            }
            Shown::Stopped(words, severity) => self.toast_unlogged(words, severity, cx),
            Shown::Failed { error, .. } => {
                self.stays();
                self.failed("tree.error.clone", &error, cx);
            }
        }
    }

    /// Stops the clone; Git removes what it began.
    pub fn stop_clone(&mut self, cx: &mut Context<Self>) {
        let Some(cloning) = &mut self.cloning else {
            return;
        };
        cloning.run.ask(cx);
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_url_suggests_its_last_part() {
        assert_eq!(
            super::suggested("https://github.com/a/ely.git"),
            Some("ely")
        );
        assert_eq!(super::suggested("git@github.com:a/ely.git/"), Some("ely"));
        assert_eq!(super::suggested("/srv/repos/notes"), Some("notes"));
        assert_eq!(super::suggested("https://host/.git"), None);
    }
}
