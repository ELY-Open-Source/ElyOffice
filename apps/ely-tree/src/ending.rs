//! A long Git run to its end, and its words.

use std::io;

use ely_gpui_component::primitives::Severity;
use futures::{StreamExt as _, channel::mpsc::UnboundedReceiver};
use gpui::{App, Context, SharedString};

use crate::{
    leaving::Live,
    network::lock_words,
    running::{Asked, Ended, News},
    tree::{Tree, text},
    work::explained,
};

/// How the window shows a run's end.
pub enum Shown {
    /// Git did it; a doubt is said beside it.
    Done(Option<SharedString>),
    /// It stopped as asked.
    Stopped(SharedString, Severity),
    /// Git's words, and what else is known.
    Failed { error: io::Error, conflict: bool },
}

/// One table for every remote command and the clone.
pub fn shown(verb: &str, asked: bool, ended: Ended, cx: &App) -> Shown {
    let unsure = (ended.stop == Asked::Unsure).then(|| text(cx, "tree.stop.unsure", &[]));
    let error = match ended.done {
        Ok(()) => return Shown::Done(unsure),
        Err(error) => error,
    };
    let left = ended.left;
    // Without a stop, Git's words alone explain a lock.
    let lock = left.lock.filter(|_| asked || ended.stop != Asked::No);
    if ended.stop == Asked::Told {
        log::info!("tree: git {verb} stopped, index lock: {}", lock.is_some());
        let words = match verb {
            // The remote may have taken all before the stop.
            "push" => text(cx, "tree.net.stopped_push", &[]),
            "clone" => text(cx, "tree.clone.stopped", &[]),
            _ => text(cx, "tree.net.stopped", &[]),
        };
        return match lock {
            None => Shown::Stopped(words, Severity::Info),
            Some(lock) => {
                let words = format!("{words}\n{}", lock_words(&lock, cx));
                Shown::Stopped(words.into(), Severity::Warning)
            }
        };
    }
    let lock = lock.filter(|lock| !explained(&error.to_string(), lock));
    let notes: Vec<_> = unsure
        .into_iter()
        .chain(lock.map(|lock| lock_words(&lock, cx)))
        .collect();
    if notes.is_empty() {
        let conflict = left.conflict;
        return Shown::Failed { error, conflict };
    }
    let words = [vec![ely_ui::i18n::error(cx, &error)], notes].concat();
    Shown::Failed {
        error: io::Error::other(words.join("\n\n")),
        // Shown whole: a conflict's own words say less.
        conflict: false,
    }
}

impl Tree {
    /// The run under way in `repo`; None: the clone.
    fn live(&mut self, repo: Option<u64>) -> Option<&mut Live> {
        match repo {
            Some(id) => Some(&mut self.opened_mut(id)?.net.as_mut()?.run),
            None => Some(&mut self.cloning.as_mut()?.run),
        }
    }

    /// Shows a run's news in order, to its end.
    pub(crate) fn follow(
        &mut self,
        repo: Option<u64>,
        mut heard: UnboundedReceiver<News>,
        cx: &mut Context<Self>,
    ) {
        cx.spawn(async move |this, cx| {
            while let Some(news) = heard.next().await {
                let shown = this.update(cx, |tree, cx| tree.hear(repo, news, cx));
                if shown.is_err() {
                    return;
                }
            }
        })
        .detach();
        cx.notify();
    }

    fn hear(&mut self, repo: Option<u64>, news: News, cx: &mut Context<Self>) {
        match news {
            News::Line(line) => {
                if let Some(run) = self.live(repo) {
                    run.said = line.into();
                    cx.notify();
                }
            }
            News::Doubt => self.doubted(repo, cx),
            News::End(ended) => self.ended(repo, ended, cx),
        }
    }

    /// The window stays once to show a doubt.
    fn doubted(&mut self, repo: Option<u64>, cx: &mut Context<Self>) {
        if let Some(run) = self.live(repo) {
            run.doubt();
            self.go_on(cx);
            cx.notify();
        }
    }

    /// A doubt first, then its words, then what waited.
    pub(crate) fn ended(&mut self, repo: Option<u64>, ended: Ended, cx: &mut Context<Self>) {
        if ended.stop == Asked::Unsure {
            self.doubted(repo, cx);
        }
        match repo {
            Some(id) => self.remote_done(id, ended, cx),
            None => self.cloned(ended, cx),
        }
        self.go_on(cx);
    }
}
