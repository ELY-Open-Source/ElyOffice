//! Format as Table: one command, one undo step (R27.106).

use super::analysis::{cells, skip, steps};
use super::rules::row;
use super::sheet::open_book;
use super::*;
use crate::sheet;

/// Item and Amount, two rows, and a note right below.
fn book() -> String {
    sheet_of(&rows())
}

/// The rows of `book`.
fn rows() -> String {
    [
        ["Item", "Amount"],
        ["Pen", "10"],
        ["Book", "25"],
        ["note", "keep"],
    ]
    .iter()
    .map(|cells| row(cells))
    .collect()
}

/// One sheet S holding the given rows.
fn sheet_of(rows: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
 xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0"
 xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.spreadsheet">
 <office:body><office:spreadsheet><table:table table:name="S">{rows}</table:table></office:spreadsheet></office:body>
</office:document>"#
    )
}

/// A row whose empty strings are empty cells.
fn sparse(cells: &[&str]) -> String {
    let cells: String = cells
        .iter()
        .map(|cell| match *cell {
            "" => "<table:table-cell/>".to_string(),
            text => format!("<table:table-cell><text:p>{text}</text:p></table:table-cell>"),
        })
        .collect();
    format!("<table:table-row>{cells}</table:table-row>")
}

/// The cells' text, rows joined by plain newlines.
fn lines(worker: &mut Worker, doc: &Doc, range: &str) -> String {
    cells(worker, doc, range)
        .replace("\r\n", "\n")
        .trim_end()
        .to_string()
}

/// Blue header, pale bands, white header text, a header row.
const STYLE: &str = "2450411,15725567,16777215,1";

#[test]
fn format_as_table_is_one_undo_step_and_moves_the_cells_below() {
    if skip() {
        return;
    }
    let (dir, mut worker, doc) = open_book(&book());
    let before = steps(&mut worker, &doc);
    worker
        .run(&doc, "table.style", &["A1:B3", STYLE, "Total", ""])
        .expect("formats");
    assert_eq!(steps(&mut worker, &doc), before + 1, "one undo step");
    assert_eq!(
        lines(&mut worker, &doc, "A4:B5"),
        "Total\t35\nnote\tkeep",
        "the note moved down"
    );
    let filter = worker
        .values(&doc, &sheet::cell_query(sheet::FILTER, 0, 0))
        .expect("the filter");
    assert!(
        !sheet::filter_values(&filter)
            .expect("parses")
            .entries
            .is_empty(),
        "the header filters"
    );
    let xlsx = dir.path().join("table.xlsx");
    doc.save_as(&mut worker, &crate::file_url(&xlsx), "xlsx")
        .expect("saves xlsx");
    let again = worker
        .load(&crate::file_url(&xlsx))
        .expect("the xlsx loads");
    assert_eq!(
        lines(&mut worker, &again, "A4:B5"),
        "Total\t35\nnote\tkeep",
        "it survives xlsx"
    );
    worker.run(&doc, "edit.undo", &[]).expect("undoes");
    assert_eq!(
        lines(&mut worker, &doc, "A4:B4"),
        "note\tkeep",
        "one undo takes it all back"
    );
}

#[test]
fn format_as_table_keeps_an_autofilter_already_there() {
    if skip() {
        return;
    }
    let (_dir, mut worker, doc) = open_book(&book());
    worker.run(&doc, "cell.goto", &["A1:B3"]).expect("marks");
    worker.run(&doc, "data.autofilter", &[]).expect("filters");
    worker
        .run(&doc, "table.style", &["A1:B3", STYLE, "", ""])
        .expect("formats");
    let filter = worker
        .values(&doc, &sheet::cell_query(sheet::FILTER, 0, 0))
        .expect("the filter");
    assert!(
        !sheet::filter_values(&filter)
            .expect("parses")
            .entries
            .is_empty(),
        "the filter stays on"
    );
    assert_eq!(
        lines(&mut worker, &doc, "A4:B4"),
        "note\tkeep",
        "no total row, nothing moves"
    );
}

#[test]
fn format_as_table_refuses_a_total_row_with_no_room_below() {
    if skip() {
        return;
    }
    let last = r#"<table:table-row table:number-rows-repeated="1048571"><table:table-cell/></table:table-row><table:table-row><table:table-cell><text:p>end</text:p></table:table-cell></table:table-row>"#;
    let (_dir, mut worker, doc) = open_book(&sheet_of(&format!("{}{last}", rows())));
    let before = steps(&mut worker, &doc);
    assert!(
        worker
            .run(&doc, "table.style", &["A1:B3", STYLE, "Total", ""])
            .is_err(),
        "no room is an error"
    );
    assert_eq!(steps(&mut worker, &doc), before, "nothing to undo");
    assert_eq!(
        lines(&mut worker, &doc, "A4:B4"),
        "note	keep",
        "the note stays"
    );
}

#[test]
fn format_as_table_leaves_another_filter_on_the_sheet() {
    if skip() {
        return;
    }
    let table = [
        ["Item", "Amount", "", "Name", "Count"],
        ["Pen", "10", "", "Ann", "3"],
        ["Book", "25", "", "Bo", "4"],
    ];
    let (_dir, mut worker, doc) = open_book(&sheet_of(
        &table.iter().map(|cells| sparse(cells)).collect::<String>(),
    ));
    worker.run(&doc, "cell.goto", &["A1:B3"]).expect("marks");
    worker.run(&doc, "data.autofilter", &[]).expect("filters");
    worker
        .run(&doc, "table.style", &["D1:E3", STYLE, "", ""])
        .expect("formats");
    for column in [0, 3] {
        let filter = worker
            .values(&doc, &sheet::cell_query(sheet::FILTER, column, 0))
            .expect("the filter");
        assert!(
            !sheet::filter_values(&filter)
                .expect("parses")
                .entries
                .is_empty(),
            "column {column} filters"
        );
    }
}

/// Redo steps waiting.
fn redos(worker: &mut Worker, doc: &Doc) -> usize {
    let json = worker.values(doc, ".uno:Redo").expect("the redo history");
    let value: serde_json::Value = serde_json::from_str(&json).expect("parses");
    value["actions"].as_array().map_or(0, Vec::len)
}

#[test]
fn format_as_table_refuses_before_any_change_and_keeps_redo() {
    if skip() {
        return;
    }
    let array = r#"<table:table-row><table:table-cell><text:p>note</text:p></table:table-cell><table:table-cell table:formula="of:=[.A2:.B2]" table:number-matrix-columns-spanned="2" table:number-matrix-rows-spanned="1" office:value-type="float" office:value="0"/><table:table-cell office:value-type="float" office:value="0"/></table:table-row>"#;
    let head: String = [["Item", "Amount"], ["Pen", "10"], ["Book", "25"]]
        .iter()
        .map(|cells| row(cells))
        .collect();
    let (_dir, mut worker, doc) = open_book(&sheet_of(&format!("{head}{array}")));
    worker.run(&doc, "cell.goto", &["A1:B3"]).expect("marks");
    worker.run(&doc, "data.autofilter", &[]).expect("filters");
    worker.run(&doc, "edit.undo", &[]).expect("undoes");
    let (before, waiting) = (steps(&mut worker, &doc), redos(&mut worker, &doc));
    assert!(
        worker
            .run(&doc, "table.style", &["A1:B3", STYLE, "Total", ""])
            .is_err(),
        "half an array cannot move"
    );
    assert!(
        worker
            .run(
                &doc,
                "table.style",
                &["A1048574:B1048576", STYLE, "Total", ""]
            )
            .is_err(),
        "no row for the total"
    );
    assert_eq!(
        (steps(&mut worker, &doc), redos(&mut worker, &doc)),
        (before, waiting),
        "both histories stay"
    );
}

/// The shown text of `address`.
fn shown(worker: &mut Worker, doc: &Doc, address: &str) -> String {
    sheet::cell_at(
        &worker
            .values(doc, &sheet::cell_at_query(address))
            .expect("the cell"),
    )
    .expect("parses")
    .text
}

#[test]
fn named_tables_keep_filter_and_structured_refs_through_xlsx() {
    if skip() {
        return;
    }
    let (dir, mut worker, doc) = open_book(&book());
    worker
        .run(&doc, "table.style", &["A1:B3", STYLE, "", ""])
        .expect("formats");
    let before = steps(&mut worker, &doc);
    let tables = worker.tables(&doc).expect("the tables");
    assert_eq!(steps(&mut worker, &doc), before, "listing leaves undo");
    assert_eq!(tables.len(), 1, "one table");
    assert_eq!(tables[0].name, "Table1");
    assert_eq!(tables[0].headers, ["Item", "Amount"]);
    assert_eq!(tables[0].span(), "S!A1:B3");
    assert!(tables[0].filter, "the table filters");
    worker
        .run(&doc, "cell.set", &["S!D2", "=SUM(Table1[Amount])"])
        .expect("the sum");
    assert_eq!(shown(&mut worker, &doc, "S!D2"), "35");
    let xlsx = dir.path().join("named.xlsx");
    doc.save_as(&mut worker, &crate::file_url(&xlsx), "xlsx")
        .expect("saves xlsx");
    let again = worker
        .load(&crate::file_url(&xlsx))
        .expect("the xlsx loads");
    let tables = worker.tables(&again).expect("the tables");
    assert_eq!(tables[0].name, "Table1", "the name survives xlsx");
    assert!(tables[0].filter, "the filter survives xlsx");
    worker
        .run(&again, "cell.set", &["S!D2", "=SUM(Table1[Amount])"])
        .expect("the sum");
    assert_eq!(shown(&mut worker, &again, "S!D2"), "35", "the ref survives");
}

#[test]
fn a_table_takes_a_name_and_can_be_renamed() {
    if skip() {
        return;
    }
    let (_dir, mut worker, doc) = open_book(&book());
    let listed = worker.values(&doc, sheet::TABLES).unwrap_or_default();
    if !listed.contains("\"tables\"") {
        eprintln!("SKIP: the kernel does not list tables");
        return;
    }
    worker
        .run(&doc, "table.style", &["A1:B3", STYLE, "", "Sales"])
        .expect("formats");
    let tables = worker.tables(&doc).expect("the tables");
    assert_eq!(tables[0].name, "Sales");
    worker
        .run(&doc, "cell.set", &["S!D2", "=SUM(Sales[Amount])"])
        .expect("the sum");
    assert_eq!(shown(&mut worker, &doc, "S!D2"), "35");
    worker
        .run(&doc, "table.rename", &["Sales", "Costs"])
        .expect("renames");
    assert_eq!(worker.tables(&doc).expect("the tables")[0].name, "Costs");
    worker.run(&doc, "edit.undo", &[]).expect("undoes");
    assert_eq!(worker.tables(&doc).expect("the tables")[0].name, "Sales");
    assert!(
        worker
            .run(&doc, "table.style", &["A1:B3", STYLE, "", "A1"])
            .is_err(),
        "a cell name is refused"
    );
}

#[test]
fn format_as_table_leaves_a_filter_when_an_edge_column_is_empty() {
    if skip() {
        return;
    }
    let table = [
        ["Item", "Amount", "", "Name", "Count"],
        ["Pen", "10", "", "Ann", "3"],
        ["Book", "25", "", "Bo", "4"],
    ];
    let (_dir, mut worker, doc) = open_book(&sheet_of(
        &table.iter().map(|cells| sparse(cells)).collect::<String>(),
    ));
    worker.run(&doc, "cell.goto", &["A1:B3"]).expect("marks");
    worker.run(&doc, "data.autofilter", &[]).expect("filters");
    worker
        .run(&doc, "table.style", &["D1:F3", STYLE, "", ""])
        .expect("formats");
    for column in [0, 3] {
        let filter = worker
            .values(&doc, &sheet::cell_query(sheet::FILTER, column, 0))
            .expect("the filter");
        assert!(
            !sheet::filter_values(&filter)
                .expect("parses")
                .entries
                .is_empty(),
            "column {column} filters"
        );
    }
}
