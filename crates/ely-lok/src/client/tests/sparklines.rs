//! Sparklines on their own sheet, over others and in groups.

use super::analysis::{skip, spark_in, steps};
use super::rules::row;
use super::sheet::open_book;
use super::{HANG, poll_until};
use crate::{Doc, Events, Mouse, Worker, sheet};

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

#[test]
fn sparklines_read_their_sheet_wherever_it_goes() {
    if skip() {
        return;
    }
    let (dir, mut worker, doc) = open_book(&book());
    for (at, data) in [("E2", "S!A2:B2"), ("F2", "T!A2:B2")] {
        worker
            .run(&doc, "sparkline", &["insert", at, data, "line"])
            .expect("inserts");
    }
    let read = |worker: &mut crate::Worker, doc: &crate::Doc, sheet: &str| {
        ["E2", "F2"].map(|cell| {
            let seen = spark_in(worker, doc, &format!("{sheet}!{cell}"));
            seen.unwrap_or_else(|| panic!("none in {sheet}!{cell}")).1
        })
    };
    let start = read(&mut worker, &doc, "S");
    assert!(
        start[0].contains('S') && start[1].contains('T'),
        "{start:?}"
    );
    let run = |worker: &mut crate::Worker, on: &str, id: &str, values: &[&str]| {
        worker.run(&doc, "cell.goto", &[on]).expect("the sheet");
        let at = worker.now(&doc).expect("the revision");
        worker.run(&at, id, values).expect(id);
    };
    for (id, values) in [
        ("sheet.insert", &["New", "1"][..]),
        ("sheet.move", &["3", "false", "true"]),
    ] {
        run(&mut worker, "S!A1", id, values);
        assert_eq!(read(&mut worker, &doc, "S"), start, "{id}");
        worker.run(&doc, "edit.undo", &[]).expect("undoes");
        assert_eq!(read(&mut worker, &doc, "S"), start, "{id} undone");
    }
    // The copy stands first and reads itself, or T.
    run(&mut worker, "S!A1", "sheet.move", &["1", "true", "true"]);
    let copy = read(&mut worker, &doc, "S_2");
    assert!(copy[0].contains("S_2"), "{copy:?}");
    assert_eq!(copy[1], start[1]);
    assert_eq!(read(&mut worker, &doc, "S"), start, "copied");
    // S_2, S, T: the sheet before S goes, then T.
    run(&mut worker, "S!A1", "sheet.delete", &["1"]);
    assert_eq!(read(&mut worker, &doc, "S"), start, "one before it gone");
    run(&mut worker, "S!A1", "sheet.delete", &["2"]);
    let left = read(&mut worker, &doc, "S");
    assert_eq!(left, [start[0].clone(), String::new()], "T is gone");
    for kind in ["xlsx", "ods"] {
        let path = crate::file_url(&dir.path().join(format!("left.{kind}")));
        doc.save_as(&mut worker, &path, kind).expect("saves");
        let again = worker.load(&path).expect("loads");
        let seen = spark_in(&mut worker, &again, "S!E2").expect(kind);
        assert_eq!(seen.1, start[0], "{kind}");
        let lost = spark_in(&mut worker, &again, "S!F2");
        assert!(
            lost.as_ref().is_none_or(|(_, data)| data.is_empty()),
            "{kind}: {lost:?}"
        );
    }
    let saved = std::fs::read(dir.path().join("left.xlsx")).expect("reads");
    let parts = super::zip::entries(&saved);
    let (_, sheet) = parts
        .iter()
        .find(|(name, _)| name == "xl/worksheets/sheet1.xml")
        .expect("S");
    let sheet = String::from_utf8_lossy(sheet);
    assert_eq!(sheet.matches("<xm:f>").count(), 1, "no empty formula");
    worker.run(&doc, "edit.undo", &[]).expect("undoes");
    assert_eq!(read(&mut worker, &doc, "S"), start, "T is back");
}

#[test]
fn a_sparkline_undo_made_again_gets_its_data_back() {
    if skip() {
        return;
    }
    let (_dir, mut worker, doc) = open_book(&book());
    worker
        .run(&doc, "sparkline", &["insert", "S!E2", "T!A2:B2", "line"])
        .expect("inserts");
    let start = spark_in(&mut worker, &doc, "S!E2").expect("it is there");
    assert!(start.1.contains('T'), "{start:?}");
    let at = worker.now(&doc).expect("the revision");
    worker.run(&at, "sheet.delete", &["2"]).expect("T goes");
    let empty = spark_in(&mut worker, &doc, "S!E2").expect("it stays");
    assert_eq!(empty.1, "", "its data went with T");
    worker
        .run(&doc, "sparkline", &["delete", "S!E2", "", ""])
        .expect("deletes it");
    for round in 0..2 {
        assert_eq!(spark_in(&mut worker, &doc, "S!E2"), None, "{round}");
        worker.run(&doc, "edit.undo", &[]).expect("undoes");
        let again = spark_in(&mut worker, &doc, "S!E2");
        assert_eq!(again, Some(empty.clone()), "{round}: made again");
        worker.run(&doc, "edit.undo", &[]).expect("undoes");
        let back = spark_in(&mut worker, &doc, "S!E2");
        assert_eq!(back, Some(start.clone()), "{round}: T is back");
        for _ in 0..2 {
            worker.run(&doc, "edit.redo", &[]).expect("redoes");
        }
    }
}

#[test]
fn a_sparkline_at_the_sheet_s_edge_is_not_pushed_out() {
    if skip() {
        return;
    }
    let (_dir, mut worker, doc) = open_book(&book());
    for (edge, command, wrong) in [
        ("E1048576", "rows.insert_above", "E1"),
        ("XFD2", "columns.insert_before", "A2"),
    ] {
        worker
            .run(&doc, "sparkline", &["insert", edge, "A2:B2", "line"])
            .expect("inserts");
        let start = spark_in(&mut worker, &doc, edge).expect(edge);
        let before = steps(&mut worker, &doc);
        worker.run(&doc, "cell.goto", &["A1"]).expect("A1");
        let refused = worker.run(&doc, command, &[]).expect_err(command);
        assert!(crate::is_refused(&refused), "{command}: {refused}");
        // The step before it can still be undone.
        assert_eq!(steps(&mut worker, &doc), before, "{command}");
        assert_eq!(spark_in(&mut worker, &doc, edge), Some(start), "{command}");
        assert_eq!(spark_in(&mut worker, &doc, wrong), None, "{command}");
        worker.run(&doc, "edit.undo", &[]).expect("undoes");
        assert_eq!(spark_in(&mut worker, &doc, edge), None, "{command}");
    }
}

#[test]
fn a_refused_row_leaves_merged_cells_and_redo() {
    if skip() {
        return;
    }
    let (dir, mut worker, doc) = open_book(&book());
    worker.run(&doc, "cell.goto", &["A1:A2"]).expect("A1:A2");
    worker.run(&doc, "cells.merge", &["false"]).expect("merges");
    worker
        .run(&doc, "sparkline", &["insert", "E1048576", "A3:B3", "line"])
        .expect("inserts");
    worker.run(&doc, "cell.goto", &["C1"]).expect("C1");
    worker.run(&doc, "cell.enter", &["again"]).expect("types");
    worker.run(&doc, "edit.undo", &[]).expect("undoes");
    let before = steps(&mut worker, &doc);
    // The new row would part A1 from A2.
    worker.run(&doc, "cell.goto", &["B2"]).expect("B2");
    let refused = worker
        .run(&doc, "rows.insert_above", &[])
        .expect_err("the sheet is full");
    assert!(crate::is_refused(&refused), "{refused}");
    assert_eq!(steps(&mut worker, &doc), before, "undo as it was");
    worker.run(&doc, "edit.redo", &[]).expect("redo is left");
    let path = dir.path().join("kept.fods");
    doc.save_as(&mut worker, &crate::file_url(&path), "fods")
        .expect("saves");
    let saved = std::fs::read_to_string(path).expect("reads");
    assert!(saved.contains(">again<"), "C1 is typed again");
    assert!(
        saved.contains("number-rows-spanned=\"2\""),
        "A1:A2 is one cell"
    );
}

/// Drags the selection from A1 to C1, as one step.
fn drag(worker: &mut Worker, doc: &Doc) {
    let before = steps(worker, doc);
    // Past the threshold inside A1, then to C1.
    for (kind, x) in [
        (0, 200),
        (2, 500),
        (2, 700),
        (2, 3000),
        (2, 3100),
        (1, 3100),
    ] {
        let event = Mouse {
            kind,
            x,
            y: 100,
            count: 1,
            buttons: 1,
            modifiers: 0,
        };
        worker.post_mouse(doc, event).expect("the event posts");
    }
    let mut now = before;
    poll_until(worker, doc, &Events::default(), HANG, |_| true);
    let end = std::time::Instant::now() + HANG;
    while now == before && std::time::Instant::now() < end {
        now = steps(worker, doc);
    }
    assert_eq!(now, before + 1, "the cells moved, as one step");
}

#[test]
fn undoing_a_drag_gives_sparklines_their_cells_back() {
    if skip() {
        return;
    }
    // Outside the moved cells, then among them.
    for (dragged, from, to) in [("A1:A3", "E2", "E2"), ("A1:A4", "A4", "C4")] {
        let (_dir, mut worker, doc) = open_book(&book());
        worker
            .run(&doc, "sparkline", &["insert", from, "A1:A3", "line"])
            .expect("inserts");
        let old = spark_in(&mut worker, &doc, from).expect("it is there");
        worker.run(&doc, "cell.goto", &[dragged]).expect("goes");
        drag(&mut worker, &doc);
        let moved = spark_in(&mut worker, &doc, to).expect("it stays");
        assert!(moved.1.contains('C'), "it follows them: {moved:?}");
        for _ in 0..2 {
            worker.run(&doc, "edit.undo", &[]).expect("undoes");
            assert_eq!(spark_in(&mut worker, &doc, from).as_ref(), Some(&old));
            if from != to {
                assert_eq!(spark_in(&mut worker, &doc, to), None, "none left");
            }
            worker.run(&doc, "edit.redo", &[]).expect("redoes");
            assert_eq!(spark_in(&mut worker, &doc, to).as_ref(), Some(&moved));
        }
    }
}

/// How many rows the one merged cell spans.
fn spanned(worker: &mut Worker, doc: &Doc, dir: &std::path::Path) -> Option<u32> {
    let path = dir.join("spanned.fods");
    doc.save_as(worker, &crate::file_url(&path), "fods")
        .expect("saves");
    let saved = std::fs::read_to_string(path).expect("reads");
    let (_, rest) = saved.split_once("number-rows-spanned=\"")?;
    rest.split('"').next()?.parse().ok()
}

/// A1 stays locked; its merged cells lose a row.
#[test]
fn a_row_deleted_on_a_protected_sheet_leaves_cells_merged() {
    if skip() {
        return;
    }
    let (dir, mut worker, doc) = open_book(&book());
    worker.run(&doc, "cell.goto", &["2:2"]).expect("row 2");
    worker.run(&doc, "cells.lock", &["false"]).expect("unlocks");
    worker.run(&doc, "cell.goto", &["A1:A3"]).expect("A1:A3");
    worker.run(&doc, "cells.merge", &["false"]).expect("merges");
    let allow = ["selectLocked", "selectUnlocked", "deleteRows"].map(String::from);
    worker
        .run(&doc, "sheet.protect", &[&sheet::protect_json("pw", &allow)])
        .expect("protects");
    worker.run(&doc, "cell.goto", &["B2"]).expect("B2");
    worker.run(&doc, "rows.delete", &[]).expect("deletes");
    assert_eq!(spanned(&mut worker, &doc, dir.path()), Some(2));
    worker.run(&doc, "edit.undo", &[]).expect("undoes");
    assert_eq!(spanned(&mut worker, &doc, dir.path()), Some(3), "undone");
    worker.run(&doc, "edit.redo", &[]).expect("redoes");
    assert_eq!(spanned(&mut worker, &doc, dir.path()), Some(2), "redone");
}

/// The merged cells are locked, yet rows may be added.
#[test]
fn rows_on_a_protected_sheet_leave_merged_cells() {
    if skip() {
        return;
    }
    let allow = ["selectLocked", "selectUnlocked", "insertRows"].map(String::from);
    let protect = sheet::protect_json("pw", &allow);
    for full in [true, false] {
        let (dir, mut worker, doc) = open_book(&book());
        worker.run(&doc, "cell.goto", &["A1:A3"]).expect("A1:A3");
        worker.run(&doc, "cells.merge", &["false"]).expect("merges");
        if full {
            worker
                .run(&doc, "sparkline", &["insert", "E1048576", "A4:B4", "line"])
                .expect("inserts");
        }
        // The kernel offers new rows only from unlocked cells.
        worker.run(&doc, "cell.goto", &["B2"]).expect("B2");
        worker.run(&doc, "cells.lock", &["false"]).expect("unlocks");
        worker
            .run(&doc, "sheet.protect", &[&protect])
            .expect("protects");
        worker.run(&doc, "cell.goto", &["B2"]).expect("B2");
        let added = worker.run(&doc, "rows.insert_above", &[]);
        assert_eq!(added.is_err(), full, "{added:?}");
        let want = if full { 3 } else { 4 };
        assert_eq!(spanned(&mut worker, &doc, dir.path()), Some(want));
        if !full {
            worker.run(&doc, "edit.undo", &[]).expect("undoes");
            assert_eq!(spanned(&mut worker, &doc, dir.path()), Some(3), "undone");
        }
    }
}
