//! External plain-text paste values and TSV parsing.

use ely_gpui_component::primitives::Severity;
use ely_lok::sheet::range;
use ely_office::prelude::*;
use ely_platform::clipboard::{self, Clip};
use gpui::Context;

use crate::book::Book;

/// Splits clipboard text into a rectangular grid of literal values.
pub(crate) fn parse_plain_tsv(text: &str) -> Vec<Vec<String>> {
    let normalized = text.replace("\r\n", "\n");
    let trimmed = normalized.trim_end_matches('\n');
    if trimmed.is_empty() {
        return Vec::new();
    }
    let raw: Vec<Vec<String>> = trimmed
        .split('\n')
        .map(|line| {
            line.split('\t')
                .map(|cell| {
                    // Escape leading `=` so text stays literal.
                    if cell.starts_with('=') { format!("'{cell}") } else { cell.to_string() }
                })
                .collect()
        })
        .collect();
    let width = raw.iter().map(Vec::len).max().unwrap_or(0);
    if width == 0 {
        return Vec::new();
    }
    raw.into_iter()
        .map(|mut row| {
            row.resize(width, String::new());
            row
        })
        .collect()
}

impl Book {
    /// Pastes plain clipboard text as values into the active cell.
    pub(crate) fn paste_plain_values(&mut self, tab: u64, text: String, cx: &mut Context<Self>) {
        let rows = parse_plain_tsv(&text);
        if rows.is_empty() {
            return;
        }
        let (height, width) = (rows.len(), rows[0].len());
        let json_rows = range::rows_json(&rows);
        log::info!("table: paste plain values {height}x{width}");
        if height == 1 && width == 1 {
            let value = rows[0][0].clone();
            return self.run_in(Some(tab), "cell.enter", &[&value], cx);
        }
        self.write_in(
            tab,
            move |worker, doc| {
                let sheets = doc.sheets(worker)?;
                let sheet_name = sheets.list.get(sheets.current).map(|s| s.name.as_str()).unwrap_or("");
                let picked = ely_lok::sheet::selected_range(&worker.values(doc, ely_lok::sheet::SELECTED)?)?;
                let anchor = picked
                    .and_then(|s| s.range.split(':').next().map(str::to_string))
                    .unwrap_or_else(|| format!("{sheet_name}!A1"));
                let query = range::target_query(&anchor, height, width);
                if let Ok(json) = worker.values(doc, &query)
                    && let Ok(Ok(target)) = range::target(&json)
                {
                    return worker.run(doc, "range.set", &[&target, &json_rows]);
                }
                worker.run(doc, "cell.enter", &[&rows[0][0]])
            },
            |book, done, _, cx| {
                if let Err(error) = done {
                    book.engine_failed(&error.to_string(), cx);
                }
            },
            cx,
        );
    }

    /// Reads clipboard and runs a Paste Special command.
    pub(crate) fn paste_special_in(&mut self, tab: u64, id: &'static str, cx: &mut Context<Self>) {
        if !self.settled(tab, cx) {
            return self.when_settled(tab, move |book, _, cx| book.paste_special_in(tab, id, cx));
        }
        let Some(view) = self.tab(tab).map(|tab| tab.view.clone()) else {
            return;
        };
        let clip = match clipboard::read() {
            Ok(clip) => clip,
            Err(error) => {
                let text = Book::text(cx, "table.data.clipboard", &[("error", &format!("{error:#}"))]);
                return self.toast(text, Severity::Danger, cx);
            }
        };
        let internal = matches!(&clip, Some(Clip::Html { html, .. }) if view.read(cx).holds_copy(html));
        if internal {
            log::info!("table: {id}");
            view.update(cx, |view, _| view.paste_only(id));
            return;
        }
        if id == "paste.values" {
            let plain = match clip {
                Some(Clip::Text(text)) if !text.is_empty() => Some(text),
                Some(Clip::Html { text, .. }) if !text.is_empty() => Some(text),
                _ => None,
            };
            if let Some(text) = plain {
                return self.paste_plain_values(tab, text, cx);
            }
        }
        self.warn_key("table.data.paste_foreign", cx);
    }
}

#[cfg(test)]
mod tests {
    use ely_gpui_component::theme::Theme;
    use ely_office::prelude::*;
    use gpui::{Modifiers, MouseButton, TestAppContext};

    use super::parse_plain_tsv;
    use crate::dialog::Dialog;
    use crate::tests::{book, drawn, settle, update};

    #[test]
    fn plain_tsv_pads_rows_and_escapes_formulas() {
        let rows = parse_plain_tsv("10\t=SUM(A1)\r\n20\n");
        assert_eq!(
            rows,
            vec![
                vec!["10".to_string(), "'=SUM(A1)".to_string()],
                vec!["20".to_string(), String::new()],
            ]
        );
        assert!(parse_plain_tsv("").is_empty());
    }

    #[test]
    fn paste_formats_transpose_and_sheet_double_click_work() {
        let dir = tempfile::tempdir().expect("a temp dir");
        let mut cx = TestAppContext::single();
        let Some((_, book)) = book(&mut cx, dir.path()) else {
            eprintln!("SKIP: no LOK build");
            return;
        };
        update(&mut cx, &book, |book, cx| book.new_blank(cx));
        settle(&cx, |app| {
            book.read(app).active_tab().is_some_and(|tab| tab.view.read(app).settled() && !tab.extra.sheets.list.is_empty())
        });
        update(&mut cx, &book, |book, cx| {
            book.run_active("cell.goto", &["A1"], cx);
            book.run_active("cell.enter", &["10"], cx);
            book.run_active("format.bold", &[], cx);
            book.run_active("cell.goto", &["B1"], cx);
            book.run_active("cell.enter", &["20"], cx);
            book.run_active("cell.goto", &["A1"], cx);
        });
        settle(&cx, |app| {
            book.read(app).active_tab().is_some_and(|tab| {
                let view = tab.view.read(app);
                view.settled() && view.cell().address == "A1" && view.state(".uno:Bold") == Some("true")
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
        // Copy A1:B1 and transpose onto A3:A4.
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
        // Double-click sheet tab strip opens the rename dialog.
        let mut shown = drawn(&mut cx, &book);
        shown.update(|window, app| {
            Theme::update(app, |theme| theme.reduced_motion = true);
            book.update(app, |book, cx| book.own_window(window, cx));
        });
        for _ in 0..3 {
            shown.update(|window, _| window.refresh());
            shown.run_until_parked();
        }
        let strip = shown.debug_bounds("table-sheet-tabs").expect("sheet tabs");
        shown.simulate_mouse_move(strip.center(), None, Modifiers::none());
        shown.simulate_event(gpui::MouseDownEvent {
            button: MouseButton::Left,
            position: strip.center(),
            modifiers: Modifiers::none(),
            click_count: 2,
            first_mouse: false,
        });
        shown.simulate_mouse_up(strip.center(), MouseButton::Left, Modifiers::none());
        shown.run_until_parked();
        assert!(cx.update(|app| matches!(book.read(app).dialog, Some(Dialog::Rename { .. }))));
    }
}
