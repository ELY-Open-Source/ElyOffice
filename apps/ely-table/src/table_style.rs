//! Format as Table (Ctrl+T): banded rows, header style, total row.

use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    data_display::DescriptionList,
    forms::{Choice, Select, Switch},
    overlays::Dialog as Card,
};
use ely_lok::sheet::{Selection, address, column_name};
use ely_office::prelude::*;
use gpui::{App, Context, Div, Entity, InteractiveElement as _, ParentElement as _, Window, actions};

use crate::book::Book;
use crate::dialog::{Dialog, edit};

actions!(table, [FormatTable]);

/// Table style presets: key, header fill, band fill, text color.
pub(crate) const PRESETS: [(&str, u32, u32, u32); 4] = [
    ("table.style_preset.blue", 0x2563EB, 0xEFF6FF, 0xFFFFFF),
    ("table.style_preset.green", 0x16A34A, 0xF0FDF4, 0xFFFFFF),
    ("table.style_preset.slate", 0x334155, 0xF1F5F9, 0xFFFFFF),
    ("table.style_preset.amber", 0xD97706, 0xFFFBEB, 0xFFFFFF),
];

pub fn bind(root: Div, cx: &mut Context<Book>) -> Div {
    root.on_action(cx.listener(|book, _: &FormatTable, _, cx| book.ask_table_style(cx)))
}

/// Builds a SUBTOTAL(109, ...) sum formula for one column.
fn subtotal_formula(col: u32, start_row: u32, end_row: u32) -> String {
    let name = column_name(col);
    format!("=SUBTOTAL(109,{name}{}:{name}{})", start_row + 1, end_row + 1)
}

/// Formats an A1 range from zero-based inclusive coordinates.
fn span_ref(c0: u32, r0: u32, c1: u32, r1: u32) -> String {
    let from = address(c0, r0);
    if (c0, r0) == (c1, r1) {
        from
    } else {
        format!("{from}:{}", address(c1, r1))
    }
}

impl Book {
    /// Opens the table style dialog for the active block.
    pub(crate) fn ask_table_style(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.core.active() else {
            return self.warn_key("command.blocked.no_document", cx);
        };
        self.data_of(
            id,
            true,
            move |book, picked, _, _, cx| {
                book.open_dialog(Dialog::TableStyle {
                    tab: id,
                    picked,
                    preset: 0,
                    header: true,
                    total_row: false,
                });
                cx.notify();
            },
            cx,
        );
    }

    /// Applies the chosen table preset, filter, and optional total row.
    pub(crate) fn table_style_asked(&mut self, cx: &mut Context<Self>) {
        let Some(Dialog::TableStyle {
            tab,
            picked,
            preset,
            header,
            total_row,
        }) = self.dialog.take()
        else {
            return;
        };
        let Some((c0, r0, c1, r1)) = picked.area else {
            return;
        };
        let &(_, header_bg, band_bg, header_fg) = PRESETS.get(preset).unwrap_or(&PRESETS[0]);
        let header_bg = header_bg.to_string();
        let header_fg = header_fg.to_string();
        let band_bg = band_bg.to_string();
        let total_label = Book::text(cx, "table.style_preset.total", &[]).to_string();
        let data_start = if header { r0 + 1 } else { r0 };
        // Style header row.
        if header {
            let top = span_ref(c0, r0, c1, r0);
            self.run_in(Some(tab), "cell.goto", &[&top], cx);
            self.run_in(Some(tab), "cells.fill", &[&header_bg], cx);
            self.run_in(Some(tab), "cells.text_color", &[&header_fg], cx);
            self.run_in(Some(tab), "format.bold", &[], cx);
        }
        // Apply alternating row bands across data rows.
        for (offset, row) in (data_start..=r1).enumerate() {
            if offset % 2 == 1 {
                let row_ref = span_ref(c0, row, c1, row);
                self.run_in(Some(tab), "cell.goto", &[&row_ref], cx);
                self.run_in(Some(tab), "cells.fill", &[&band_bg], cx);
            }
        }
        // Optional Total row with SUBTOTAL formulas.
        let end_row = if total_row && data_start <= r1 {
            let total_r = r1 + 1;
            let first_cell = address(c0, total_r);
            self.run_in(Some(tab), "cell.goto", &[&first_cell], cx);
            self.run_in(Some(tab), "cell.enter", &[&total_label], cx);
            for col in (c0 + 1)..=c1 {
                let cell = address(col, total_r);
                let formula = subtotal_formula(col, data_start, r1);
                self.run_in(Some(tab), "cell.goto", &[&cell], cx);
                self.run_in(Some(tab), "cell.enter", &[&formula], cx);
            }
            let total_span = span_ref(c0, total_r, c1, total_r);
            self.run_in(Some(tab), "cell.goto", &[&total_span], cx);
            self.run_in(Some(tab), "format.bold", &[], cx);
            total_r
        } else {
            r1
        };
        let whole = span_ref(c0, r0, c1, end_row);
        self.run_in(Some(tab), "cell.goto", &[&whole], cx);
        self.run_in(Some(tab), "cells.borders_outer", &[], cx);
        if header {
            let filter_span = span_ref(c0, r0, c1, r1);
            self.run_in(Some(tab), "cell.goto", &[&filter_span], cx);
            self.run_in(Some(tab), "data.autofilter", &[], cx);
        }
    }
}

pub fn table_style_dialog(
    this: Entity<Book>,
    (picked, preset, header, total_row): (&Selection, usize, bool, bool),
    dismiss: impl Fn(&mut Window, &mut App) + 'static,
    cx: &App,
) -> Card {
    let label = |key: &str| Book::text(cx, key, &[]);
    let choices = PRESETS
        .iter()
        .enumerate()
        .map(|(at, (key, ..))| Choice::new(at.to_string(), label(key)));
    let picking = this.clone();
    let style = Select::new("table-style-preset", choices)
        .label(label("table.style_preset.theme"))
        .selected(preset.to_string())
        .on_change(move |value, _, cx| {
            let Ok(at) = value.parse::<usize>() else {
                return;
            };
            edit(&picking, cx, |dialog, _, _| {
                if let Dialog::TableStyle { preset, .. } = dialog {
                    *preset = at;
                }
            })
        });
    let toggling_header = this.clone();
    let header_switch = Switch::new("table-style-header", header)
        .label(label("table.data.header"))
        .on_change(move |on, _, cx| {
            edit(&toggling_header, cx, |dialog, _, _| {
                if let Dialog::TableStyle { header, .. } = dialog {
                    *header = on;
                }
            })
        });
    let toggling_total = this.clone();
    let total_switch = Switch::new("table-style-total", total_row)
        .label(label("table.style_preset.total_row"))
        .on_change(move |on, _, cx| {
            edit(&toggling_total, cx, |dialog, _, _| {
                if let Dialog::TableStyle { total_row, .. } = dialog {
                    *total_row = on;
                }
            })
        });
    let rows = DescriptionList::new()
        .item(label("table.style_preset.theme"), style)
        .item(label("table.data.header"), header_switch)
        .item(label("table.style_preset.total_row"), total_switch);
    let go = label("table.style_preset.apply");
    Card::new("table-style", label("table.style_preset.title"), dismiss)
        .detail(Book::text(cx, "table.pivot.source", &[("range", &picked.range)]))
        .child(rows)
        .action(ely_office::cancel(cx))
        .action(move |_| {
            Button::new("table-style-go", go)
                .variant(ButtonVariant::Primary)
                .on_click(move |_, _, cx| this.update(cx, |book, cx| book.table_style_asked(cx)))
        })
}

#[cfg(test)]
mod tests {
    use ely_office::prelude::*;
    use gpui::TestAppContext;

    use super::{span_ref, subtotal_formula};
    use crate::dialog::Dialog;
    use crate::tests::{book, settle, update};

    #[test]
    fn subtotal_and_span_format_as_excel() {
        assert_eq!(subtotal_formula(1, 1, 5), "=SUBTOTAL(109,B2:B6)");
        assert_eq!(span_ref(0, 0, 2, 4), "A1:C5");
        assert_eq!(span_ref(1, 2, 1, 2), "B3");
    }

    #[test]
    fn format_as_table_styles_headers_and_adds_subtotal_row() {
        let dir = tempfile::tempdir().expect("a temp dir");
        let mut cx = TestAppContext::single();
        let Some((_, book)) = book(&mut cx, dir.path()) else {
            eprintln!("SKIP: no LOK build");
            return;
        };
        update(&mut cx, &book, |book, cx| book.new_blank(cx));
        settle(&cx, |app| {
            book.read(app)
                .active_tab()
                .is_some_and(|tab| tab.view.read(app).settled() && !tab.extra.sheets.list.is_empty())
        });
        update(&mut cx, &book, |book, cx| {
            book.run_active("cell.goto", &["A1"], cx);
            book.run_active("cell.enter", &["Item"], cx);
            book.run_active("cell.goto", &["B1"], cx);
            book.run_active("cell.enter", &["Amount"], cx);
            book.run_active("cell.goto", &["A2"], cx);
            book.run_active("cell.enter", &["Pen"], cx);
            book.run_active("cell.goto", &["B2"], cx);
            book.run_active("cell.enter", &["10"], cx);
            book.run_active("cell.goto", &["A3"], cx);
            book.run_active("cell.enter", &["Book"], cx);
            book.run_active("cell.goto", &["B3"], cx);
            book.run_active("cell.enter", &["25"], cx);
            book.run_active("cell.goto", &["A1"], cx);
        });
        settle(&cx, |app| {
            book.read(app)
                .active_tab()
                .is_some_and(|tab| tab.view.read(app).settled() && tab.view.read(app).cell().address == "A1")
        });
        update(&mut cx, &book, |book, cx| book.ask_table_style(cx));
        settle(&cx, |app| matches!(book.read(app).dialog, Some(Dialog::TableStyle { .. })));
        update(&mut cx, &book, |book, cx| {
            if let Some(Dialog::TableStyle { total_row, .. }) = &mut book.dialog {
                *total_row = true;
            }
            book.table_style_asked(cx);
            book.run_active("cell.goto", &["B4"], cx);
        });
        settle(&cx, |app| {
            book.read(app).active_tab().is_some_and(|tab| {
                let view = tab.view.read(app);
                view.settled()
                    && view.cell().address == "B4"
                    && view.cell().formula.to_ascii_uppercase().contains("SUBTOTAL(109")
            })
        });
    }
}
