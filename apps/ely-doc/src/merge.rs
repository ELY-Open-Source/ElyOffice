//! Mail merge from CSV or spreadsheets (DOC-14).

mod run;

use ely_gpui_component::{
    buttons::{Button, ButtonVariant, SegmentedControl},
    data_display::{PropertyGrid, PropertyGroup},
    forms::TextInput,
    layout::ScrollArea,
    primitives::Severity,
    theme::{ActiveTheme as _, ControlSize},
};
use gpui::{
    App, AppContext as _, Context, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, Styled as _, WeakEntity, Window, actions, div,
};

use crate::docs::{Docs, Side};
use ely_office::prelude::*;
pub use run::{Table, marker, read_csv};
use std::ops::RangeInclusive;

actions!(doc, [MailMerge]);

/// ElyDoc's Tools menu.
pub fn menu(back: bool, cx: &gpui::App) -> gpui::Menu {
    let label = |key: &str| Docs::text(cx, key, &[]);
    gpui::Menu::new(label("menu.tools")).items([
        gpui::MenuItem::action(label("doc.merge.open"), MailMerge),
        gpui::MenuItem::action(label("office.links.update"), ely_office::UpdateLinks),
        gpui::MenuItem::action(label("office.risk.show"), ely_office::ShowRisk),
        gpui::MenuItem::separator(),
        gpui::MenuItem::action(
            label("doc.output.markdown"),
            crate::markdown::ExportMarkdown,
        ),
        gpui::MenuItem::separator(),
        gpui::MenuItem::action(label("doc.nav.open"), ely_ui::commands::ToggleLeftPanel),
        crate::navigate::jump::menu(cx),
        gpui::MenuItem::action(label("doc.nav.back"), crate::navigate::GoBack).disabled(!back),
    ])
}

/// The merge panel: the data, the record shown, the format.
pub struct Merge {
    docs: WeakEntity<Docs>,
    pub table: Option<Table>,
    /// The template's tab, active when the data was chosen.
    pub source: Option<u64>,
    /// Tabs opened as previews; none is a template.
    pub previews: std::collections::HashSet<u64>,
    /// Counts data choices; only the newest lands.
    chosen: u64,
    pdf: bool,
    /// Which records to generate (GitHub #217).
    scope: Scope,
    /// The typed record and range boxes; made at first draw.
    numbers: Option<Numbers>,
}

/// The typed record numbers; the panel reads the text itself.
struct Numbers {
    record: Entity<TextInput>,
    from: Entity<TextInput>,
    to: Entity<TextInput>,
}

#[derive(Clone, Copy, PartialEq)]
enum Scope {
    All,
    Current,
    Range,
}

impl Merge {
    pub fn new(docs: WeakEntity<Docs>) -> Self {
        Merge {
            docs,
            table: None,
            source: None,
            previews: std::collections::HashSet::new(),
            chosen: 0,
            pdf: false,
            scope: Scope::All,
            numbers: None,
        }
    }

    /// Shows record 1 and the range 1 to `rows`.
    fn reset(&mut self, rows: usize, cx: &mut Context<Self>) {
        let Some(numbers) = &self.numbers else {
            return;
        };
        for (input, text) in [
            (&numbers.record, "1".to_string()),
            (&numbers.from, "1".to_string()),
            (&numbers.to, rows.to_string()),
        ] {
            input.update(cx, |input, cx| input.set_text(text, cx));
        }
    }

    /// The previewed record as typed, from 1, else why not.
    fn record(&self, rows: usize, cx: &App) -> Result<usize, &'static str> {
        let numbers = self.numbers.as_ref().ok_or("doc.merge.bad_number")?;
        typed(&numbers.record, rows, cx)
    }

    /// The typed records to generate, else why not.
    fn records(&self, rows: usize, cx: &App) -> Result<RangeInclusive<usize>, &'static str> {
        match self.scope {
            Scope::All => Ok(1..=rows),
            Scope::Current => self.record(rows, cx).map(|n| n..=n),
            Scope::Range => {
                let numbers = self.numbers.as_ref().ok_or("doc.merge.bad_number")?;
                let (from, to) = (
                    typed(&numbers.from, rows, cx)?,
                    typed(&numbers.to, rows, cx)?,
                );
                if from > to {
                    return Err("doc.merge.reversed");
                }
                Ok(from..=to)
            }
        }
    }
}

/// The number in `input` if from 1 to `rows`.
fn typed(input: &Entity<TextInput>, rows: usize, cx: &App) -> Result<usize, &'static str> {
    input
        .read(cx)
        .text()
        .trim()
        .parse::<usize>()
        .ok()
        .filter(|n| (1..=rows).contains(n))
        .ok_or("doc.merge.bad_number")
}

impl Docs {
    pub fn on_merge(&mut self, _: &MailMerge, _: &mut Window, cx: &mut Context<Self>) {
        self.show_side(Side::Merge, cx);
        if self.merge.read(cx).table.is_none() {
            self.choose_csv(cx);
        }
    }

    pub(crate) fn choose_csv(&mut self, cx: &mut Context<Self>) {
        let Some(source) = self.core.active() else {
            let text = Docs::text(cx, "command.blocked.no_document", &[]);
            return self.toast(text, Severity::Warning, cx);
        };
        if self.merge.read(cx).previews.contains(&source) {
            let text = Docs::text(cx, "doc.merge.from_preview", &[]);
            return self.toast(text, Severity::Warning, cx);
        }
        self.pick(false, cx, move |docs, path, cx| {
            docs.take_csv(source, &path, cx)
        });
    }

    /// Reads `path` as merge data, else says why.
    pub(crate) fn take_csv(&mut self, source: u64, path: &std::path::Path, cx: &mut Context<Self>) {
        let chosen = self.merge.update(cx, |merge, _| {
            merge.chosen += 1;
            merge.chosen
        });
        if !run::is_sheet(path) {
            return self.took(chosen, source, path, read_csv(path), cx);
        }
        log::info!("doc: merge data {chosen} from a spreadsheet");
        let (worker, path, work) = (
            std::sync::Arc::clone(&self.core.worker),
            path.to_path_buf(),
            self.core.work(),
        );
        let busy = self.hold(source);
        cx.spawn(async move |this, cx| {
            let _busy = busy;
            let shown = path.clone();
            let read = cx
                .background_spawn(async move { run::read_sheet(&worker, &path, &work) })
                .await;
            ely_office::in_window(&this, cx, |docs, _, cx| {
                docs.took(chosen, source, &shown, read, cx)
            })
        })
        .detach();
    }

    /// Takes merge data read from `path`, else says why.
    fn took(
        &mut self,
        chosen: u64,
        source: u64,
        path: &std::path::Path,
        read: std::io::Result<Table>,
        cx: &mut Context<Self>,
    ) {
        let newest = self.merge.read(cx).chosen;
        if chosen != newest {
            return log::info!("doc: merge data {chosen} dropped; {newest} is newer");
        }
        match read {
            Ok(table) => {
                let table_rows = table.rows.len();
                log::info!("doc: merge data has {table_rows} rows");
                self.merge.update(cx, |merge, cx| {
                    merge.table = Some(table);
                    merge.source = Some(source);
                    merge.reset(table_rows, cx);
                    cx.notify();
                });
            }
            Err(error) => {
                log::warn!(
                    "doc: the merge data did not read: {}",
                    ely_ipc::Worded::logged(&error)
                );
                let name = path.display().to_string();
                let error = ely_ui::i18n::error(cx, &error);
                let text = Docs::text(
                    cx,
                    "doc.merge.unreadable",
                    &[("name", &name), ("error", &error)],
                );
                self.toast_unlogged(text, Severity::Danger, cx);
            }
        }
    }

    /// The template's tab, while it is open.
    fn source(&self, cx: &mut Context<Self>) -> Option<u64> {
        let source = self
            .merge
            .read(cx)
            .source
            .filter(|source| self.tab(*source).is_some());
        if source.is_none() {
            let text = Docs::text(cx, "doc.merge.gone", &[]);
            self.toast(text, Severity::Warning, cx);
        }
        source
    }

    /// Types a field's marker at the template's cursor.
    pub(crate) fn insert_field(&mut self, header: &str, cx: &mut Context<Self>) {
        let Some(source) = self.source(cx) else {
            return;
        };
        if self.core.active() == Some(source) && self.refuses(cx) {
            return;
        }
        let Some(tab) = self.tab(source) else {
            return;
        };
        tab.view.update(cx, |view, _| view.insert(&marker(header)));
    }
}

impl Render for Merge {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (docs, this) = (self.docs.clone(), cx.entity());
        let (record_field, from_field, to_field) = match &self.numbers {
            Some(numbers) => (
                numbers.record.clone(),
                numbers.from.clone(),
                numbers.to.clone(),
            ),
            None => {
                let mut field = |key: &str| {
                    let label = Docs::text(cx, key, &[]);
                    let input = cx.new(|cx| {
                        TextInput::new(window, cx)
                            .label(label)
                            .filter(|ch| ch.is_ascii_digit())
                    });
                    cx.observe(&input, |_, _, cx| cx.notify()).detach();
                    input
                };
                let numbers = Numbers {
                    record: field("doc.merge.record"),
                    from: field("doc.merge.range_from"),
                    to: field("doc.merge.range_to"),
                };
                let made = (
                    numbers.record.clone(),
                    numbers.from.clone(),
                    numbers.to.clone(),
                );
                self.numbers = Some(numbers);
                let rows = self.table.as_ref().map_or(1, |table| table.rows.len());
                self.reset(rows, cx);
                made
            }
        };
        let danger = cx.theme().colors.danger;
        let text = |key: &str| Docs::text(cx, key, &[]);
        let choose = {
            let docs = docs.clone();
            Button::new("doc-merge-choose", text("doc.merge.choose"))
                .size(ControlSize::Sm)
                .on_click(move |_, _, cx| {
                    docs.update(cx, |docs, cx| docs.choose_csv(cx))
                        .expect("the documents live");
                })
        };
        let Some(table) = self.table.clone() else {
            return div().p_2().child(choose).into_any_element();
        };
        let row = || div().flex().flex_wrap().items_center().gap_1();
        let fields = table
            .headers
            .iter()
            .enumerate()
            .map(|(at, header)| {
                let (docs, header) = (docs.clone(), header.clone());
                Button::new(("doc-merge-field", at), header.clone())
                    .size(ControlSize::Sm)
                    .variant(ButtonVariant::Ghost)
                    .on_click(move |_, _, cx| {
                        docs.update(cx, |docs, cx| docs.insert_field(&header, cx))
                            .expect("the documents live");
                    })
            })
            .collect::<Vec<_>>();
        let rows = table.rows.len();
        let (record, records) = (self.record(rows, cx), self.records(rows, cx));
        let n = rows.to_string();
        let why = |id: &'static str, refused: Result<(), &'static str>| {
            refused.err().map(|key| {
                div()
                    .debug_selector(move || id.into())
                    .text_xs()
                    .text_color(danger)
                    .child(Docs::text(cx, key, &[("n", &n)]))
            })
        };
        let (record_why, records_why) = (
            why("doc-merge-record-why", record.map(|_| ())),
            why(
                "doc-merge-records-why",
                records.clone().map(|_| ()).or_else(|key| {
                    // The record row already says why.
                    if self.scope == Scope::Current {
                        Ok(())
                    } else {
                        Err(key)
                    }
                }),
            ),
        );
        let preview = {
            let (docs, table, this) = (docs.clone(), table.clone(), this.clone());
            Button::new("doc-merge-preview", text("doc.merge.preview"))
                .size(ControlSize::Sm)
                .disabled(record.is_err())
                .on_click(move |_, _, cx| {
                    // Read at the click, not when drawn.
                    let record = this.read(cx).record(table.rows.len(), cx);
                    let Ok(at) = record.map(|n| n - 1) else {
                        return;
                    };
                    docs.update(cx, |docs, cx| {
                        if let Some(source) = docs.source(cx) {
                            docs.preview_record(source, &table, at, cx)
                        }
                    })
                    .expect("the documents live");
                })
        };
        let format = {
            let this = this.clone();
            SegmentedControl::new("doc-merge-format", if self.pdf { "pdf" } else { "docx" })
                .size(ControlSize::Sm)
                .segment("docx", "DOCX", None)
                .segment("pdf", "PDF", None)
                .on_change(move |value, _, cx| {
                    this.update(cx, |merge, cx| {
                        merge.pdf = value.as_ref() == "pdf";
                        cx.notify();
                    })
                })
        };
        let scope = {
            let this = this.clone();
            let value = match self.scope {
                Scope::All => "all",
                Scope::Current => "current",
                Scope::Range => "range",
            };
            SegmentedControl::new("doc-merge-records", value)
                .size(ControlSize::Sm)
                .segment("all", text("doc.merge.records.all"), None)
                .segment("current", text("doc.merge.records.current"), None)
                .segment("range", text("doc.merge.records.range"), None)
                .on_change(move |value, _, cx| {
                    this.update(cx, |merge, cx| {
                        merge.scope = match value.as_ref() {
                            "current" => Scope::Current,
                            "range" => Scope::Range,
                            _ => Scope::All,
                        };
                        cx.notify();
                    })
                })
        };
        let boxed = |id: &'static str, input: Entity<TextInput>| {
            div()
                .w_24()
                .flex_none()
                .debug_selector(move || id.into())
                .child(input)
        };
        let named =
            |id: &'static str, key: &str| div().debug_selector(move || id.into()).child(text(key));
        let range = (self.scope == Scope::Range).then(|| {
            // Each label wraps with its box.
            let pair = || div().flex().items_center().gap_1();
            row()
                .child(
                    pair()
                        .child(named("doc-merge-from-name", "doc.merge.range_from"))
                        .child(boxed("doc-merge-from", from_field)),
                )
                .child(
                    pair()
                        .child(named("doc-merge-to-name", "doc.merge.range_to"))
                        .child(boxed("doc-merge-to", to_field)),
                )
        });
        let generate = {
            let (this, table) = (this.clone(), table.clone());
            Button::new("doc-merge-generate", text("doc.merge.generate"))
                .size(ControlSize::Sm)
                .variant(ButtonVariant::Primary)
                .disabled(records.is_err())
                .on_click(move |_, _, cx| {
                    let table = table.clone();
                    // Read at the click, not when drawn.
                    let (records, pdf) = {
                        let merge = this.read(cx);
                        (merge.records(table.rows.len(), cx), merge.pdf)
                    };
                    let Ok(records) = records else {
                        return;
                    };
                    docs.update(cx, |docs, cx| {
                        let Some(source) = docs.source(cx) else {
                            return;
                        };
                        docs.pick(true, cx, move |docs, folder, cx| {
                            docs.generate(source, table, records, pdf, folder, cx)
                        })
                    })
                    .expect("the documents live");
                })
        };
        let template = self.source.and_then(|source| {
            let docs = self.docs.upgrade()?;
            Some(docs.read(cx).tab(source)?.name.clone())
        });
        let group = PropertyGroup::new(table.name.clone())
            .row(
                text("doc.merge.template"),
                div().child(template.unwrap_or_else(|| text("doc.merge.gone"))),
            )
            .row(text("doc.merge.data"), choose)
            .row(text("doc.merge.fields"), row().children(fields))
            .row(
                text("doc.merge.record"),
                div()
                    .child(
                        row().child(boxed("doc-merge-record", record_field)).child(
                            div()
                                .debug_selector(|| "doc-merge-preview".into())
                                .child(preview),
                        ),
                    )
                    .children(record_why),
            )
            .row(
                text("doc.merge.records"),
                div()
                    .child(row().child(scope).children(range))
                    .children(records_why),
            )
            .row(
                text("doc.merge.output"),
                row().child(format).child(
                    div()
                        .debug_selector(|| "doc-merge-generate".into())
                        .child(generate),
                ),
            );
        ScrollArea::new("doc-merge-scroll")
            .vertical()
            .size_full()
            .child(PropertyGrid::new("doc-merge").group(group))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests;
