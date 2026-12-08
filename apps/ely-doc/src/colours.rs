//! Tracked changes coloured by reviser or by kind (#209).

use ely_office::prelude::*;
use ely_ui::settings::switches::{self, BY_KIND};
use gpui::{App, Context};

use crate::docs::Docs;

/// Insertion and deletion colours; empty paints by reviser.
pub(crate) fn wanted(cx: &App) -> [&'static str; 2] {
    if switches::on(BY_KIND, cx) {
        ["#2B6CB0", "#C53030"]
    } else {
        ["", ""]
    }
}

impl Docs {
    /// Tab `id`'s engine colours changes as chosen.
    pub(crate) fn follow_colours(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(view) = self.tab(id).map(|tab| tab.view.clone()) else {
            return;
        };
        let (by_kind, want) = (switches::on(BY_KIND, cx), wanted(cx));
        log::info!("doc: tab {id} colours changes by kind {by_kind}");
        if let Err(error) = view.update(cx, |view, _| view.run("track.colours", &want)) {
            self.engine_failed(&error.to_string(), cx);
        }
    }
}
