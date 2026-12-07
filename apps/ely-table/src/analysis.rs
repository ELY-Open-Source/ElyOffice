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
    Menu::new(label("menu.insert")).items(
        [
            MenuItem::action(label("table.pivot.make"), MakePivot),
            MenuItem::action(label("table.pivot.refresh"), RefreshPivot),
            MenuItem::action(label("table.pivot.delete"), DeletePivot),
            MenuItem::separator(),
            MenuItem::action(label("table.chart.make"), MakeChart),
        ]
        .into_iter()
        .chain(crate::annotate::insert_items(cx)),
    )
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
            move |worker, doc| {
                let read = crate::cells::seen(worker, doc)?;
                let found = match asked {
                    Asked::Chart => Found::Chart(sheet::chart(&worker.values(doc, sheet::CHART)?)?),
                    _ => Found::Pivot(sheet::pivot(&worker.values(doc, sheet::PIVOT)?)?),
                };
                Ok((read, found))
            },
            move |book, read, window, cx| match (asked, read) {
                (_, Err(error)) => book.engine_failed(&error.to_string(), cx),
                (Asked::Refresh, Ok((_, Found::Pivot(Some(_))))) => {
                    book.run_in(Some(id), "pivot.refresh", &[], cx)
                }
                (Asked::Delete, Ok((read, Found::Pivot(Some(_))))) => {
                    book.run_read(id, read, vec![("pivot.delete", Vec::new())], cx)
                }
                (Asked::Refresh | Asked::Delete, Ok(_)) => book.warn_key("table.pivot.none", cx),
                (_, Ok((read, Found::Pivot(Some(pivot))))) => {
                    let dest = cx.new(|cx| TextInput::new(window, cx));
                    book.open_dialog(Dialog::Pivot {
                        tab: id,
                        read,
                        source: pivot.source,
                        fields: pivot.fields,
                        layout: pivot.layout,
                        dest,
                        editing: true,
                    });
                    cx.notify();
                }
                (_, Ok((read, Found::Chart(Some(chart))))) => {
                    book.chart_dialog(id, read, Some(chart), "", window, cx)
                }
                (_, Ok(_)) => book.data_of(
                    id,
                    true,
                    move |book, picked, (read, _), window, cx| {
                        book.new_dialog(id, asked, picked, read, window, cx)
                    },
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
        read: crate::cells::Seen,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        log::info!("table: {asked:?} from the picked range");
        if let Asked::Chart = asked {
            return self.chart_dialog(id, read, None, &picked.data, window, cx);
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
            read,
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
        read: crate::cells::Seen,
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
            read,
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
            read,
            source,
            layout,
            dest,
            editing,
            ..
        }) = self.dialog.take()
        else {
            return;
        };
        let raw_dest = if editing {
            String::new()
        } else {
            dest.read(cx).text().trim().to_string()
        };
        let dest = if raw_dest.is_empty() || raw_dest.contains('!') {
            raw_dest
        } else {
            let Some((_, sheet, _)) = self.sheet_in(tab) else {
                log::warn!("pivot: tab {tab} has no current sheet");
                return self.warn_key("office.error.changed", cx);
            };
            // Excel A1 takes any sheet name quoted.
            format!("'{}'!{raw_dest}", sheet.replace("'", "''"))
        };
        let source = if editing { "" } else { source.as_str() };
        let json = layout.to_json(source, &dest);
        log::info!("table: makes a pivot in tab {tab}");
        self.write_in(
            tab,
            move |worker, doc| {
                let now = crate::cells::seen(worker, doc)?;
                if now != read {
                    return Ok(Made::Changed);
                }
                // The kernel refuses this too (0211).
                if !dest.is_empty()
                    && sheet::pivot_at(&worker.values(doc, &sheet::pivot_at_query(&dest))?)?
                {
                    return Ok(Made::Taken);
                }
                worker.run_all(&now.0, &[("pivot.make", &[json.as_str()])])?;
                Ok(Made::Done)
            },
            |done: &std::io::Result<Made>| match done {
                Ok(made) => *made == Made::Done,
                Err(_) => ely_office::wrote(done),
            },
            move |book, made, _, cx| match made {
                Ok(Made::Done) => {}
                Ok(Made::Changed) => {
                    log::info!("table: tab {tab} changed since its read; no pivot");
                    book.warn_key("office.error.changed", cx);
                }
                Ok(Made::Taken) => {
                    log::info!("table: the pivot destination lies in a pivot");
                    book.warn_key("table.pivot.dest_taken", cx);
                }
                Err(error) => book.engine_failed(&error.to_string(), cx),
            },
            cx,
        );
    }

    /// Deletes the edited pivot table.
    pub(crate) fn pivot_deleted(&mut self, cx: &mut Context<Self>) {
        let Some(Dialog::Pivot { tab, read, .. }) = self.dialog.take() else {
            return;
        };
        self.run_read(tab, read, vec![("pivot.delete", Vec::new())], cx);
    }

    /// Inserts or changes the chart the dialog describes.
    pub(crate) fn chart_asked(&mut self, cx: &mut Context<Self>) {
        let Some(Dialog::Chart {
            tab,
            read,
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
                let values = vec![
                    chart.name,
                    range,
                    chart.col_headers.to_string(),
                    chart.row_headers.to_string(),
                    look,
                ];
                self.run_read(tab, read, vec![("chart.change", values)], cx)
            }
            None => self.run_read(
                tab,
                read,
                vec![("chart.insert", vec![range, "false".into(), look])],
                cx,
            ),
        }
    }
}

/// What a pivot request found when it ran.
#[derive(PartialEq)]
enum Made {
    Done,
    Changed,
    Taken,
}
