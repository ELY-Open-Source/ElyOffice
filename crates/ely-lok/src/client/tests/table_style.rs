//! Format as Table: one command, one undo step (R27.106).

use super::analysis::{cells, skip, steps};
use super::rules::row;
use super::sheet::open_book;
use super::*;
use crate::sheet;

/// Item and Amount, two rows, and a note right below.
fn book() -> String {
    let rows: String = [["Item", "Amount"], ["Pen", "10"], ["Book", "25"], ["note", "keep"]].iter().map(|cells| row(cells)).collect();
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
 xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0"
 xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.spreadsheet">
 <office:body><office:spreadsheet><table:table table:name="S">{rows}</table:table></office:spreadsheet></office:body>
</office:document>"#
    )
}

/// The cells' text, rows joined by a newline on every platform.
fn lines(worker: &mut Worker, doc: &Doc, range: &str) -> String {
    cells(worker, doc, range).replace("\r\n", "\n").trim_end().to_string()
}

/// Blue header, pale bands, white header text, with a header row.
const STYLE: &str = "2450411,15725567,16777215,1";

#[test]
fn format_as_table_is_one_undo_step_and_moves_the_cells_below() {
    if skip() {
        return;
    }
    let (dir, mut worker, doc) = open_book(&book());
    let before = steps(&mut worker, &doc);
    worker.run(&doc, "table.style", &["A1:B3", STYLE, "Total"]).expect("formats");
    assert_eq!(steps(&mut worker, &doc), before + 1, "one undo step");
    assert_eq!(lines(&mut worker, &doc, "A4:B5"), "Total\t35\nnote\tkeep", "the note moved down");
    let filter = worker.values(&doc, &sheet::cell_query(sheet::FILTER, 0, 0)).expect("the filter");
    assert!(!sheet::filter_values(&filter).expect("parses").entries.is_empty(), "the header filters");
    let xlsx = dir.path().join("table.xlsx");
    doc.save_as(&mut worker, &crate::file_url(&xlsx), "xlsx").expect("saves xlsx");
    let again = worker.load(&crate::file_url(&xlsx)).expect("the xlsx loads");
    assert_eq!(lines(&mut worker, &again, "A4:B5"), "Total\t35\nnote\tkeep", "it survives xlsx");
    worker.run(&doc, "edit.undo", &[]).expect("undoes");
    assert_eq!(lines(&mut worker, &doc, "A4:B4"), "note\tkeep", "one undo takes it all back");
}

#[test]
fn format_as_table_keeps_an_autofilter_already_there() {
    if skip() {
        return;
    }
    let (_dir, mut worker, doc) = open_book(&book());
    worker.run(&doc, "cell.goto", &["A1:B3"]).expect("marks");
    worker.run(&doc, "data.autofilter", &[]).expect("filters");
    worker.run(&doc, "table.style", &["A1:B3", STYLE, ""]).expect("formats");
    let filter = worker.values(&doc, &sheet::cell_query(sheet::FILTER, 0, 0)).expect("the filter");
    assert!(!sheet::filter_values(&filter).expect("parses").entries.is_empty(), "the filter stays on");
    assert_eq!(lines(&mut worker, &doc, "A4:B4"), "note\tkeep", "no total row, nothing moves");
}
