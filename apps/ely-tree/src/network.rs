//! Fetch, pull and push, with progress and a stop (TREE-11).

use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    feedback::Alert,
    primitives::Severity,
    theme::ControlSize,
};
use gpui::{AnyElement, AppContext as _, Context, IntoElement, SharedString};

use crate::{
    asks::{Ask, Choice},
    ending::{Shown, shown},
    leaving::Live,
    ops, remotes,
    running::{Ended, Left},
    tree::{Tree, text},
    work::Write,
};

/// A remote run under way in one repository.
pub struct Net {
    pub args: Vec<String>,
    pub run: Live,
}

impl Net {
    fn verb(&self) -> &str {
        self.args.first().map_or("", String::as_str)
    }

    /// The same button, with the words it now needs.
    pub fn shown(&self, cx: &gpui::App) -> (&'static str, Severity, SharedString) {
        match self.run.unsure() {
            true => (
                "tree.stop.again",
                Severity::Warning,
                text(cx, "tree.stop.unsure", &[]),
            ),
            false => ("tree.net.stop", Severity::Info, self.run.said.clone()),
        }
    }
}

/// What to do about an index lock; Ely deletes none.
pub fn lock_words(lock: &std::path::Path, cx: &gpui::App) -> SharedString {
    text(
        cx,
        "tree.lock.index",
        &[("path", &lock.display().to_string())],
    )
}

fn args(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| word.to_string()).collect()
}

impl Tree {
    /// Runs a queued remote write, line by line.
    pub(crate) fn start_remote(&mut self, id: u64, args: Vec<String>, cx: &mut Context<Self>) {
        let Some(git) = self.git.as_ref().ok().cloned() else {
            return;
        };
        let Some(opened) = self.opened_mut(id) else {
            return;
        };
        let (root, lock) = (
            opened.repo.root.clone(),
            opened.repo.git_dir.join("index.lock"),
        );
        let words: Vec<&str> = args.iter().map(String::as_str).collect();
        let running = match git.start(&root, &words) {
            Ok(running) => running,
            Err(error) => return self.written(id, &Write::Remote(args), Err(error), false, cx),
        };
        let asked = args.clone();
        let (run, heard) = Live::new(running, move |error| Left {
            conflict: ops::stopped(&git, &root, &asked, &error.to_string()),
            lock: Some(lock).filter(|lock| lock.exists()),
        });
        opened.net = Some(Net { args, run });
        self.follow(Some(id), heard, cx);
    }

    /// Shows how the remote run of `id` ended.
    pub(crate) fn remote_done(&mut self, id: u64, ended: Ended, cx: &mut Context<Self>) {
        let Some(opened) = self.opened_mut(id) else {
            return;
        };
        let Some(net) = opened.net.take() else {
            return;
        };
        let (done, conflict) = match shown(net.verb(), net.run.asked(), ended, cx) {
            Shown::Done(unsure) => {
                if net.run.asked() {
                    // A stop was asked: what waited behind it goes too.
                    opened.writes.clear();
                }
                if let Some(words) = unsure {
                    self.toast(words, Severity::Warning, cx);
                }
                (Ok(()), false)
            }
            Shown::Stopped(words, severity) => {
                // Asked for; later writes counted on it.
                opened.writes.clear();
                self.toast_unlogged(words, severity, cx);
                (Ok(()), false)
            }
            Shown::Failed { error, conflict } => (Err(error), conflict),
        };
        self.written(id, &Write::Remote(net.args), done, conflict, cx);
    }

    /// Stops this repository's remote run; Git cleans up.
    pub fn stop_remote(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(net) = self.opened_mut(id).and_then(|opened| opened.net.as_mut()) else {
            return;
        };
        net.run.ask(cx);
        cx.notify();
    }

    fn remote(&mut self, words: &[&str], cx: &mut Context<Self>) {
        let Some(id) = self.active else { return };
        self.write(id, Write::Remote(args(words)), cx);
    }

    pub fn fetch_all(&mut self, cx: &mut Context<Self>) {
        self.remote(&["fetch", "--progress", "--all"], cx);
    }

    pub fn fetch_one(&mut self, name: &str, cx: &mut Context<Self>) {
        self.remote(&["fetch", "--progress", "--", name], cx);
    }

    pub fn pull(&mut self, cx: &mut Context<Self>) {
        self.remote(&["pull", "--progress"], cx);
    }

    /// With no upstream, asks where it goes first.
    pub fn push(&mut self, cx: &mut Context<Self>) {
        let Some(git) = self.git.as_ref().ok().cloned() else {
            return;
        };
        let Some(opened) = self.active() else { return };
        let Some(Ok(status)) = &opened.status else {
            return;
        };
        let Some(branch) = status.head.branch.clone() else {
            let words = text(cx, "tree.push.detached", &[]);
            return self.toast(words, Severity::Warning, cx);
        };
        if status.head.upstream.is_some() {
            return self.remote(&["push", "--progress"], cx);
        }
        let (repo, root) = (opened.id, opened.repo.root.clone());
        let task = cx.background_spawn(async move { remotes::list(&git, &root) });
        cx.spawn(async move |this, cx| {
            let read = task.await;
            this.update(cx, |tree, cx| {
                if tree.active != Some(repo) {
                    return;
                }
                let ask = match read {
                    Ok(list) if list.is_empty() => {
                        let words = text(cx, "tree.push.no_remote", &[]);
                        return tree.toast(words, Severity::Warning, cx);
                    }
                    Ok(list) => Ask::Choose {
                        repo,
                        title: text(cx, "tree.push.where", &[("branch", &branch)]),
                        choices: list.into_iter().map(|remote| remote.name).collect(),
                        then: Choice::Publish(branch),
                    },
                    Err(error) => {
                        log::warn!(
                            "tree: the remotes are unread: {}",
                            ely_ipc::Worded::logged(&error)
                        );
                        Ask::Failed {
                            title: text(cx, "tree.remotes.unread", &[]),
                            detail: ely_ui::i18n::error(cx, &error),
                        }
                    }
                };
                tree.offer(ask, cx);
            })
            .ok();
        })
        .detach();
    }

    /// Pushes `branch` to `remote` and tracks it there.
    pub fn publish(&mut self, repo: u64, branch: &str, remote: &str, cx: &mut Context<Self>) {
        let target = format!("refs/heads/{branch}:refs/heads/{branch}");
        let words = [
            "push",
            "--progress",
            "--set-upstream",
            "--",
            remote,
            &target,
        ];
        self.write(repo, Write::Remote(args(&words)), cx);
    }

    /// Reads what a forced push would overwrite, then asks.
    pub fn ask_force(&mut self, cx: &mut Context<Self>) {
        let Some(git) = self.git.as_ref().ok().cloned() else {
            return;
        };
        let Some(opened) = self.active() else { return };
        let (repo, root) = (opened.id, opened.repo.root.clone());
        let task = cx.background_spawn(async move { remotes::force(&git, &root) });
        cx.spawn(async move |this, cx| {
            let plan = task.await;
            this.update(cx, |tree, cx| {
                if tree.active != Some(repo) {
                    return;
                }
                let ask = match plan {
                    Ok(plan) => Ask::Force { repo, plan },
                    Err(error) => {
                        log::warn!(
                            "tree: a forced push is unready: {}",
                            ely_ipc::Worded::logged(&error)
                        );
                        Ask::Failed {
                            title: text(cx, "tree.force.unready", &[]),
                            detail: ely_ui::i18n::error(cx, &error),
                        }
                    }
                };
                tree.offer(ask, cx);
            })
            .ok();
        })
        .detach();
    }

    /// The running remote command, and its stop.
    pub fn net_alert(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let opened = self.active()?;
        let net = opened.net.as_ref()?;
        let id = opened.id;
        let verb = text(cx, &format!("tree.net.running.{}", net.verb()), &[]);
        let this = cx.weak_entity();
        let (key, severity, said) = net.shown(cx);
        let stop = Button::new("tree-net-stop", text(cx, key, &[]))
            .size(ControlSize::Sm)
            .variant(ButtonVariant::Secondary)
            .disabled(net.run.asked() && !net.run.unsure())
            .on_click(move |_, _, cx| {
                this.update(cx, |tree, cx| tree.stop_remote(id, cx)).ok();
            });
        let alert = Alert::new("tree-net", severity, verb).body(said);
        Some(alert.action(stop.into_any_element()).into_any_element())
    }
}
