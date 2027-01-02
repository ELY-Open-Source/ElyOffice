//! Fetch, pull and push, with progress and a stop (TREE-11).

use std::{io, path::PathBuf};

use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    feedback::Alert,
    primitives::Severity,
    theme::ControlSize,
};
use futures::{
    StreamExt as _,
    channel::{mpsc, oneshot},
};
use gpui::{AnyElement, AppContext as _, Context, IntoElement, SharedString};

use crate::{
    asks::{Ask, Choice},
    leaving::Gone,
    ops, remotes,
    running::{Asked, Stop},
    tree::{Tree, text},
    work::Write,
};

/// A remote run under way in one repository.
pub struct Net {
    pub verb: String,
    pub said: SharedString,
    pub stop: Stop,
    pub asked: Asked,
    pub gone: Gone,
}

impl Net {
    /// The same button, with the words it now needs.
    pub fn shown(&self, cx: &gpui::App) -> (&'static str, Severity, SharedString) {
        match self.asked {
            Asked::Unsure => (
                "tree.stop.again",
                Severity::Warning,
                text(cx, "tree.stop.unsure", &[]),
            ),
            _ => ("tree.net.stop", Severity::Info, self.said.clone()),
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

/// How a remote run ended.
struct Ended {
    done: io::Result<()>,
    /// It stopped on a conflict.
    conflict: bool,
    /// An index lock in place after a failure.
    lock: Option<PathBuf>,
    /// None of a stopped Git is left.
    settled: bool,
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
        let mut running = match git.start(&root, &words) {
            Ok(running) => running,
            Err(error) => return self.written(id, &Write::Remote(args), Err(error), false, cx),
        };
        let (here, gone) = crate::leaving::gone();
        opened.net = Some(Net {
            verb: args.first().cloned().unwrap_or_default(),
            said: SharedString::default(),
            stop: running.stop(),
            asked: Asked::No,
            gone,
        });
        let (stop, doubts) = (running.stop(), running.doubts());
        let (said, mut lines) = mpsc::unbounded();
        let (done, result) = oneshot::channel();
        let asked = args.clone();
        // Git's progress blocks a thread until it ends.
        std::thread::spawn(move || {
            let followed = running.follow(|line| {
                let _ = said.unbounded_send(SharedString::from(line.to_string()));
            });
            let conflict = match &followed {
                Err(error) => ops::stopped(&git, &root, &asked, &error.to_string()),
                Ok(_) => false,
            };
            let settled = stop.settled();
            let _ = done.send(Ended {
                settled,
                lock: Some(lock).filter(|lock| followed.is_err() && lock.exists()),
                done: followed.map(drop),
                conflict,
            });
            drop(here);
        });
        cx.spawn(async move |this, cx| {
            while let Some(line) = lines.next().await {
                let shown = this.update(cx, |tree, cx| {
                    if let Some(net) = tree.opened_mut(id).and_then(|o| o.net.as_mut()) {
                        net.said = line;
                        cx.notify();
                    }
                });
                if shown.is_err() {
                    return;
                }
            }
            let ended = result.await.unwrap_or_else(|_| Ended {
                done: Err(io::Error::other("the run ended without a word")),
                conflict: false,
                lock: None,
                settled: false,
            });
            this.update(cx, |tree, cx| tree.remote_done(id, args, ended, cx))
                .ok();
        })
        .detach();
        crate::leaving::doubt(doubts, cx, move |tree| {
            Some(&mut tree.opened_mut(id)?.net.as_mut()?.asked)
        });
        cx.notify();
    }

    fn remote_done(&mut self, id: u64, args: Vec<String>, ended: Ended, cx: &mut Context<Self>) {
        let Some(opened) = self.opened_mut(id) else {
            return;
        };
        let net = opened.net.take();
        let asked = net.map_or(Asked::No, |net| net.asked);
        let done = match ended.done {
            Err(_) if asked == Asked::Told && ended.settled => {
                // Asked for; later writes counted on it.
                opened.writes.clear();
                self.stopped(&args, ended.lock, cx);
                Ok(())
            }
            // Git's own words, then what a stop may have left.
            Err(error) if asked != Asked::No => {
                let mut words = vec![ely_ui::i18n::error(cx, &error)];
                if !ended.settled {
                    words.push(text(cx, "tree.stop.unsure", &[]));
                }
                words.extend(ended.lock.map(|lock| lock_words(&lock, cx)));
                Err(io::Error::other(words.join("\n\n")))
            }
            done => done,
        };
        self.written(id, &Write::Remote(args), done, ended.conflict, cx);
    }

    /// Says a run stopped, and what it may have left.
    fn stopped(&self, args: &[String], lock: Option<PathBuf>, cx: &mut Context<Self>) {
        // The remote may have taken all before the stop.
        let words = match args.first().map(String::as_str) {
            Some("push") => text(cx, "tree.net.stopped_push", &[]),
            _ => text(cx, "tree.net.stopped", &[]),
        };
        let Some(lock) = lock else {
            return self.toast(words, Severity::Info, cx);
        };
        log::warn!("tree: an index lock is in place after a stop");
        let words = format!("{words}\n{}", lock_words(&lock, cx));
        self.toast_unlogged(words.into(), Severity::Warning, cx);
    }

    /// Stops this repository's remote run; Git cleans up.
    pub fn stop_remote(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(net) = self.opened_mut(id).and_then(|opened| opened.net.as_mut()) else {
            return;
        };
        // Only a stop asked for turns failure quiet.
        net.stop.ask(&mut net.asked);
        crate::leaving::wait_for(net.asked, &net.gone, cx);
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
        let verb = text(cx, &format!("tree.net.running.{}", net.verb), &[]);
        let this = cx.weak_entity();
        let (key, severity, said) = net.shown(cx);
        let stop = Button::new("tree-net-stop", text(cx, key, &[]))
            .size(ControlSize::Sm)
            .variant(ButtonVariant::Secondary)
            .disabled(net.asked == Asked::Told)
            .on_click(move |_, _, cx| {
                this.update(cx, |tree, cx| tree.stop_remote(id, cx)).ok();
            });
        let alert = Alert::new("tree-net", severity, verb).body(said);
        Some(alert.action(stop.into_any_element()).into_any_element())
    }
}
