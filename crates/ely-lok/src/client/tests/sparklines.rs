//! Sparklines on their own sheet, over others and in groups.

use super::analysis::{skip, spark_in, steps};
use super::rules::row;
use super::sheet::open_book;
use crate::sheet;

/// Sheets S and T, two columns of numbers each.
fn book() -> String {
    let rows: String = [["1", "4"], ["2", "3"], ["3", "2"], ["4", "1"]]
        .iter()
        .map(|cells| row(cells))
        .collect();
    let tables: String = ["S", "T"]
        .iter()
        .map(|name| format!(r#"<table:table table:name="{name}">{rows}</table:table>"#))
        .collect();
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
 xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0"
 xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.spreadsheet">
 <office:body><office:spreadsheet>{tables}</office:spreadsheet></office:body>
</office:document>"#
    )
}

#[test]
fn an_address_without_a_sheet_is_on_the_current_one() {
    if skip() {
        return;
    }
    let (_dir, mut worker, doc) = open_book(&book());
    worker.run(&doc, "cell.goto", &["T!A1"]).expect("T");
    worker
        .run(&doc, "sparkline", &["insert", "E2", "A1:A4", "line"])
        .expect("inserts");
    let (_, data) = spark_in(&mut worker, &doc, "T!E2").expect("it is on T");
    assert!(data.contains('T') && !data.contains('S'), "{data}");
    assert_eq!(spark_in(&mut worker, &doc, "S!E2"), None, "none on S");
}

#[test]
fn undoing_one_put_over_others_brings_them_back() {
    if skip() {
        return;
    }
    let (_dir, mut worker, doc) = open_book(&book());
    worker
        .run(&doc, "sparkline", &["insert", "E2", "A1:A4", "line"])
        .expect("inserts");
    let old = spark_in(&mut worker, &doc, "E2").expect("the first");
    let before = steps(&mut worker, &doc);
    worker
        .run(&doc, "sparkline", &["insert", "E2:E3", "A2:B3", "column"])
        .expect("inserts over it");
    assert_eq!(steps(&mut worker, &doc), before + 1, "one step");
    let new = spark_in(&mut worker, &doc, "E2").expect("the second");
    assert_eq!(new.0, "column");
    worker.run(&doc, "edit.undo", &[]).expect("undoes");
    assert_eq!(spark_in(&mut worker, &doc, "E2"), Some(old));
    assert_eq!(spark_in(&mut worker, &doc, "E3"), None);
    worker.run(&doc, "edit.redo", &[]).expect("redoes");
    assert_eq!(spark_in(&mut worker, &doc, "E2"), Some(new));
}

#[test]
fn a_group_with_a_protected_cell_keeps_its_kind() {
    if skip() {
        return;
    }
    let (_dir, mut worker, doc) = open_book(&book());
    worker
        .run(&doc, "sparkline", &["insert", "E2:E3", "A2:B3", "line"])
        .expect("inserts");
    worker.run(&doc, "cell.goto", &["E2"]).expect("E2");
    worker
        .run(&doc, "cells.lock", &["false"])
        .expect("E2 may change");
    worker
        .run(&doc, "sheet.protect", &[&sheet::protect_json("pw", &[])])
        .expect("protects");
    let refused = worker
        .run(&doc, "sparkline", &["change", "E2", "A2:B2", "column"])
        .expect_err("E3 is protected");
    assert!(crate::is_refused(&refused), "{refused}");
    for cell in ["E2", "E3"] {
        let kept = spark_in(&mut worker, &doc, cell).expect("still there");
        assert_eq!(kept.0, "line", "{cell}");
    }
    // A copied sheet shares the group.
    let at = worker.now(&doc).expect("the revision");
    worker
        .run(&at, "sheet.move", &["3", "true", "true"])
        .expect("copies S");
    let sheets = doc.sheets(&mut worker).expect("the sheets").list;
    let copy = format!("{}!E2", sheets.last().expect("the copy").name);
    assert_eq!(copy, "S_2!E2");
    worker.run(&doc, "cell.goto", &[&copy]).expect("the copy");
    let refused = worker
        .run(&doc, "sparkline", &["change", &copy, "A2:B2", "column"])
        .expect_err("S is protected");
    assert!(crate::is_refused(&refused), "{refused}");
    let kept = spark_in(&mut worker, &doc, "S!E2").expect("still there");
    assert_eq!(kept.0, "line");
    worker.run(&doc, "cell.goto", &["S!E2"]).expect("S again");
    // Its own data is its own.
    worker
        .run(&doc, "sparkline", &["change", "E2", "A3:B3", "line"])
        .expect("new data");
    let (own, other) = (
        spark_in(&mut worker, &doc, "E2").expect("E2").1,
        spark_in(&mut worker, &doc, "E3").expect("E3").1,
    );
    assert_eq!(own, other, "both draw row 3 now");
}
