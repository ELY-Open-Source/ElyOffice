//! Format as Table (Ctrl+T): banded rows, header style, total row.

use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    data_display::DescriptionList,
    forms::{Choice, Input, Select, Switch, TextInput},
    overlays::Dialog as Card,
};
use ely_lok::sheet::{self, Selection, address};
use ely_office::prelude::*;
use gpui::{
    App, AppContext as _, Context, Div, Entity, InteractiveElement as _, ParentElement as _,
    Styled as _, Window, actions, div,
};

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
            move |book, picked, _, window, cx| {
                book.name_table_style(id, picked, window, cx);
            },
            cx,
        );
    }

    /// Opens Format as Table; a blank name takes the next.
    fn name_table_style(
        &mut self,
        id: u64,
        picked: ely_lok::sheet::Selection,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let name = cx.new(|cx| TextInput::new(window, cx));
        self.ask_in(
            id,
            |worker, doc| {
                let names = sheet::names(&worker.values(doc, sheet::NAMES)?)?;
                Ok(sheet::next_name(&sheet::read_tables(worker, doc)?, &names))
            },
            move |book, read, _, cx| {
                let next = match read {
                    Ok(next) => next,
                    Err(error) => return book.engine_failed(&error.to_string(), cx),
                };
                name.update(cx, |name, cx| name.set_placeholder(next, cx));
                book.open_dialog(Dialog::TableStyle {
                    tab: id,
                    picked,
                    preset: 0,
                    header: true,
                    total_row: false,
                    name,
                });
                cx.notify();
            },
            cx,
        );
    }

    /// Applies the preset as one kernel command, one undo step.
    pub(crate) fn table_style_asked(&mut self, cx: &mut Context<Self>) {
        let Some(Dialog::TableStyle { header, name, .. }) = &self.dialog else {
            return;
        };
        let header = *header;
        let wanted = name.read(cx).text().trim().to_string();
        if !wanted.is_empty() && !sheet::valid_name(&wanted) {
            return self.warn_key("table.tables.bad_name", cx);
        }
        if !wanted.is_empty() && !header {
            return self.warn_key("table.tables.need_header", cx);
        }
        let Some(Dialog::TableStyle {
            tab,
            picked,
            preset,
            header,
            total_row,
            name: _,
        }) = self.dialog.take()
        else {
            return;
        };
        let Some((c0, r0, c1, r1)) = picked.area else {
            return;
        };
        let (_, header_fill, band_fill, header_text) = PRESETS[preset];
        let style = format!(
            "{header_fill},{band_fill},{header_text},{}",
            u8::from(header)
        );
        let total = if total_row {
            Book::text(cx, "table.style_preset.total", &[]).to_string()
        } else {
            String::new()
        };
        log::info!(
            "table: format as table, preset {preset}, header {header}, total row {total_row}"
        );
        let span = span_ref(c0, r0, c1, r1);
        if wanted.is_empty() {
            return self.run_in(Some(tab), "table.style", &[&span, &style, &total, ""], cx);
        }
        self.name_in(tab, "table.style", vec![span, style, total, wanted], cx);
    }
}

pub fn table_style_dialog(
    this: Entity<Book>,
    (picked, preset, header, total_row, name): (&Selection, usize, bool, bool, &Entity<TextInput>),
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
        .item(
            label("table.style_preset.name"),
            div().w_full().max_w_64().child(Input::new(name)),
        )
        .item(label("table.style_preset.theme"), style)
        .item(label("table.data.header"), header_switch)
        .item(label("table.style_preset.total_row"), total_switch);
    let go = label("table.style_preset.apply");
    Card::new("table-style", label("table.style_preset.title"), dismiss)
        .detail(Book::text(
            cx,
            "table.pivot.source",
            &[("range", &picked.range)],
        ))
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

    use super::span_ref;
    use crate::dialog::Dialog;
    use crate::tests::{book, settle, update};

    #[test]
    fn spans_format_as_excel() {
        assert_eq!(span_ref(0, 0, 2, 4), "A1:C5");
        assert_eq!(span_ref(1, 2, 1, 2), "B3");
    }

    #[test]
    fn format_as_table_adds_a_subtotal_row_undone_in_one_step() {
        let dir = tempfile::tempdir().expect("a temp dir");
        let mut cx = TestAppContext::single();
        let Some((_, book)) = book(&mut cx, dir.path()) else {
            eprintln!("SKIP: no LOK build");
            return;
        };
        update(&mut cx, &book, |book, cx| book.new_blank(cx));
        settle(&cx, |app| {
            book.read(app).active_tab().is_some_and(|tab| {
                tab.view.read(app).settled() && !tab.extra.sheets.list.is_empty()
            })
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
            book.read(app).active_tab().is_some_and(|tab| {
                tab.view.read(app).settled() && tab.view.read(app).cell().address == "A1"
            })
        });
        update(&mut cx, &book, |book, cx| book.ask_table_style(cx));
        settle(&cx, |app| {
            matches!(book.read(app).dialog, Some(Dialog::TableStyle { .. }))
        });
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
                    && view
                        .cell()
                        .formula
                        .to_ascii_uppercase()
                        .contains("SUBTOTAL(109")
            })
        });
        update(&mut cx, &book, |book, cx| {
            book.run_active("edit.undo", &[], cx);
            book.run_active("cell.goto", &["B3"], cx);
            book.run_active("cell.goto", &["B4"], cx);
        });
        settle(&cx, |app| {
            book.read(app).active_tab().is_some_and(|tab| {
                let view = tab.view.read(app);
                view.settled() && view.cell().address == "B4" && view.cell().formula.is_empty()
            })
        });
    }
}
