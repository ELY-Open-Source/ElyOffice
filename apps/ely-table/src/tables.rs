//! Named tables: list, rename, and insert a column reference.

use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    data_display::DescriptionList,
    forms::{Choice, Input, Select, TextInput},
    overlays::Dialog as Card,
};
use ely_lok::sheet::{self, Table};
use ely_office::prelude::*;
use gpui::{
    App, AppContext as _, Context, Div, Entity, InteractiveElement as _, ParentElement as _,
    Styled as _, Window, actions, div,
};

use crate::book::Book;
use crate::dialog::Dialog;

actions!(table, [ListTables]);

pub fn bind(root: Div, cx: &mut Context<Book>) -> Div {
    root.on_action(cx.listener(|book, _: &ListTables, _, cx| book.ask_tables(cx)))
}

/// The tables dialog's rename field.
pub struct TableFields {
    pub name: Entity<TextInput>,
}

impl Book {
    /// Lists the workbook's tables.
    pub(crate) fn ask_tables(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.core.active() else {
            return self.warn_key("command.blocked.no_document", cx);
        };
        self.tables_in(id, cx);
    }

    fn tables_in(&mut self, id: u64, cx: &mut Context<Self>) {
        if !self.settled(id, cx) {
            return self.when_settled(id, move |book, _, cx| book.tables_in(id, cx));
        }
        self.ask_in(
            id,
            sheet::read_tables,
            move |book, read, window, cx| match read {
                Err(error) => book.engine_failed(&error.to_string(), cx),
                Ok(tables) if tables.is_empty() => book.warn_key("table.tables.none", cx),
                Ok(tables) => {
                    let name = cx.new(|cx| TextInput::new(window, cx));
                    name.update(cx, |name, cx| name.set_text(tables[0].name.clone(), cx));
                    book.open_dialog(Dialog::Tables {
                        tab: id,
                        tables,
                        chosen: 0,
                        column: 0,
                        fields: Box::new(TableFields { name }),
                    });
                    cx.notify();
                }
            },
            cx,
        );
    }

    /// Selects table `index` and shows its name.
    pub(crate) fn choose_table(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(Dialog::Tables {
            tables,
            chosen,
            column,
            fields,
            ..
        }) = &mut self.dialog
            && let Some(table) = tables.get(index)
        {
            *chosen = index;
            *column = 0;
            let text = table.name.clone();
            fields.name.update(cx, |name, cx| name.set_text(text, cx));
        }
        cx.notify();
    }

    /// Selects column `index` of the chosen table.
    pub(crate) fn choose_column(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(Dialog::Tables { column, .. }) = &mut self.dialog {
            *column = index;
        }
        cx.notify();
    }

    /// Jumps to the chosen table.
    pub(crate) fn go_table(&mut self, cx: &mut Context<Self>) {
        let Some(Dialog::Tables {
            tab,
            tables,
            chosen,
            ..
        }) = self.dialog.take()
        else {
            return;
        };
        if let Some(table) = tables.get(chosen) {
            self.core.set_active(Some(tab));
            self.run_in(Some(tab), "cell.goto", &[&table.span()], cx);
        }
        cx.notify();
    }

    /// Writes `=Table[Column]` in the current cell.
    pub(crate) fn insert_table_ref(&mut self, cx: &mut Context<Self>) {
        let Some(Dialog::Tables {
            tab,
            tables,
            chosen,
            column,
            ..
        }) = self.dialog.take()
        else {
            return;
        };
        let Some(table) = tables.get(chosen) else {
            return;
        };
        let Some(header) = table.headers.get(column) else {
            return;
        };
        let formula = format!("={}", sheet::reference(&table.name, header));
        self.run_in(Some(tab), "cell.enter", &[&formula], cx);
        cx.notify();
    }

    /// Renames the chosen table.
    pub(crate) fn rename_table(&mut self, cx: &mut Context<Self>) {
        let Some(Dialog::Tables {
            tab,
            tables,
            chosen,
            fields,
            ..
        }) = &self.dialog
        else {
            return;
        };
        let tab = *tab;
        let Some(table) = tables.get(*chosen) else {
            return;
        };
        let old = table.name.clone();
        let new = fields.name.read(cx).text().trim().to_string();
        if new == old {
            return;
        }
        if !sheet::valid_name(&new) {
            return self.warn_key("table.tables.bad_name", cx);
        }
        self.dialog = None;
        self.name_in(tab, "table.rename", vec![old, new], cx);
        cx.notify();
    }

    /// Runs `id`, which names a table; says why it cannot.
    pub(crate) fn name_in(
        &mut self,
        tab: u64,
        id: &'static str,
        values: Vec<String>,
        cx: &mut Context<Self>,
    ) {
        // The range holds only where it was read.
        let at = self.read_at(tab, cx);
        self.write_in(
            tab,
            move |worker, doc| {
                let values: Vec<&str> = values.iter().map(String::as_str).collect();
                worker.run(at.as_ref().unwrap_or(doc), id, &values)
            },
            std::io::Result::is_ok,
            |book, done, _, cx| match done {
                Ok(()) => {}
                Err(error) if ely_lok::is_refused(&error) => {
                    book.warn_key("table.tables.refused", cx)
                }
                Err(error) => book.engine_failed(&error.to_string(), cx),
            },
            cx,
        );
    }
}

pub fn tables_dialog(
    this: Entity<Book>,
    (tables, chosen, column, fields): (&[Table], usize, usize, &TableFields),
    dismiss: impl Fn(&mut Window, &mut App) + 'static,
    cx: &App,
) -> Card {
    let label = |key: &str| Book::text(cx, key, &[]);
    let picked = this.clone();
    let list = Select::new(
        "table-tables-pick",
        tables.iter().enumerate().map(|(index, table)| {
            Choice::new(
                index.to_string(),
                format!("{} ({})", table.name, table.span()),
            )
        }),
    )
    .label(label("table.tables.name"))
    .selected(chosen.to_string())
    .on_change(move |value, _, cx| {
        let Ok(index) = value.parse::<usize>() else {
            return;
        };
        picked.update(cx, |book, cx| book.choose_table(index, cx));
    });
    let columns = this.clone();
    let headers = tables
        .get(chosen)
        .map(|table| table.headers.as_slice())
        .unwrap_or(&[]);
    let column_pick = Select::new(
        "table-tables-column",
        headers
            .iter()
            .enumerate()
            .map(|(index, header)| Choice::new(index.to_string(), header.clone())),
    )
    .label(label("table.tables.column"))
    .selected(column.to_string())
    .on_change(move |value, _, cx| {
        let Ok(index) = value.parse::<usize>() else {
            return;
        };
        columns.update(cx, |book, cx| book.choose_column(index, cx));
    });
    let rows = DescriptionList::new()
        .item(label("table.tables.name"), list)
        .item(
            label("table.tables.rename"),
            div().w_full().max_w_64().child(Input::new(&fields.name)),
        )
        .item(label("table.tables.column"), column_pick);
    let go = this.clone();
    let insert = this.clone();
    let rename = this.clone();
    let rename_label = label("table.tables.rename");
    let goto_label = label("table.tables.goto");
    let insert_label = label("table.tables.insert");
    Card::new("table-tables", label("table.tables.title"), dismiss)
        .child(rows)
        .action(ely_office::cancel(cx))
        .action(move |_| {
            let rename = rename.clone();
            Button::new("table-tables-rename", rename_label.clone()).on_click(move |_, _, cx| {
                rename.update(cx, |book, cx| book.rename_table(cx));
            })
        })
        .action(move |_| {
            let go = go.clone();
            Button::new("table-tables-go", goto_label.clone()).on_click(move |_, _, cx| {
                go.update(cx, |book, cx| book.go_table(cx));
            })
        })
        .action(move |_| {
            let insert = insert.clone();
            Button::new("table-tables-insert", insert_label.clone())
                .variant(ButtonVariant::Primary)
                .on_click(move |_, _, cx| {
                    insert.update(cx, |book, cx| book.insert_table_ref(cx));
                })
        })
}
