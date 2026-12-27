//! The Cells menu: rows, columns, merges, sizes, freeze (TABLE-02).

use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    forms::TextInput,
    overlays::{Dialog as Card, PromptDialog},
    primitives::Severity,
};
use ely_lok::sheet;
use ely_office::prelude::*;
use gpui::{
    App, AppContext as _, Context, Div, Entity, InteractiveElement as _, Menu, MenuItem, Window,
    actions,
};

use crate::book::Book;
use crate::dialog::Dialog;

actions!(
    table,
    [
        RowsAbove,
        RowsBelow,
        ColumnsBefore,
        ColumnsAfter,
        InsertDown,
        InsertRight,
        DeleteRows,
        DeleteColumns,
        DeleteUp,
        DeleteLeft,
        Merge,
        Split,
        RowHeight,
        ColumnWidth,
        FitRows,
        FitColumns,
        HideRows,
        ShowRows,
        HideColumns,
        ShowColumns,
        Freeze
    ]
);

pub fn menu(cx: &App) -> Menu {
    let label = |key: &str| Book::text(cx, key, &[]);
    Menu::new(label("menu.cells")).items([
        MenuItem::action(label("table.cells.rows_above"), RowsAbove),
        MenuItem::action(label("table.cells.rows_below"), RowsBelow),
        MenuItem::action(label("table.cells.columns_before"), ColumnsBefore),
        MenuItem::action(label("table.cells.columns_after"), ColumnsAfter),
        MenuItem::action(label("table.cells.insert_down"), InsertDown),
        MenuItem::action(label("table.cells.insert_right"), InsertRight),
        MenuItem::separator(),
        MenuItem::action(label("table.cells.delete_rows"), DeleteRows),
        MenuItem::action(label("table.cells.delete_columns"), DeleteColumns),
        MenuItem::action(label("table.cells.delete_up"), DeleteUp),
        MenuItem::action(label("table.cells.delete_left"), DeleteLeft),
        MenuItem::separator(),
        MenuItem::action(label("table.cells.merge"), Merge),
        MenuItem::action(label("table.cells.split"), Split),
        MenuItem::separator(),
        MenuItem::action(label("table.cells.row_height"), RowHeight),
        MenuItem::action(label("table.cells.column_width"), ColumnWidth),
        MenuItem::action(label("table.cells.fit_rows"), FitRows),
        MenuItem::action(label("table.cells.fit_columns"), FitColumns),
        MenuItem::separator(),
        MenuItem::action(label("table.cells.hide_rows"), HideRows),
        MenuItem::action(label("table.cells.show_rows"), ShowRows),
        MenuItem::action(label("table.cells.hide_columns"), HideColumns),
        MenuItem::action(label("table.cells.show_columns"), ShowColumns),
        MenuItem::separator(),
        MenuItem::action(label("table.cells.freeze"), Freeze),
    ])
}

/// Binds an action to a command with fixed values.
macro_rules! run {
    ($root:expr, $cx:expr, $action:ty, $id:literal $(, $value:literal)*) => {
        $root.on_action($cx.listener(|book, _: &$action, _, cx| {
            book.run_active($id, &[$($value),*], cx)
        }))
    };
}

pub fn bind(root: Div, cx: &mut Context<Book>) -> Div {
    let root = run!(root, cx, RowsAbove, "rows.insert_above");
    let root = run!(root, cx, RowsBelow, "rows.insert_below");
    let root = run!(root, cx, ColumnsBefore, "columns.insert_before");
    let root = run!(root, cx, ColumnsAfter, "columns.insert_after");
    let root = run!(root, cx, InsertDown, "cells.insert", "V");
    let root = run!(root, cx, InsertRight, "cells.insert", ">");
    let root = run!(root, cx, DeleteRows, "rows.delete");
    let root = run!(root, cx, DeleteColumns, "columns.delete");
    let root = run!(root, cx, DeleteUp, "cells.delete", "U");
    let root = run!(root, cx, DeleteLeft, "cells.delete", "L");
    let root = run!(root, cx, Split, "cells.split");
    let root = run!(root, cx, FitRows, "rows.optimal", "0");
    let root = run!(root, cx, FitColumns, "columns.optimal", "0");
    let root = run!(root, cx, HideRows, "rows.hide");
    let root = run!(root, cx, ShowRows, "rows.show");
    let root = run!(root, cx, HideColumns, "columns.hide");
    let root = run!(root, cx, ShowColumns, "columns.show");
    let root = run!(root, cx, Freeze, "view.freeze");
    root.on_action(cx.listener(|book, _: &Merge, _, cx| book.merge(book.core.active(), cx)))
        .on_action(cx.listener(|book, _: &RowHeight, _, cx| book.ask_size(false, cx)))
        .on_action(cx.listener(|book, _: &ColumnWidth, _, cx| book.ask_size(true, cx)))
}

/// The revision and marked ranges one read saw.
pub(crate) type Seen = (ely_lok::Doc, String);

/// The revision and selection, in one worker turn.
pub(crate) fn seen(worker: &mut ely_lok::Worker, doc: &ely_lok::Doc) -> std::io::Result<Seen> {
    Ok((
        worker.now(doc)?,
        sheet::marked(&worker.values(doc, sheet::MARKED)?)?,
    ))
}

/// `seen` and the marked ranges as numbers, from one read.
pub(crate) fn seen_marks(
    worker: &mut ely_lok::Worker,
    doc: &ely_lok::Doc,
) -> std::io::Result<(Seen, sheet::Marks)> {
    let now = worker.now(doc)?;
    let json = worker.values(doc, sheet::MARKED)?;
    Ok(((now, sheet::marked(&json)?), sheet::marked_ranges(&json)?))
}

impl Book {
    /// Merges; asks first when more than one cell holds data.
    pub(crate) fn merge(&mut self, id: Option<u64>, cx: &mut Context<Self>) {
        let Some(tab) = id.and_then(|id| self.tab(id)) else {
            return self.run_in(id, "cells.merge", &["false"], cx);
        };
        if !self.settled(tab.id, cx) {
            return self.when_settled(tab.id, move |book, _, cx| book.merge(id, cx));
        }
        let tab = tab.id;
        self.ask_in(
            tab,
            |worker, doc| {
                Ok((
                    seen(worker, doc)?,
                    sheet::selected_range(&worker.values(doc, sheet::SELECTED)?)?,
                ))
            },
            move |book, read, _, cx| match read {
                Ok((read, Some(selection))) if selection.filled > 1 => {
                    book.open_dialog(Dialog::Merge { tab, read });
                    cx.notify();
                }
                Ok((read, Some(_))) => {
                    book.run_read(tab, read, vec![("cells.merge", vec!["false".into()])], cx)
                }
                Ok((_, None)) => {
                    let text = Book::text(cx, "table.merge.several", &[]);
                    book.toast(text, Severity::Warning, cx);
                }
                Err(error) => book.engine_failed(&error.to_string(), cx),
            },
            cx,
        );
    }

    /// Runs `commands` unless the document or selection changed.
    pub(crate) fn run_read(
        &mut self,
        tab: u64,
        read: Seen,
        commands: Vec<(&'static str, Vec<String>)>,
        cx: &mut Context<Self>,
    ) {
        self.run_read_or(tab, read, commands, None, cx);
    }

    /// As `run_read`; a refusal says `refused`.
    pub(crate) fn run_read_or(
        &mut self,
        tab: u64,
        read: Seen,
        commands: Vec<(&'static str, Vec<String>)>,
        refused: Option<&'static str>,
        cx: &mut Context<Self>,
    ) {
        let id = commands.last().map_or("nothing", |(id, _)| *id);
        log::info!("table: runs {id} at a read selection");
        self.write_in(
            tab,
            move |worker, doc| {
                let now = seen(worker, doc)?;
                if now != read {
                    return Ok(false);
                }
                let values: Vec<Vec<&str>> = commands
                    .iter()
                    .map(|(_, values)| values.iter().map(String::as_str).collect())
                    .collect();
                let sent: Vec<(&str, &[&str])> = commands
                    .iter()
                    .zip(&values)
                    .map(|((id, _), values)| (*id, values.as_slice()))
                    .collect();
                // Addressed commands hold at the checked revision.
                worker.run_all(&now.0, &sent)?;
                Ok(true)
            },
            ely_office::wrote_if,
            move |book, ran, _, cx| match ran {
                Ok(true) => {}
                Ok(false) => {
                    log::info!("table: tab {tab} changed since its read; no {id}");
                    let text = Book::text(cx, "office.error.changed", &[]);
                    book.toast(text, Severity::Warning, cx);
                }
                Err(error) => match refused.filter(|_| ely_lok::is_refused(&error)) {
                    Some(key) => book.warn_key(key, cx),
                    None => book.engine_failed(&error.to_string(), cx),
                },
            },
            cx,
        );
    }

    /// Sets the asked size, in 1/100 mm, in its workbook.
    pub(crate) fn size_asked(&mut self, size: i32, cx: &mut Context<Self>) {
        let Some(Dialog::Size {
            tab, column, read, ..
        }) = self.dialog.take()
        else {
            return;
        };
        let id = if column {
            "columns.width_selected"
        } else {
            "rows.height_selected"
        };
        self.run_read(tab, read, vec![(id, vec![size.to_string()])], cx);
    }

    pub(crate) fn ask_size(&mut self, column: bool, cx: &mut Context<Self>) {
        let Some(tab) = self.core.active() else {
            let text = Book::text(cx, "command.blocked.no_document", &[]);
            return self.toast(text, Severity::Warning, cx);
        };
        self.size_in(tab, column, cx);
    }

    /// The size dialog for tab `tab`, once its input lands.
    fn size_in(&mut self, tab: u64, column: bool, cx: &mut Context<Self>) {
        if !self.settled(tab, cx) {
            return self.when_settled(tab, move |book, _, cx| book.size_in(tab, column, cx));
        }
        self.ask_in(
            tab,
            seen,
            move |book, read, window, cx| match read {
                Ok(read) => {
                    let field = cx.new(|cx| TextInput::new(window, cx));
                    book.open_dialog(Dialog::Size {
                        tab,
                        column,
                        field,
                        read,
                    });
                    cx.notify();
                }
                Err(error) => book.engine_failed(&error.to_string(), cx),
            },
            cx,
        );
    }
}

/// Centimeters as 1/100 mm, within what the kernel takes.
fn hundredths(text: &str) -> Option<i32> {
    let centimeters: f64 = text.trim().replace(',', ".").parse().ok()?;
    let hundredths = (centimeters * 1000.0).round();
    (1.0..=65535.0)
        .contains(&hundredths)
        .then_some(hundredths as i32)
}

pub fn size_dialog(
    this: Entity<Book>,
    (column, field): (bool, &Entity<TextInput>),
    dismiss: impl Fn(&mut Window, &mut App) + 'static,
    cx: &App,
) -> PromptDialog {
    let title = Book::text(
        cx,
        if column {
            "table.size.column"
        } else {
            "table.size.row"
        },
        &[],
    );
    let bad = Book::text(cx, "table.size.bad", &[]);
    PromptDialog::new("table-size", title, field, dismiss)
        .label(Book::text(cx, "table.size.label", &[]))
        .submit(Book::text(cx, "table.size.apply", &[]))
        .check(move |text| hundredths(text).map(|_| ()).ok_or_else(|| bad.clone()))
        .on_submit(move |text, _, cx| {
            let size = hundredths(text).expect("checked");
            this.update(cx, |book, cx| book.size_asked(size, cx))
        })
}

pub fn merge_dialog(
    this: Entity<Book>,
    (tab, read): (u64, &Seen),
    dismiss: impl Fn(&mut Window, &mut App) + 'static,
    cx: &App,
) -> Card {
    let choice = |id: &'static str, key: &str, moves: &'static str, variant| {
        let (this, label, read) = (this.clone(), Book::text(cx, key, &[]), read.clone());
        move |_| {
            Button::new(id, label)
                .variant(variant)
                .on_click(move |_, _, cx| {
                    this.update(cx, |book, cx| {
                        book.dialog = None;
                        book.run_read(
                            tab,
                            read.clone(),
                            vec![("cells.merge", vec![moves.into()])],
                            cx,
                        );
                    })
                })
        }
    };
    Card::new(
        "table-merge",
        Book::text(cx, "table.merge.title", &[]),
        dismiss,
    )
    .detail(Book::text(cx, "table.merge.detail", &[]))
    .action(ely_office::cancel(cx))
    .action(choice(
        "table-merge-keep",
        "table.merge.keep",
        "false",
        ButtonVariant::Secondary,
    ))
    .action(choice(
        "table-merge-move",
        "table.merge.move",
        "true",
        ButtonVariant::Primary,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes() {
        assert_eq!(hundredths("2.54"), Some(2540));
        assert_eq!(hundredths("1,5"), Some(1500));
        assert_eq!(hundredths("0"), None);
        assert_eq!(hundredths("70"), None, "past 65.535 cm");
        assert_eq!(hundredths("x"), None);
    }
}
