//! Dialogs that write on the slide they were opened over.

use ely_gpui_component::primitives::Severity;
use ely_lok::show::Selection;
use ely_office::prelude::*;
use gpui::{Context, Window};

use crate::deck::Deck;

/// What a dialog opened on: the read, slide and mark.
#[derive(Clone, Debug)]
pub struct Seen {
    pub read: ely_lok::Doc,
    pub part: usize,
    /// The marked object, and whether its text was edited.
    pub marked: Option<Selection>,
}

/// The shown slide and the kernel's mark on it.
fn place(
    worker: &mut ely_lok::Worker,
    doc: &ely_lok::Doc,
) -> std::io::Result<(usize, Option<Selection>)> {
    let part = doc.sheets(worker)?.current;
    let objects = ely_lok::show::objects(&worker.values(doc, ely_lok::show::OBJECTS)?)?;
    Ok((part, objects.selection))
}

impl Deck {
    /// Reads the slide and `more` once input lands; opens.
    pub(crate) fn ask_on_slide<T: Send + 'static>(
        &mut self,
        more: impl FnOnce(&mut ely_lok::Worker, &ely_lok::Doc) -> std::io::Result<T> + Send + 'static,
        open: impl FnOnce(&mut Self, (u64, Seen), T, &mut Window, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) {
        let Some(tab) = self.core.active() else {
            return;
        };
        let asked = self.ask_dialog();
        self.read_for_dialog(
            (tab, asked),
            |worker, doc| Ok((place(worker, doc)?, more(worker, doc)?)),
            move |deck, (read, ((part, marked), more)), window, cx| {
                open(deck, (tab, Seen { read, part, marked }), more, window, cx)
            },
            cx,
        );
    }

    /// Runs `id` only while the tab stands as `seen`.
    pub(crate) fn run_on_seen(
        &mut self,
        (tab, seen): (u64, Seen),
        id: &'static str,
        values: Vec<String>,
        cx: &mut Context<Self>,
    ) {
        let write = move |worker: &mut ely_lok::Worker,
                          doc: &ely_lok::Doc|
              -> std::io::Result<std::io::Result<()>> {
            // Reads stay inside: a failed read sends nothing.
            let stands = |worker: &mut ely_lok::Worker| -> std::io::Result<()> {
                // A slide switch keeps the version; leaving ends text edits.
                if worker.now(doc)? != seen.read || place(worker, doc)? != (seen.part, seen.marked)
                {
                    return Err(ely_lok::nothing(&format!(
                        "{id}: the deck changed under its dialog"
                    )));
                }
                Ok(())
            };
            if let Err(why) = stands(worker) {
                return Ok(Err(why));
            }
            let values: Vec<&str> = values.iter().map(String::as_str).collect();
            worker.run(doc, id, &values).map(Ok)
        };
        let then = move |deck: &mut Self,
                         done: std::io::Result<std::io::Result<()>>,
                         _: &mut Window,
                         cx: &mut Context<Self>| {
            match done.and_then(|inner| inner) {
                Ok(()) => {}
                Err(error) if ely_lok::is_nothing(&error) => {
                    log::warn!("show: tab {tab} changed under its {id} dialog; nothing written");
                    let text = Deck::text(cx, "office.error.changed", &[]);
                    deck.toast(text, Severity::Warning, cx)
                }
                Err(error) => deck.engine_failed(&format!("{id}: {error}"), cx),
            }
            deck.force_reread(tab, cx);
        };
        self.write_in(tab, write, ely_office::wrote_checked, then, cx);
    }
}
