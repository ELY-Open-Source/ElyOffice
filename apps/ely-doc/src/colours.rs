//! Tracked changes coloured by reviser or by kind (#209).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use ely_lok::{Doc, Worker};
use ely_office::prelude::*;
use ely_ui::settings::switches::{self, BY_KIND};
use gpui::{Context, Global};

use crate::docs::Docs;

/// The latest choice, read as the engine applies it.
#[derive(Default)]
struct Latest(Arc<AtomicBool>);

impl Global for Latest {}

/// Insertion and deletion colours; empty paints by reviser.
fn colours(by_kind: bool) -> [&'static str; 2] {
    if by_kind {
        ["#2B6CB0", "#C53030"]
    } else {
        ["", ""]
    }
}

/// Gives `doc`'s engine the choice in force at its turn.
pub(crate) fn apply<E: 'static>(
    worker: &Arc<Mutex<Worker>>,
    doc: &Doc,
    failed: impl FnOnce(&mut E, String, &mut Context<E>) + 'static,
    cx: &mut Context<E>,
) {
    let latest = Arc::clone(&cx.default_global::<Latest>().0);
    latest.store(switches::on(BY_KIND, cx), Ordering::SeqCst);
    ely_lok::read_off(
        worker,
        doc,
        move |worker, doc| {
            let by_kind = latest.load(Ordering::SeqCst);
            worker.run(doc, "track.colours", &colours(by_kind))?;
            Ok(by_kind)
        },
        |host, applied, cx| match applied {
            Ok(by_kind) => log::info!("doc: changes coloured by kind {by_kind}"),
            Err(error) => failed(host, format!("track.colours: {error}"), cx),
        },
        cx,
    );
}

impl Docs {
    /// Tab `id`'s engine colours changes as chosen.
    pub(crate) fn follow_colours(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(doc) = self.tab(id).map(|tab| tab.doc.clone()) else {
            return;
        };
        let worker = Arc::clone(&self.core.worker);
        apply(
            &worker,
            &doc,
            |docs: &mut Self, error, cx| docs.engine_failed(&error, cx),
            cx,
        );
    }
}
