//! Dialogs that write on the slide they were opened over.

use ely_gpui_component::primitives::Severity;
use ely_office::prelude::*;
use gpui::{Context, Window};

use crate::deck::Deck;

/// The read a dialog opened on, and its shown slide.
pub type Seen = (ely_lok::Doc, usize);

impl Deck {
    /// Reads the shown slide, once input lands, then calls `open`.
    pub(crate) fn ask_on_slide(
        &mut self,
        open: impl FnOnce(&mut Self, (u64, Seen), &mut Window, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) {
        let Some(tab) = self.core.active() else {
            return;
        };
        let asked = self.ask_dialog();
        self.read_for_dialog(
            (tab, asked),
            |worker, doc| Ok(doc.sheets(worker)?.current),
            move |deck, (read, part), window, cx| open(deck, (tab, (read, part)), window, cx),
            cx,
        );
    }

    /// Runs `id` only while the tab stands as `seen`.
    pub(crate) fn run_on_seen(&mut self, (tab, (read, part)): (u64, Seen), id: &'static str, values: Vec<String>, cx: &mut Context<Self>) {
        let write = move |worker: &mut ely_lok::Worker, doc: &ely_lok::Doc| -> std::io::Result<bool> {
            // A slide switch keeps the version; check both.
            if worker.now(doc)? != read || doc.sheets(worker)?.current != part {
                return Ok(false);
            }
            let values: Vec<&str> = values.iter().map(String::as_str).collect();
            worker.run(doc, id, &values)?;
            Ok(true)
        };
        let then = move |deck: &mut Self, done: std::io::Result<bool>, _: &mut Window, cx: &mut Context<Self>| {
            match done {
                Ok(true) => {}
                Ok(false) => {
                    log::warn!("show: tab {tab} changed under its {id} dialog; nothing written");
                    let text = Deck::text(cx, "office.error.changed", &[]);
                    deck.toast(text, Severity::Warning, cx)
                }
                Err(error) => deck.engine_failed(&format!("{id}: {error}"), cx),
            }
            deck.force_reread(tab, cx);
        };
        self.write_in(tab, write, then, cx);
    }
}
