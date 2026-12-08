//! Tracked changes coloured by reviser or by kind (#209).

use std::collections::BTreeMap;
use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use ely_lok::{Doc, Worker};
use ely_office::prelude::*;
use ely_ui::settings::switches::{self, BY_KIND};
use gpui::{App, Context, Global};

use crate::docs::Docs;

/// What the engine reads as it applies a choice.
#[derive(Default)]
struct Shared {
    by_kind: Arc<AtomicBool>,
    /// Open tabs' documents, by tab.
    open: Arc<Mutex<BTreeMap<u64, Doc>>>,
    /// Applications not yet done, for tests.
    #[cfg(test)]
    pending: usize,
}

impl Global for Shared {}

/// Insertion and deletion colours; empty paints by reviser.
fn colours(by_kind: bool) -> [&'static str; 2] {
    if by_kind {
        ["#2B6CB0", "#C53030"]
    } else {
        ["", ""]
    }
}

/// The first open document; an error if unreadable.
fn first_open(open: &Mutex<BTreeMap<u64, Doc>>) -> io::Result<Option<Doc>> {
    let open = open
        .lock()
        .map_err(|_| io::Error::other("the open documents are unreadable"))?;
    Ok(open.values().next().cloned())
}

/// Tab `id`'s document can take the colours.
fn opened(id: u64, doc: Doc, cx: &mut App) -> io::Result<()> {
    let open = Arc::clone(&cx.default_global::<Shared>().open);
    let mut open = open
        .lock()
        .map_err(|_| io::Error::other("the open documents are unreadable"))?;
    open.insert(id, doc);
    Ok(())
}

/// Applies the current choice on any document open then.
pub(crate) fn apply<E: 'static>(
    worker: &Arc<Mutex<Worker>>,
    failed: impl FnOnce(&mut E, String, &mut Context<E>) + 'static,
    cx: &mut Context<E>,
) {
    let on = switches::on(BY_KIND, cx);
    let shared = cx.default_global::<Shared>();
    #[cfg(test)]
    {
        shared.pending += 1;
    }
    shared.by_kind.store(on, Ordering::SeqCst);
    let (by_kind, open) = (Arc::clone(&shared.by_kind), Arc::clone(&shared.open));
    let run = ely_lok::behind(worker, move |worker: &mut Worker| {
        let by_kind = by_kind.load(Ordering::SeqCst);
        // None open: the next tab takes it on opening.
        let Some(doc) = first_open(&open)? else {
            return Ok(None);
        };
        worker.run(&doc, "track.colours", &colours(by_kind))?;
        Ok(Some(by_kind))
    });
    cx.spawn(async move |this, cx| {
        let applied: io::Result<Option<bool>> = cx.background_executor().spawn(run).await;
        #[cfg(test)]
        cx.update(|cx| cx.global_mut::<Shared>().pending -= 1);
        let reported = this.update(cx, |host, cx| match applied {
            Ok(Some(by_kind)) => log::info!("doc: changes coloured by kind {by_kind}"),
            Ok(None) => log::info!("doc: no document open for the colours"),
            Err(error) => failed(host, format!("track.colours: {error}"), cx),
        });
        if reported.is_err() {
            log::info!("doc: the colours outlived their panel");
        }
    })
    .detach();
}

/// Whether every colour choice has reached the engine.
#[cfg(test)]
pub(crate) fn settled(cx: &App) -> bool {
    cx.try_global::<Shared>()
        .is_none_or(|shared| shared.pending == 0)
}

impl Docs {
    /// Tab `id` joins the open documents, then takes the choice.
    pub(crate) fn follow_colours(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(doc) = self.tab(id).map(|tab| tab.doc.clone()) else {
            return;
        };
        if let Err(error) = opened(id, doc, cx) {
            return self.engine_failed(&error.to_string(), cx);
        }
        let worker = Arc::clone(&self.core.worker);
        apply(
            &worker,
            |docs: &mut Self, error, cx| docs.engine_failed(&error, cx),
            cx,
        );
    }

    /// Tab `id` leaves the open documents.
    pub(crate) fn forget_colours(&mut self, id: u64, cx: &mut Context<Self>) {
        let open = Arc::clone(&cx.default_global::<Shared>().open);
        match open.lock() {
            Ok(mut open) => drop(open.remove(&id)),
            Err(_) => self.engine_failed("the open documents are unreadable", cx),
        }
    }
}
