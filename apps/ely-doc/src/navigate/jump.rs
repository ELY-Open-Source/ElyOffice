//! Jumps between tables, footnotes and bookmarks, and paragraph moves.

use gpui::{Action, App, Context, Div, InteractiveElement as _, Menu, MenuItem, actions};

use ely_gpui_component::primitives::Severity;

use super::Place;
use crate::docs::Docs;
use ely_office::prelude::*;

#[cfg(test)]
mod tests;

actions!(
    doc,
    [
        MoveParagraphUp,
        MoveParagraphDown,
        JumpNextTable,
        JumpPrevTable,
        JumpNextFootnote,
        JumpPrevFootnote,
        JumpFootnoteAnchor,
        JumpNextBookmark,
        JumpPrevBookmark
    ]
);

/// The Tools menu's jumps to tables, footnotes and bookmarks.
pub(crate) fn menu(cx: &App) -> MenuItem {
    let label = |key: &str| Docs::text(cx, key, &[]);
    MenuItem::submenu(Menu::new(label("doc.nav.jump")).items([
        MenuItem::action(label("doc.nav.next_table"), JumpNextTable),
        MenuItem::action(label("doc.nav.prev_table"), JumpPrevTable),
        MenuItem::separator(),
        MenuItem::action(label("doc.nav.next_footnote"), JumpNextFootnote),
        MenuItem::action(label("doc.nav.prev_footnote"), JumpPrevFootnote),
        MenuItem::action(label("doc.nav.footnote_anchor"), JumpFootnoteAnchor),
        MenuItem::separator(),
        MenuItem::action(label("doc.nav.next_bookmark"), JumpNextBookmark),
        MenuItem::action(label("doc.nav.prev_bookmark"), JumpPrevBookmark),
    ]))
}

/// Binds the jumps and the paragraph moves on `root`.
pub(crate) fn bind(root: Div, cx: &mut Context<Docs>) -> Div {
    let root = root
        .on_action(cx.listener(|docs, _: &MoveParagraphUp, _, cx| {
            docs.run_active("paragraph.move_up", &[], cx)
        }))
        .on_action(cx.listener(|docs, _: &MoveParagraphDown, _, cx| {
            docs.run_active("paragraph.move_down", &[], cx)
        }));
    let root = jumps::<JumpNextTable>(root, "table.next", cx);
    let root = jumps::<JumpPrevTable>(root, "table.previous", cx);
    let root = jumps::<JumpNextFootnote>(root, "note.next", cx);
    let root = jumps::<JumpPrevFootnote>(root, "note.previous", cx);
    let root = jumps::<JumpFootnoteAnchor>(root, "note.anchor", cx);
    let root = jumps::<JumpNextBookmark>(root, "bookmark.next", cx);
    jumps::<JumpPrevBookmark>(root, "bookmark.previous", cx)
}

/// Binds action `A` to jump `id`.
fn jumps<A: Action>(root: Div, id: &'static str, cx: &mut Context<Docs>) -> Div {
    root.on_action(cx.listener(move |docs, _: &A, _, cx| docs.jump_by(id, cx)))
}

impl Docs {
    /// Runs jump `id`; Back returns once the cursor moved.
    fn jump_by(&mut self, id: &'static str, cx: &mut Context<Self>) {
        let free = self.locked(cx).is_none();
        let Some(tab) = self.active_tab().filter(|_| free).map(|tab| tab.id) else {
            return self.no_document(cx);
        };
        log::info!("doc: jumps by {id}");
        let left = self.place(cx);
        self.write_in(
            tab,
            move |worker, doc| match worker.run(doc, id, &[]) {
                Err(error) if ely_lok::is_refused(&error) => Ok(false),
                done => done.map(|()| true),
            },
            // A jump edits nothing.
            |_| false,
            move |docs, moved, _, cx| match moved {
                Ok(true) => docs.left(left, cx),
                Ok(false) => {
                    let text = Docs::text(cx, "doc.nav.nowhere", &[]);
                    docs.toast(text, Severity::Info, cx);
                }
                Err(error) => docs.engine_failed(&error.to_string(), cx),
            },
            cx,
        );
    }

    /// Lets Back return to `place`, once for quick jumps.
    fn left(&mut self, place: Option<(u64, Place)>, cx: &mut Context<Self>) {
        self.back
            .extend(place.filter(|place| self.back.last() != Some(place)));
        cx.notify();
    }
}
