//! Export as PDF, CSV or TSV, and print (TABLE-13, 14).

use std::path::PathBuf;

use ely_gpui_component::{
    buttons::{Button, ButtonVariant, SegmentedControl},
    overlays::Dialog as Card,
    primitives::Severity,
    theme::ControlSize,
};
use ely_lok::Pdf;
use ely_office::{in_window, prelude::*};
use ely_ui::commands::{Export, Print};
use gpui::{
    App, Context, Entity, ParentElement as _, Styled as _, TaskExt as _, Window, actions, div,
};

use crate::book::Book;
use crate::dialog::{Dialog, edit};

actions!(table, [PrintSelection]);

/// What an export writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Pdf,
    Csv,
    Tsv,
}

/// Which cells a PDF export or print covers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    Whole,
    Selection,
}

const FORMATS: [(Format, &str, &str); 3] = [
    (Format::Pdf, "pdf", "PDF"),
    (Format::Csv, "csv", "CSV"),
    (Format::Tsv, "tsv", "TSV"),
];

impl Format {
    fn extension(self) -> &'static str {
        FORMATS
            .iter()
            .find(|(each, ..)| *each == self)
            .expect("listed")
            .1
    }
}

/// Every sheet as Page Setup lays it out.
pub(crate) const WHOLE: Pdf = Pdf {
    pages: None,
    comments: false,
    changes: false,
    handouts: 0,
    range: None,
};

/// What an export found when it ran.
enum Outcome {
    Written,
    Changed,
    Several,
}

impl Scope {
    /// PDF options; a selection reads its one range or none.
    fn pdf(self, worker: &mut ely_lok::Worker, doc: &ely_lok::Doc) -> std::io::Result<Option<Pdf>> {
        if self == Scope::Whole {
            return Ok(Some(WHOLE));
        }
        let marks = ely_lok::sheet::marked_ranges(&worker.values(doc, ely_lok::sheet::MARKED)?)?;
        Ok(match marks.ranges.as_slice() {
            [one] => Some(Pdf {
                range: Some(*one),
                ..WHOLE
            }),
            _ => None,
        })
    }

    fn key(self) -> &'static str {
        match self {
            Scope::Whole => "whole",
            Scope::Selection => "selection",
        }
    }
}

impl Book {
    pub(crate) fn on_export(&mut self, _: &Export, _: &mut Window, cx: &mut Context<Self>) {
        let Some(tab) = self.core.active() else {
            return self.warn_key("command.blocked.no_document", cx);
        };
        self.open_dialog(Dialog::Export {
            tab,
            format: Format::Pdf,
            scope: Scope::Whole,
        });
        cx.notify();
    }

    /// Asks where, then writes the chosen format.
    pub(crate) fn export_asked(&mut self, cx: &mut Context<Self>) {
        let Some(Dialog::Export { tab, format, scope }) = self.dialog.take() else {
            return;
        };
        cx.notify();
        // CSV and TSV write the sheet the dialog named.
        let (Some(source), Some((index, name, _))) = (self.tab(tab), self.sheet_in(tab)) else {
            return;
        };
        let Some(dir) = ely_office::folder(source) else {
            return self.panel_failed(&ely_ui::i18n::text(cx, "error.no_documents", &[]), cx);
        };
        let stem = source
            .name
            .rsplit_once('.')
            .map_or(source.name.as_ref(), |(stem, _)| stem);
        let chosen = cx.prompt_for_new_path(&dir, Some(&format!("{stem}.{}", format.extension())));
        let sheet = (index, name);
        // The tab stays here until this ends.
        let busy = self.hold(tab);
        cx.spawn(async move |this, cx| {
            let _busy = busy;
            let chosen = match chosen.await {
                Ok(Ok(path)) => Ok(path),
                Ok(Err(error)) => Err(error.to_string()),
                Err(error) => Err(error.to_string()),
            };
            in_window(&this, cx, |book, _, cx| match chosen {
                Ok(Some(path)) => book.export_to(tab, sheet.clone(), path, format, scope, cx),
                Ok(None) => log::info!("table: the export panel was cancelled"),
                Err(error) => book.panel_failed(&error, cx),
            })
        })
        .detach_and_log_err(cx);
    }

    /// Writes `format` of `scope`; text needs `sheet` shown.
    pub(crate) fn export_to(
        &mut self,
        tab: u64,
        sheet: (usize, String),
        path: PathBuf,
        format: Format,
        scope: Scope,
        cx: &mut Context<Self>,
    ) {
        if !self.settled(tab, cx) {
            return self.when_settled(tab, move |book, _, cx| {
                book.export_to(tab, sheet, path, format, scope, cx)
            });
        }
        match self.holder(&path) {
            Ok(None) => {}
            Ok(Some(_)) => {
                let name = ely_office::files::file_name(&path);
                let text = Book::text(cx, "table.export.open", &[("name", &name)]);
                return self.toast(text, Severity::Danger, cx);
            }
            Err(error) => return self.output_failed(&error.to_string(), cx),
        }
        log::info!("table: exports tab {tab} as {format:?} ({scope:?})");
        let (url, name) = (
            ely_lok::file_url(&path),
            ely_office::files::file_name(&path),
        );
        let opened = path.clone();
        self.read_in(
            tab,
            move |worker, doc| {
                if format != Format::Pdf {
                    let now = doc.sheets(worker)?;
                    if now.current != sheet.0
                        || now
                            .list
                            .get(now.current)
                            .is_none_or(|shown| shown.name != sheet.1)
                    {
                        return Ok(Outcome::Changed);
                    }
                }
                match format {
                    Format::Pdf => match scope.pdf(worker, doc)? {
                        Some(pdf) => doc.export_pdf(worker, &url, &pdf),
                        None => return Ok(Outcome::Several),
                    },
                    Format::Csv => doc.export_text(worker, &url, ','),
                    Format::Tsv => doc.export_text(worker, &url, '\t'),
                }?;
                Ok(Outcome::Written)
            },
            move |book, written, _, cx| match written {
                Ok(Outcome::Changed) => {
                    log::info!("table: tab {tab} shows another sheet; no export");
                    let text = Book::text(cx, "office.error.changed", &[]);
                    book.toast(text, Severity::Warning, cx);
                }
                Ok(Outcome::Several) => book.several(tab, cx),
                Ok(Outcome::Written) => {
                    let text = Book::text(cx, "table.export.done", &[("name", &name)]);
                    book.toast_output(text, opened.clone(), cx);
                }
                Err(error) => book.output_failed(&error.to_string(), cx),
            },
            cx,
        );
    }

    /// Prints a PDF of every sheet through the system panel.
    pub(crate) fn on_print(&mut self, _: &Print, _: &mut Window, cx: &mut Context<Self>) {
        let Some(tab) = self.core.active() else {
            return self.warn_key("command.blocked.no_document", cx);
        };
        self.print(tab, Scope::Whole, cx);
    }

    /// Prints only the selected cells through the system panel.
    pub(crate) fn on_print_selection(
        &mut self,
        _: &PrintSelection,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(tab) = self.core.active() else {
            return self.warn_key("command.blocked.no_document", cx);
        };
        self.print(tab, Scope::Selection, cx);
    }

    pub(crate) fn print(&mut self, tab: u64, scope: Scope, cx: &mut Context<Self>) {
        if !self.settled(tab, cx) {
            return self.when_settled(tab, move |book, _, cx| book.print(tab, scope, cx));
        }
        let Some(source) = self.tab(tab) else {
            return;
        };
        let path = ely_office::print_copy(&source.work);
        let url = ely_lok::file_url(&path);
        log::info!("table: prints tab {tab} ({scope:?})");
        self.read_in(
            tab,
            move |worker, doc| match scope.pdf(worker, doc)? {
                Some(pdf) => doc.export_pdf(worker, &url, &pdf).map(|()| true),
                None => Ok(false),
            },
            move |book, written, _, cx| match written {
                Ok(true) => ely_office::print_later(path, cx),
                Ok(false) => book.several(tab, cx),
                Err(error) => book.print_failed(&error.to_string(), cx),
            },
            cx,
        );
    }

    fn several(&self, tab: u64, cx: &mut Context<Self>) {
        log::info!("table: tab {tab} marks several ranges; nothing goes out");
        self.toast(
            Book::text(cx, "table.scope.several", &[]),
            Severity::Warning,
            cx,
        );
    }

    fn output_failed(&self, error: &str, cx: &mut Context<Self>) {
        let text = Book::text(cx, "table.export.failed", &[("error", error)]);
        self.toast(text, Severity::Danger, cx);
    }
}

/// The export dialog; text formats say what they drop.
pub fn export_dialog(
    this: Entity<Book>,
    (format, scope, sheet): (Format, Scope, &str),
    dismiss: impl Fn(&mut Window, &mut App) + 'static,
    cx: &App,
) -> Card {
    let picking = this.clone();
    let formats = FORMATS
        .iter()
        .fold(
            SegmentedControl::new("table-export-format", format.extension()),
            |control, (_, value, label)| control.segment(*value, *label, None),
        )
        .size(ControlSize::Sm)
        .on_change(move |value, _, cx| {
            let Some((chosen, ..)) = FORMATS.iter().find(|(_, each, _)| *each == value.as_ref())
            else {
                return;
            };
            let chosen = *chosen;
            edit(&picking, cx, |dialog, _, _| {
                if let Dialog::Export { format, .. } = dialog {
                    *format = chosen;
                }
            })
        });
    let scoping = this.clone();
    let scopes = (format == Format::Pdf).then(|| {
        SegmentedControl::new("table-export-scope", scope.key())
            .segment("whole", Book::text(cx, "table.export.whole", &[]), None)
            .segment(
                "selection",
                Book::text(cx, "table.export.selection", &[]),
                None,
            )
            .size(ControlSize::Sm)
            .on_change(move |value, _, cx| {
                let chosen = if value.as_ref() == "selection" {
                    Scope::Selection
                } else {
                    Scope::Whole
                };
                edit(&scoping, cx, |dialog, _, _| {
                    if let Dialog::Export { scope, .. } = dialog {
                        *scope = chosen;
                    }
                })
            })
    });
    let loss = (format != Format::Pdf)
        .then(|| div().child(Book::text(cx, "table.export.loss", &[("sheet", sheet)])));
    let go = Book::text(cx, "table.export.go", &[]);
    Card::new(
        "table-export",
        Book::text(cx, "table.export.title", &[]),
        dismiss,
    )
    .child(
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(formats)
            .children(scopes),
    )
    .children(loss)
    .action(ely_office::cancel(cx))
    .action(move |_| {
        Button::new("table-export-go", go)
            .variant(ButtonVariant::Primary)
            .on_click(move |_, _, cx| this.update(cx, |book, cx| book.export_asked(cx)))
    })
}
