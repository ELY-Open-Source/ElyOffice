//! The Insert menu: pivot tables and charts (TABLE-10, 11).

use ely_gpui_component::forms::TextInput;
use ely_lok::sheet::{self, Chart, Layout, Pivot, Selection};
use ely_office::prelude::*;
use gpui::{
    App, AppContext as _, Context, Div, Entity, InteractiveElement as _, Menu, MenuItem, Window,
    actions,
};

use crate::book::Book;
use crate::dialog::Dialog;

mod dialogs;
pub use dialogs::{chart_dialog, pivot_dialog};

actions!(table, [MakePivot, RefreshPivot, DeletePivot, MakeChart]);

pub fn menu(cx: &App) -> Menu {
    let label = |key: &str| Book::text(cx, key, &[]);
    Menu::new(label("menu.insert")).items([
        MenuItem::action(label("table.pivot.make"), MakePivot),
        MenuItem::action(label("table.pivot.refresh"), RefreshPivot),
        MenuItem::action(label("table.pivot.delete"), DeletePivot),
        MenuItem::separator(),
        MenuItem::action(label("table.chart.make"), MakeChart),
        MenuItem::separator(),
        MenuItem::action(label("table.style_preset.menu"), crate::table_style::FormatTable),
    ])
}

pub fn bind(root: Div, cx: &mut Context<Book>) -> Div {
    root.on_action(cx.listener(|book, _: &MakePivot, _, cx| book.ask(Asked::Pivot, cx)))
        .on_action(cx.listener(|book, _: &RefreshPivot, _, cx| book.ask(Asked::Refresh, cx)))
        .on_action(cx.listener(|book, _: &DeletePivot, _, cx| book.ask(Asked::Delete, cx)))
        .on_action(cx.listener(|book, _: &MakeChart, _, cx| book.ask(Asked::Chart, cx)))
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Asked {
    Pivot,
    Refresh,
    Delete,
    Chart,
}

/// A chart dialog's text fields.
pub struct ChartFields {
    pub range: Entity<TextInput>,
    pub look: ely_office::chart::LookFields,
}

/// What the kernel holds where the user asked.
enum Found {
    Pivot(Option<Pivot>),
    Chart(Option<Chart>),
}

impl Book {
    pub(crate) fn ask(&mut self, asked: Asked, cx: &mut Context<Self>) {
        let Some(id) = self.core.active() else {
            return self.warn_key("command.blocked.no_document", cx);
        };
        self.ask_here(id, asked, cx);
    }

    /// Reads the pivot table or chart here, after input.
    fn ask_here(&mut self, id: u64, asked: Asked, cx: &mut Context<Self>) {
        if !self.settled(id, cx) {
            return self.when_settled(id, move |book, _, cx| book.ask_here(id, asked, cx));
        }
        self.ask_in(
            id,
            move |worker, doc| match asked {
                Asked::Chart => Ok(Found::Chart(sheet::chart(
                    &worker.values(doc, sheet::CHART)?,
                )?)),
                _ => Ok(Found::Pivot(sheet::pivot(
                    &worker.values(doc, sheet::PIVOT)?,
                )?)),
            },
            move |book, read, window, cx| match (asked, read) {
                (_, Err(error)) => book.engine_failed(&error.to_string(), cx),
                (Asked::Refresh, Ok(Found::Pivot(Some(_)))) => {
                    book.run_in(Some(id), "pivot.refresh", &[], cx)
                }
                (Asked::Delete, Ok(Found::Pivot(Some(_)))) => {
                    book.run_in(Some(id), "pivot.delete", &[], cx)
                }
                (Asked::Refresh | Asked::Delete, Ok(_)) => book.warn_key("table.pivot.none", cx),
                (_, Ok(Found::Pivot(Some(pivot)))) => {
                    let dest = cx.new(|cx| TextInput::new(window, cx));
                    book.open_dialog(Dialog::Pivot {
                        tab: id,
                        source: pivot.source,
                        fields: pivot.fields,
                        layout: pivot.layout,
                        dest,
                        editing: true,
                    });
                    cx.notify();
                }
                (_, Ok(Found::Chart(Some(chart)))) => {
                    book.chart_dialog(id, Some(chart), "", window, cx)
                }
                (_, Ok(_)) => book.data_of(
                    id,
                    true,
                    move |book, picked, _, window, cx| book.new_dialog(id, asked, picked, window, cx),
                    cx,
                ),
            },
            cx,
        );
    }

    /// A create dialog over the picked data.
    fn new_dialog(
        &mut self,
        id: u64,
        asked: Asked,
        picked: Selection,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        log::info!("table: {asked:?} from {}", picked.range);
        if let Asked::Chart = asked {
            return self.chart_dialog(id, None, &picked.data, window, cx);
        }
        if picked.top.iter().any(String::is_empty) {
            return self.warn_key("table.pivot.headers", cx);
        }
        let hint = Book::text(cx, "table.pivot.dest_hint", &[]);
        let dest = cx.new(|cx| {
            TextInput::new(window, cx)
                .label(Book::text(cx, "table.pivot.dest", &[]))
                .placeholder(hint)
        });
        self.open_dialog(Dialog::Pivot {
            tab: id,
            source: picked.data,
            fields: picked.top,
            layout: Layout::default(),
            dest,
            editing: false,
        });
        cx.notify();
    }

    fn chart_dialog(
        &mut self,
        id: u64,
        chart: Option<Chart>,
        range: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let look = chart
            .as_ref()
            .map_or_else(ely_office::chart::fresh, |chart| chart.look.clone());
        let range = chart.as_ref().map_or(range, |chart| &chart.range);
        let fields = ChartFields {
            range: ely_office::chart::field(range, "table.chart.range", window, cx),
            look: ely_office::chart::LookFields::new(&look, window, cx),
        };
        self.open_dialog(Dialog::Chart {
            tab: id,
            chart: chart.map(Box::new),
            look: Box::new(look),
            fields: Box::new(fields),
        });
        cx.notify();
    }

    /// Makes or changes the pivot table the dialog describes.
    pub(crate) fn pivot_asked(&mut self, cx: &mut Context<Self>) {
        let Some(Dialog::Pivot {
            tab,
            source,
            layout,
            dest,
            editing,
            ..
        }) = self.dialog.take()
        else {
            return;
        };
        let raw_dest = if editing { String::new() } else { dest.read(cx).text().trim().to_string() };
        let dest = if raw_dest.is_empty() || raw_dest.contains('!') || raw_dest.contains('.') {
            raw_dest
        } else if let Some((_, sheet, _)) = self.sheet_in(tab) {
            format!("{sheet}!{raw_dest}")
        } else {
            raw_dest
        };
        let source = if editing { "" } else { source.as_str() };
        self.run_in(Some(tab), "pivot.make", &[&layout.to_json(source, &dest)], cx);
    }

    /// Deletes the edited pivot table.
    pub(crate) fn pivot_deleted(&mut self, cx: &mut Context<Self>) {
        let Some(Dialog::Pivot { tab, .. }) = self.dialog.take() else {
            return;
        };
        self.run_in(Some(tab), "pivot.delete", &[], cx);
    }

    /// Inserts or changes the chart the dialog describes.
    pub(crate) fn chart_asked(&mut self, cx: &mut Context<Self>) {
        let Some(Dialog::Chart {
            tab,
            chart,
            look,
            fields,
        }) = self.dialog.take()
        else {
            return;
        };
        let look = fields.look.read(&look, cx).to_json();
        let range = fields.range.read(cx).text().trim().to_string();
        match chart {
            Some(chart) => {
                let headers = |on: bool| if on { "true" } else { "false" };
                let values = [
                    chart.name.as_str(),
                    &range,
                    headers(chart.col_headers),
                    headers(chart.row_headers),
                    &look,
                ];
                self.run_in(Some(tab), "chart.change", &values, cx)
            }
            None => self.run_in(Some(tab), "chart.insert", &[&range, "false", &look], cx),
        }
    }
}

#[cfg(test)]
mod pivot_tests {
    use ely_lok::sheet;
    use ely_office::prelude::*;
    use gpui::TestAppContext;

    use crate::tests::{book, settle, update};

    #[test]
    fn multi_metric_pivot_places_at_dest_and_deletes() {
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
        let sheet_name = cx.update(|app| book.read(app).active_tab().expect("open").extra.sheets.list[0].name.clone());
        update(&mut cx, &book, |book, cx| {
            for (cell, val) in [
                ("A1", "Region"), ("B1", "Sales"),
                ("A2", "North"), ("B2", "10"),
                ("A3", "North"), ("B3", "20"),
                ("A4", "South"), ("B4", "30"),
            ] {
                book.run_active("cell.goto", &[cell], cx);
                book.run_active("cell.enter", &[val], cx);
            }
            book.run_active("cell.goto", &["A1"], cx);
        });
        settle(&cx, |app| {
            book.read(app).active_tab().is_some_and(|tab| tab.view.read(app).settled())
        });
        let layout = sheet::Layout {
            rows: vec!["Region".into()],
            columns: Vec::new(),
            pages: Vec::new(),
            data: vec![("Sales".into(), "sum".into()), ("Sales".into(), "average".into())],
        };
        let source = format!("{sheet_name}!$A$1:$B$4");
        let dest = format!("{sheet_name}!E1");
        let json = layout.to_json(&source, &dest);
        update(&mut cx, &book, |book, cx| {
            book.run_active("pivot.make", &[&json], cx);
            book.run_active("cell.goto", &["E2"], cx);
        });
        settle(&cx, |app| {
            book.read(app).active_tab().is_some_and(|tab| tab.view.read(app).settled())
        });
        let found = cx.update(|app| {
            let book = book.read(app);
            let tab = book.active_tab().expect("open");
            let mut worker = book.core.worker.lock().expect("worker");
            sheet::pivot(&worker.values(&tab.doc, sheet::PIVOT).expect("pivot")).expect("parses")
        });
        let pivot = found.expect("pivot created at E1");
        assert_eq!(pivot.layout.data.len(), 2, "two value aggregations on Sales");
        update(&mut cx, &book, |book, cx| book.run_active("pivot.delete", &[], cx));
        settle(&cx, |app| {
            book.read(app).active_tab().is_some_and(|tab| tab.view.read(app).settled())
        });
        let after = cx.update(|app| {
            let book = book.read(app);
            let tab = book.active_tab().expect("open");
            let mut worker = book.core.worker.lock().expect("worker");
            sheet::pivot(&worker.values(&tab.doc, sheet::PIVOT).expect("pivot")).expect("parses")
        });
        assert!(after.is_none(), "pivot deleted");
    }
}
