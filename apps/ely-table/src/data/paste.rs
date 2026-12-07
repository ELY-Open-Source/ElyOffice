//! Paste Special from this workbook's own copy.

use ely_office::prelude::*;
use gpui::Context;

use crate::book::Book;

impl Book {
    /// Paste Special in order; checked as it runs.
    pub(crate) fn paste_special_in(&mut self, tab: u64, id: &'static str, cx: &mut Context<Self>) {
        let Some(view) = self.tab(tab).map(|tab| tab.view.clone()) else {
            return;
        };
        log::info!("table: {id}");
        view.update(cx, |view, _| view.paste_only(id));
    }
}

#[cfg(test)]
mod tests {
    use ely_office::prelude::*;
    use gpui::TestAppContext;

    use crate::tests::{book, settle, update};

    #[test]
    fn paste_formats_and_transpose_over_content_and_past_a_selection_work() {
        let dir = tempfile::tempdir().expect("a temp dir");
        let mut cx = TestAppContext::single();
        let Some((_, book)) = book(&mut cx, dir.path()) else {
            eprintln!("SKIP: no LOK build");
            return;
        };
        if std::env::var_os("ELY_CLIPBOARD_TEST").is_none() {
            eprintln!("SKIP: set ELY_CLIPBOARD_TEST=1; this replaces the clipboard");
            return;
        }
        update(&mut cx, &book, |book, cx| book.new_blank(cx));
        settle(&cx, |app| {
            book.read(app).active_tab().is_some_and(|tab| {
                tab.view.read(app).settled() && !tab.extra.sheets.list.is_empty()
            })
        });
        update(&mut cx, &book, |book, cx| {
            for (cell, value) in [
                ("A1", "10"),
                ("B1", "20"),
                ("C1", "30"),
                ("A3", "old"),
                ("A4", "old"),
            ] {
                book.run_active("cell.goto", &[cell], cx);
                book.run_active("cell.enter", &[value], cx);
            }
            book.run_active("cell.goto", &["A1"], cx);
            book.run_active("format.bold", &[], cx);
        });
        settle(&cx, |app| {
            book.read(app).active_tab().is_some_and(|tab| {
                let view = tab.view.read(app);
                view.settled()
                    && view.cell().address == "A1"
                    && view.state(".uno:Bold") == Some("true")
            })
        });
        // Copy A1 and paste only formatting onto B1.
        update(&mut cx, &book, |book, cx| {
            if let Some(tab) = book.active_tab() {
                tab.view.clone().update(cx, |view, _| view.copy(false));
            }
            book.run_active("cell.goto", &["B1"], cx);
            book.run_active("paste.formats", &[], cx);
        });
        settle(&cx, |app| {
            book.read(app).active_tab().is_some_and(|tab| {
                let view = tab.view.read(app);
                view.settled()
                    && view.cell().address == "B1"
                    && view.cell().formula == "20"
                    && view.state(".uno:Bold") == Some("true")
            })
        });
        // Transpose A1:B1 onto A3:A4, which hold text: no question, overwritten.
        update(&mut cx, &book, |book, cx| {
            book.run_active("cell.goto", &["A1:B1"], cx);
            if let Some(tab) = book.active_tab() {
                tab.view.clone().update(cx, |view, _| view.copy(false));
            }
            book.run_active("cell.goto", &["A3"], cx);
            book.run_active("paste.transpose", &[], cx);
            book.run_active("cell.goto", &["A4"], cx);
        });
        settle(&cx, |app| {
            book.read(app).active_tab().is_some_and(|tab| {
                let view = tab.view.read(app);
                view.settled() && view.cell().address == "A4" && view.cell().formula == "20"
            })
        });
        // Three rows into two selected: all pasted, no question.
        update(&mut cx, &book, |book, cx| {
            book.run_active("cell.goto", &["A1:C1"], cx);
            if let Some(tab) = book.active_tab() {
                tab.view.clone().update(cx, |view, _| view.copy(false));
            }
            book.run_active("cell.goto", &["D1:D2"], cx);
            book.run_active("paste.transpose", &[], cx);
            book.run_active("cell.goto", &["D3"], cx);
        });
        settle(&cx, |app| {
            book.read(app).active_tab().is_some_and(|tab| {
                let view = tab.view.read(app);
                view.settled() && view.cell().address == "D3" && view.cell().formula == "30"
            })
        });
    }
}
