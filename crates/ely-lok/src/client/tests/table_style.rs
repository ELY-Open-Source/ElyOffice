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
    let tables = sheet::read_tables(&mut worker, &doc).expect("the tables");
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
    let tables = sheet::read_tables(&mut worker, &again).expect("the tables");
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
    worker
        .run(&doc, "table.style", &["A1:B3", STYLE, "", "Sales"])
        .expect("formats");
    let tables = sheet::read_tables(&mut worker, &doc).expect("the tables");
    assert_eq!(tables[0].name, "Sales");
    worker
        .run(&doc, "cell.set", &["S!D2", "=SUM(Sales[Amount])"])
        .expect("the sum");
    assert_eq!(shown(&mut worker, &doc, "S!D2"), "35");
    worker
        .run(&doc, "table.rename", &["Sales", "Costs"])
        .expect("renames");
    assert_eq!(
        sheet::read_tables(&mut worker, &doc).expect("the tables")[0].name,
        "Costs"
    );
    let formula = |worker: &mut Worker| {
        worker.run(&doc, "cell.set", &["S!B2", "20"]).expect("new");
        let (text, formula) = both(worker, &doc, "S!D2");
        worker.run(&doc, "edit.undo", &[]).expect("back to 10");
        assert_eq!(text, "45", "{formula} still follows the cells");
        formula
    };
    assert_eq!(formula(&mut worker), "=SUM(Costs[Amount])");
    worker.run(&doc, "edit.undo", &[]).expect("undoes");
    assert_eq!(
        sheet::read_tables(&mut worker, &doc).expect("the tables")[0].name,
        "Sales"
    );
    assert_eq!(formula(&mut worker), "=SUM(Sales[Amount])");
}

/// The set folds U+212A to k; upper case does not.
#[test]
fn a_name_the_set_holds_folded_is_taken() {
    if skip() {
        return;
    }
    let (_dir, mut worker, doc) = open_book(&book());
    for (area, name) in [("A1:B3", "Costs"), ("F1:G3", "SalesK")] {
        worker
            .run(&doc, "table.style", &[area, STYLE, "", name])
            .expect("formats");
    }
    worker
        .run(&doc, "cell.set", &["S!D2", "=SUM(Costs[Amount])"])
        .expect("the sum");
    let before = both(&mut worker, &doc, "S!D2");
    let refused = worker
        .run(&doc, "table.rename", &["Costs", "Sales\u{212A}"])
        .expect_err("the name is taken");
    assert!(crate::is_refused(&refused), "{refused}");
    let mut names: Vec<String> = sheet::read_tables(&mut worker, &doc)
        .expect("the tables")
        .into_iter()
        .map(|table| table.name)
        .collect();
    names.sort();
    assert_eq!(names, ["Costs", "SalesK"]);
    assert_eq!(both(&mut worker, &doc, "S!D2"), before);
}

/// The shown text and the formula of `address`.
fn both(worker: &mut Worker, doc: &Doc, address: &str) -> (String, String) {
    let read = worker
        .values(doc, &sheet::cell_at_query(address))
        .expect("the cell");
    let cell = sheet::cell_at(&read).expect("parses");
    (cell.text, cell.input)
}

#[test]
fn a_renamed_table_keeps_its_references_through_xlsx() {
    if skip() {
        return;
    }
    let (dir, mut worker, doc) = open_book(&book());
    worker
        .run(&doc, "table.style", &["A1:B3", STYLE, "", "Sales"])
        .expect("formats");
    worker
        .run(&doc, "cell.set", &["S!D2", "=SUM(Sales[Amount])"])
        .expect("the sum");
    worker
        .run(&doc, "table.rename", &["Sales", "Costs"])
        .expect("renames");
    let xlsx = dir.path().join("renamed.xlsx");
    doc.save_as(&mut worker, &crate::file_url(&xlsx), "xlsx")
        .expect("saves xlsx");
    let again = worker.load(&crate::file_url(&xlsx)).expect("reloads");
    let tables = sheet::read_tables(&mut worker, &again).expect("the tables");
    assert_eq!(tables[0].name, "Costs");
    assert_eq!(tables[0].headers, ["Item", "Amount"]);
    worker
        .run(&again, "cell.set", &["S!B2", "20"])
        .expect("a new amount");
    let (text, formula) = both(&mut worker, &again, "S!D2");
    assert_eq!(text, "45", "{formula}");
}

#[test]
fn a_doubled_or_empty_header_names_its_own_column() {
    if skip() {
        return;
    }
    let rows = sparse(&["Amount", "Amount", ""]);
    let (_dir, mut worker, doc) = open_book(&sheet_of(&rows));
    let numbers = r#"[["1","10","100"],["2","20","200"]]"#;
    worker
        .run(&doc, "range.set", &["S!A2:C3", numbers])
        .expect("the numbers");
    worker
        .run(&doc, "table.style", &["A1:C3", STYLE, "", "Sales"])
        .expect("formats");
    let table = sheet::read_tables(&mut worker, &doc)
        .expect("the tables")
        .remove(0);
    assert_eq!(table.headers.len(), 3, "{:?}", table.headers);
    for (header, want) in table.headers.iter().zip(["3", "30", "300"]) {
        let sum = format!("=SUM({})", sheet::reference(&table.name, header));
        worker
            .run(&doc, "cell.set", &["S!E2", &sum])
            .expect("the sum");
        assert_eq!(shown(&mut worker, &doc, "S!E2"), want, "{sum}");
    }
}

#[test]
fn a_table_named_by_itself_passes_defined_names_by() {
    if skip() {
        return;
    }
    let (_dir, mut worker, doc) = open_book(&book());
    worker
        .run(&doc, "names.define", &["Table1", "$S.$B$2", ""])
        .expect("a workbook name");
    worker
        .run(&doc, "table.style", &["A1:B3", STYLE, "", ""])
        .expect("formats");
    let tables = sheet::read_tables(&mut worker, &doc).expect("the tables");
    assert_eq!(tables[0].name, "Table2");
}

#[test]
fn a_table_on_protected_cells_keeps_its_name() {
    if skip() {
        return;
    }
    let two = book().replace(
        "</office:spreadsheet>",
        "<table:table table:name=\"T\"/></office:spreadsheet>",
    );
    let (_dir, mut worker, doc) = open_book(&two);
    worker
        .run(&doc, "table.style", &["A1:B3", STYLE, "", "Sales"])
        .expect("formats");
    worker
        .run(&doc, "sheet.protect", &[&sheet::protect_json("pw", &[])])
        .expect("protects");
    worker.run(&doc, "cell.goto", &["T!A1"]).expect("leaves");
    let refused = worker
        .run(&doc, "table.rename", &["Sales", "Costs"])
        .expect_err("its cells are protected");
    assert!(crate::is_refused(&refused), "{refused}");
    let tables = sheet::read_tables(&mut worker, &doc).expect("the tables");
    assert_eq!(tables[0].name, "Sales");
}

/// The workbook saved as flat XML.
fn flat(dir: &tempfile::TempDir, worker: &mut Worker, doc: &Doc, name: &str) -> String {
    let out = dir.path().join(name);
    doc.save_as(worker, &crate::file_url(&out), "fods")
        .expect("the save works");
    std::fs::read_to_string(&out).expect("the save reads")
}

#[test]
fn a_name_no_table_can_take_changes_no_cell() {
    if skip() {
        return;
    }
    let (dir, mut worker, doc) = open_book(&book());
    worker
        .run(&doc, "table.style", &["A1:B3", STYLE, "", "Sales"])
        .expect("formats");
    let before = steps(&mut worker, &doc);
    let plain = flat(&dir, &mut worker, &doc, "before.fods");
    for (range, name) in [
        ("D1:E3", "A1"),
        ("D1:E3", "R1C1"),
        ("D1:E3", "Net.Sales"),
        // Taken, in any case.
        ("D1:E3", "SALES"),
        // The cells already belong to a table that filters.
        ("A1:B3", "Costs"),
    ] {
        let refused = worker
            .run(&doc, "table.style", &[range, STYLE, "", name])
            .expect_err(name);
        assert!(crate::is_refused(&refused), "{name}: {refused}");
    }
    let refused = worker
        .run(&doc, "table.rename", &["Sales", "B2"])
        .expect_err("a cell name");
    assert!(crate::is_refused(&refused), "{refused}");
    assert_eq!(steps(&mut worker, &doc), before, "no undo step");
    let after = flat(&dir, &mut worker, &doc, "after.fods");
    let styles = |xml: &str| xml.matches("<style:style ").count();
    assert_eq!(styles(&plain), styles(&after), "no cell was styled");
    let tables = sheet::read_tables(&mut worker, &doc).expect("the tables");
    assert_eq!(tables.len(), 1);
    assert_eq!(tables[0].name, "Sales");
}

#[test]
fn a_reference_to_a_header_with_brackets_computes() {
    if skip() {
        return;
    }
    let rows: String = [["Item", "Net [#] 'a'"], ["Pen", "10"], ["Book", "25"]]
        .iter()
        .map(|cells| row(cells))
        .collect();
    let (_dir, mut worker, doc) = open_book(&sheet_of(&rows));
    worker
        .run(&doc, "table.style", &["A1:B3", STYLE, "", "Sales"])
        .expect("formats");
    let table = sheet::read_tables(&mut worker, &doc)
        .expect("the tables")
        .remove(0);
    let sum = format!("=SUM({})", sheet::reference(&table.name, &table.headers[1]));
    worker
        .run(&doc, "cell.set", &["S!D2", &sum])
        .expect("the sum");
    assert_eq!(shown(&mut worker, &doc, "S!D2"), "35", "{sum}");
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
