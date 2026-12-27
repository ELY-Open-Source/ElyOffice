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

#[test]
fn a_copied_sheet_leaves_the_protected_one_its_kind() {
    if skip() {
        return;
    }
    let (_dir, mut worker, doc) = open_book(&book());
    worker
        .run(&doc, "sparkline", &["insert", "E2", "A2:B2", "line"])
        .expect("inserts");
    // The copy shares the group and has no protection.
    let at = worker.now(&doc).expect("the revision");
    worker
        .run(&at, "sheet.move", &["3", "true", "true"])
        .expect("copies S");
    let sheets = doc.sheets(&mut worker).expect("the sheets").list;
    assert_eq!(sheets.last().expect("the copy").name, "S_2");
    // S's moves to E3, which stays locked.
    worker.run(&doc, "cell.goto", &["S!A2"]).expect("S");
    worker
        .run(&doc, "rows.insert_above", &[])
        .expect("a row above");
    worker.run(&doc, "cell.goto", &["E2"]).expect("E2");
    worker
        .run(&doc, "cells.lock", &["false"])
        .expect("E2 may change");
    worker
        .run(&doc, "sheet.protect", &[&sheet::protect_json("pw", &[])])
        .expect("protects S");
    worker
        .run(&doc, "cell.goto", &["S_2!E2"])
        .expect("the copy");
    let refused = worker
        .run(&doc, "sparkline", &["change", "E2", "A2:B2", "column"])
        .expect_err("S is protected");
    assert!(crate::is_refused(&refused), "{refused}");
    for cell in ["S!E3", "S_2!E2"] {
        let kept = spark_in(&mut worker, &doc, cell).expect("still there");
        assert_eq!(kept.0, "line", "{cell}");
    }
}

#[test]
fn sparklines_move_with_their_rows_and_columns() {
    if skip() {
        return;
    }
    let (dir, mut worker, doc) = open_book(&book());
    for (at, data) in [("E2", "A2:B2"), ("F1", "A1:A4")] {
        worker
            .run(&doc, "sparkline", &["insert", at, data, "line"])
            .expect("inserts");
    }
    let start = [("E2", "A2:B2"), ("F1", "A1:A4")];
    for (cursor, command, want) in [
        (
            "A1",
            "rows.insert_above",
            [("E3", "A3:B3"), ("F2", "A2:A5")],
        ),
        (
            "A2",
            "rows.insert_above",
            [("E3", "A3:B3"), ("F1", "A1:A5")],
        ),
        ("A3", "rows.delete", [("E2", "A2:B2"), ("F1", "A1:A3")]),
        ("A4", "rows.delete", [("E2", "A2:B2"), ("F1", "A1:A3")]),
        (
            "A1",
            "columns.insert_before",
            [("F2", "B2:C2"), ("G1", "B1:B4")],
        ),
        ("C1", "columns.delete", [("D2", "A2:B2"), ("E1", "A1:A4")]),
    ] {
        worker.run(&doc, "cell.goto", &[cursor]).expect("the cell");
        worker.run(&doc, command, &[]).expect(command);
        for (at, data) in want {
            let seen = spark_in(&mut worker, &doc, at);
            let seen = seen.unwrap_or_else(|| panic!("{command} at {cursor}: none in {at}"));
            assert!(
                seen.1.replace('$', "").ends_with(data),
                "{command}: {seen:?}"
            );
        }
        assert_eq!(spark_in(&mut worker, &doc, "E4"), None, "{command}");
        worker.run(&doc, "edit.undo", &[]).expect("undoes");
        for (at, data) in start {
            let seen = spark_in(&mut worker, &doc, at);
            let seen = seen.unwrap_or_else(|| panic!("{command} undone: none in {at}"));
            assert!(
                seen.1.replace('$', "").ends_with(data),
                "undone {command}: {seen:?}"
            );
        }
    }
    // The row that holds one goes, and comes back whole.
    worker.run(&doc, "cell.goto", &["A2"]).expect("row 2");
    worker.run(&doc, "rows.delete", &[]).expect("deletes it");
    assert_eq!(spark_in(&mut worker, &doc, "E2"), None);
    worker.run(&doc, "edit.undo", &[]).expect("undoes");
    let back = spark_in(&mut worker, &doc, "E2").expect("it is back");
    assert!(back.1.replace('$', "").ends_with("A2:B2"), "{back:?}");
    // A saved file says the new place.
    worker.run(&doc, "cell.goto", &["A1"]).expect("row 1");
    worker.run(&doc, "rows.insert_above", &[]).expect("a row");
    for kind in ["xlsx", "ods"] {
        let path = crate::file_url(&dir.path().join(format!("moved.{kind}")));
        doc.save_as(&mut worker, &path, kind).expect("saves");
        let again = worker.load(&path).expect("loads");
        let seen = spark_in(&mut worker, &again, "S!E3").expect(kind);
        assert!(
            seen.1.replace('$', "").ends_with("A3:B3"),
            "{kind}: {seen:?}"
        );
        assert_eq!(spark_in(&mut worker, &again, "S!E2"), None, "{kind}");
    }
}
