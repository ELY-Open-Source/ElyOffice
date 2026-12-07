//! ElyShow's one open dialog.

use ely_gpui_component::{forms::TextInput, primitives::Severity};
use ely_office::prelude::*;
use gpui::{App, Context, Entity, IntoElement as _};

use crate::deck::Deck;

mod seen;
pub use seen::Seen;

/// What the open dialog asks.
pub enum Dialog {
    New(crate::new::Choosing),
    Table {
        tab: u64,
        seen: Seen,
        columns: u16,
        rows: u16,
    },
    Chart(Box<crate::chart::Editing>),
    /// A new comment, or an edit of one.
    Remark {
        tab: u64,
        seen: Seen,
        edit: Option<String>,
        field: Entity<TextInput>,
    },
    /// The words and address of a new hyperlink.
    Link {
        tab: u64,
        seen: Seen,
        text: Entity<TextInput>,
        url: Entity<TextInput>,
    },
    Show(crate::slideshow::start::Starting),
    Output(crate::output::Output),
    Check(Vec<crate::check::Finding>),
    Scoreboard(crate::slideshow::scoreboard::dialog::Picking),
    Timer(crate::slideshow::timer::dialog::Setting),
}

impl Dialog {
    /// Whether it serves tab `id`, in front if `active`.
    pub(crate) fn about(&self, id: u64, active: bool) -> bool {
        match self {
            Dialog::Table { tab, .. } | Dialog::Remark { tab, .. } | Dialog::Link { tab, .. } => {
                *tab == id
            }
            Dialog::Output(output) => output.tab == id,
            Dialog::Chart(editing) => editing.tab == id,
            Dialog::Scoreboard(picking) => picking.tab == id,
            Dialog::Timer(setting) => setting.tab == id,
            Dialog::New(_) => false,
            Dialog::Show(_) | Dialog::Check(_) => active,
        }
    }
}

/// Changes the open dialog's state.
pub(crate) fn edit(
    this: &Entity<Deck>,
    cx: &mut App,
    change: impl FnOnce(&mut Dialog, &mut Context<Deck>),
) {
    this.update(cx, |deck, cx| {
        if let Some(mut dialog) = deck.dialog.take() {
            change(&mut dialog, cx);
            deck.dialog = Some(dialog);
        }
        cx.notify();
    });
}

impl Deck {
    /// Opens `dialog`, or hands it back while another is open.
    pub(crate) fn open_dialog(
        &mut self,
        dialog: Dialog,
        cx: &mut Context<Self>,
    ) -> Result<(), Box<Dialog>> {
        if self.dialog.is_some() {
            let text = Deck::text(cx, "show.dialog.busy", &[]);
            self.toast(text, Severity::Warning, cx);
            return Err(Box::new(dialog));
        }
        self.dialog = Some(dialog);
        cx.notify();
        Ok(())
    }

    /// A read that will open a dialog; earlier ones lapse.
    pub fn ask_dialog(&mut self) -> u64 {
        self.dialog_asked += 1;
        self.dialog_asked
    }

    /// A dialog or tab change ends earlier asks.
    pub(crate) fn watch_dialogs(&mut self) {
        let now = (
            self.dialog.as_ref().map(std::mem::discriminant),
            self.core.active(),
        );
        if self.dialog_seen != now {
            self.dialog_seen = now;
            self.dialog_asked += 1;
        }
    }

    /// Whether read `asked` still stands; `open_dialog` checks the rest.
    pub fn dialog_due(&self, asked: u64, id: u64) -> bool {
        self.dialog_asked == asked && self.core.active() == Some(id)
    }

    /// Reads tab `tab` for dialog `asked`, once its input lands.
    pub(crate) fn read_for_dialog<T: Send + 'static>(
        &mut self,
        (tab, asked): (u64, u64),
        read: impl FnOnce(&mut ely_lok::Worker, &ely_lok::Doc) -> std::io::Result<T> + Send + 'static,
        then: impl FnOnce(&mut Self, (ely_lok::Doc, T), &mut gpui::Window, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) {
        if !self.dialog_due(asked, tab) {
            return log::info!("show: dialog {asked} for tab {tab} is no longer due");
        }
        if !self.settled(tab, cx) {
            return self.when_settled(tab, move |deck, _, cx| {
                deck.read_for_dialog((tab, asked), read, then, cx)
            });
        }
        self.read_in(
            tab,
            move |worker, doc| Ok((worker.now(doc)?, read(worker, doc)?)),
            move |deck, done, window, cx| match done {
                Ok(_) if !deck.dialog_due(asked, tab) => {
                    log::info!("show: dialog {asked} for tab {tab} came late")
                }
                Ok(seen) => then(deck, seen, window, cx),
                Err(error) => deck.engine_failed(&format!("a dialog's read: {error}"), cx),
            },
            cx,
        );
    }

    /// Runs `then` while tab `tab` stands as dialog read `read`.
    pub(crate) fn if_unchanged(
        &mut self,
        (tab, read): (u64, ely_lok::Doc),
        then: impl FnOnce(&mut Self, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) {
        if !self.settled(tab, cx) {
            return self.when_settled(tab, move |deck, _, cx| {
                deck.if_unchanged((tab, read), then, cx)
            });
        }
        self.read_in(
            tab,
            move |worker, doc| Ok(worker.now(doc)? == read),
            move |deck, same, _, cx| match same {
                Ok(true) => then(deck, cx),
                Ok(false) => {
                    log::warn!("show: tab {tab} changed under its dialog; nothing applied");
                    let text = Deck::text(cx, "office.error.changed", &[]);
                    deck.toast(text, Severity::Warning, cx)
                }
                Err(error) => deck.engine_failed(&format!("a dialog's check: {error}"), cx),
            },
            cx,
        );
    }

    /// The open dialog, drawn.
    pub fn dialog_element(&mut self, cx: &mut Context<Self>) -> Option<gpui::AnyElement> {
        if matches!(self.dialog, Some(Dialog::New(_))) {
            return self.new_dialog(cx);
        }
        Some(match self.dialog.as_ref()? {
            Dialog::New(_) => unreachable!("drawn above"),
            Dialog::Table { columns, rows, .. } => self.table_dialog((*columns, *rows), cx),
            Dialog::Chart(editing) => self.chart_dialog(editing, cx),
            Dialog::Remark {
                tab,
                seen,
                edit,
                field,
            } => self.remark_dialog((*tab, seen.clone()), edit, field, cx),
            Dialog::Link { text, url, .. } => self.link_dialog((text, url), cx),
            Dialog::Show(starting) => self.show_dialog(starting, cx),
            Dialog::Check(found) => self.check_dialog(found, cx),
            Dialog::Scoreboard(picking) => self.scoreboard_dialog(picking, cx),
            Dialog::Timer(setting) => self.timer_dialog(setting, cx),
            Dialog::Output(output) => {
                let closing = cx.entity();
                let dismiss = move |_: &mut gpui::Window, cx: &mut App| {
                    closing.update(cx, |deck, cx| {
                        deck.dialog = None;
                        cx.notify();
                    })
                };
                crate::output::output_dialog(cx.entity(), output, dismiss, cx).into_any_element()
            }
        })
    }
}
