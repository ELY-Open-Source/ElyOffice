//! An AutoFilter range keeps its rows (TABLE-08).

use super::sheet::open_book;
use super::*;
use crate::sheet;

/// A header, three numbers and their total right under them.
const BLOCK: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
 xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0"
 xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.spreadsheet">
 <office:body><office:spreadsheet><table:table table:name="S">
 <table:table-row><table:table-cell><text:p>Name</text:p></table:table-cell></table:table-row>
 <table:table-row><table:table-cell office:value-type="float" office:value="1"><text:p>1</text:p></table:table-cell></table:table-row>
 <table:table-row><table:table-cell office:value-type="float" office:value="2"><text:p>2</text:p></table:table-cell></table:table-row>
 <table:table-row><table:table-cell office:value-type="float" office:value="3"><text:p>3</text:p></table:table-cell></table:table-row>
 <table:table-row><table:table-cell office:value-type="float" office:value="6"><text:p>6</text:p></table:table-cell></table:table-row>
 </table:table></office:spreadsheet></office:body>
</office:document>"#;

/// Two blocks: A1:A5 as in `BLOCK`, and D1:D3.
const TWO: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
 xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0"
 xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.spreadsheet">
 <office:body><office:spreadsheet><table:table table:name="S">
 <table:table-row><table:table-cell><text:p>Name</text:p></table:table-cell><table:table-cell table:number-columns-repeated="2"/><table:table-cell><text:p>Other</text:p></table:table-cell></table:table-row>
 <table:table-row><table:table-cell office:value-type="float" office:value="1"><text:p>1</text:p></table:table-cell><table:table-cell table:number-columns-repeated="2"/><table:table-cell office:value-type="float" office:value="9"><text:p>9</text:p></table:table-cell></table:table-row>
 <table:table-row><table:table-cell office:value-type="float" office:value="2"><text:p>2</text:p></table:table-cell><table:table-cell table:number-columns-repeated="2"/><table:table-cell office:value-type="float" office:value="10"><text:p>10</text:p></table:table-cell></table:table-row>
 <table:table-row><table:table-cell office:value-type="float" office:value="3"><text:p>3</text:p></table:table-cell></table:table-row>
 <table:table-row><table:table-cell office:value-type="float" office:value="6"><text:p>6</text:p></table:table-cell></table:table-row>
 </table:table></office:spreadsheet></office:body>
</office:document>"#;

/// The book saved as flat XML.
fn saved(worker: &mut Worker, doc: &Doc, dir: &std::path::Path) -> String {
    let out = dir.join("kept.fods");
    doc.save_as(worker, &crate::file_url(&out), "fods")
        .expect("saves");
    std::fs::read_to_string(&out).expect("the saved book")
}

/// Whether the row holding `value` is hidden by a filter.
fn hidden(xml: &str, value: &str) -> bool {
    let before = &xml[..xml
        .find(&format!("office:value=\"{value}\""))
        .expect("the value")];
    before[before.rfind("<table:table-row").expect("its row")..]
        .contains("table:visibility=\"filter\"")
}

/// Column A's filter entries.
fn entries(worker: &mut Worker, doc: &Doc) -> Vec<String> {
    let query = sheet::cell_query(sheet::FILTER, 0, 0);
    let json = worker.values(doc, &query).expect("the entries");
    sheet::filter_values(&json)
        .expect("parses")
        .entries
        .into_iter()
        .map(|e| e.text)
        .collect()
}

/// A book with an AutoFilter set on `marked`.
fn filtered(marked: &str) -> (tempfile::TempDir, Worker, Doc) {
    let (dir, mut worker, doc) = open_book(BLOCK);
    worker
        .run(&doc, "cell.goto", &[marked])
        .expect("marks the cells");
    worker.run(&doc, "data.autofilter", &[]).expect("filters");
    (dir, worker, doc)
}

/// Keeps 1: the saved range, and whether the total hides.
fn keep_one(worker: &mut Worker, doc: &Doc, dir: &std::path::Path) -> (String, bool) {
    worker.run(doc, "cell.goto", &["A1"]).expect("A1");
    let one = r#"{"column":0,"conditions":[{"op":"values","values":["1"]}]}"#;
    worker.run(doc, "data.filter", &[one]).expect("keeps 1");
    let xml = saved(worker, doc, dir);
    let range = xml
        .split("table:target-range-address=\"")
        .nth(1)
        .expect("a filter range");
    (
        range[..range.find('"').expect("closed")].to_string(),
        hidden(&xml, "6"),
    )
}

#[test]
fn an_autofilter_on_a_marked_block_leaves_the_row_below_out() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = filtered("A1:A4");
    assert_eq!(
        entries(&mut worker, &doc),
        ["1", "2", "3"],
        "the total below stays out"
    );
    assert_eq!(
        keep_one(&mut worker, &doc, dir.path()),
        ("S.A1:S.A4".into(), false),
        "applied from one cell"
    );
}

#[test]
fn an_autofilter_on_one_cell_takes_the_data_area() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (_dir, mut worker, doc) = filtered("A1");
    assert_eq!(
        entries(&mut worker, &doc),
        ["1", "2", "3", "6"],
        "the whole column of data"
    );
}

#[test]
fn off_and_undone_or_set_on_a_filtered_block_the_rows_stay() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (_dir, mut worker, doc) = filtered("A1:A4");
    worker.run(&doc, "cell.goto", &["A1"]).expect("A1");
    worker.run(&doc, "data.autofilter", &[]).expect("off");
    worker.run(&doc, "edit.undo", &[]).expect("back on");
    assert_eq!(
        entries(&mut worker, &doc),
        ["1", "2", "3"],
        "undo keeps the rows"
    );
    let (_dir, mut worker, doc) = open_book(BLOCK);
    worker
        .run(&doc, "cell.goto", &["A1:A4"])
        .expect("marks the block");
    let one = r#"{"conditions":[{"field":0,"op":"equals","value":"1"}]}"#;
    worker
        .run(&doc, "data.filter", &[one])
        .expect("a standard filter");
    worker
        .run(&doc, "cell.goto", &["A1:A4"])
        .expect("marks it again");
    worker.run(&doc, "data.autofilter", &[]).expect("filters");
    assert_eq!(
        entries(&mut worker, &doc),
        ["1", "2", "3"],
        "a filtered block keeps its rows"
    );
}

#[test]
fn a_saved_autofilter_range_keeps_its_rows_when_reopened() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    for format in ["xlsx", "ods"] {
        let (dir, mut worker, doc) = filtered("A1:A4");
        let path = dir.path().join(format!("book.{format}"));
        doc.save_as(&mut worker, &crate::file_url(&path), format)
            .expect("saves");
        worker.close_doc(doc).expect("closes");
        let doc = worker.load(&crate::file_url(&path)).expect("reopens");
        assert_eq!(entries(&mut worker, &doc), ["1", "2", "3"], "{format}");
        assert_eq!(
            keep_one(&mut worker, &doc, dir.path()),
            ("S.A1:S.A4".into(), false),
            "{format}"
        );
    }
}

#[test]
fn one_cell_in_another_block_filters_that_block() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = open_book(TWO);
    worker
        .run(&doc, "cell.goto", &["A1:A4"])
        .expect("marks the block");
    worker.run(&doc, "data.autofilter", &[]).expect("filters A");
    worker.run(&doc, "cell.goto", &["D1"]).expect("D1");
    let nine = r#"{"conditions":[{"field":3,"op":"equals","value":"9"}]}"#;
    worker.run(&doc, "data.filter", &[nine]).expect("keeps 9");
    let xml = saved(&mut worker, &doc, dir.path());
    assert!(hidden(&xml, "10") && !hidden(&xml, "9"), "D keeps 9 alone");
    assert!(
        !hidden(&xml, "3") && !hidden(&xml, "6"),
        "A's rows past D stay"
    );
    let (_dir, mut worker, doc) = open_book(TWO);
    worker
        .run(&doc, "cell.goto", &["A1:A4"])
        .expect("marks the block");
    worker.run(&doc, "data.autofilter", &[]).expect("filters A");
    worker.run(&doc, "cell.goto", &["D1"]).expect("D1");
    worker.run(&doc, "data.autofilter", &[]).expect("filters D");
    let json = worker
        .values(&doc, &sheet::cell_query(sheet::FILTER, 3, 0))
        .expect("D's entries");
    let entries: Vec<String> = sheet::filter_values(&json)
        .expect("parses")
        .entries
        .into_iter()
        .map(|e| e.text)
        .collect();
    assert_eq!(entries, ["9", "10"], "an AutoFilter from D1 is D's");
}

/// A text-only column: no cell looks like a header.
const WORDS: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
 xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0"
 xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.spreadsheet">
 <office:body><office:spreadsheet><table:table table:name="S">
 <table:table-row><table:table-cell><text:p>Name</text:p></table:table-cell></table:table-row>
 <table:table-row><table:table-cell><text:p>a</text:p></table:table-cell></table:table-row>
 <table:table-row><table:table-cell><text:p>b</text:p></table:table-cell></table:table-row>
 </table:table></office:spreadsheet></office:body>
</office:document>"#;

#[test]
fn a_whole_column_without_a_clear_header_filters_from_its_first_row() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (_dir, mut worker, doc) = open_book(WORDS);
    worker
        .run(&doc, "cell.goto", &["A:A"])
        .expect("marks the column");
    worker
        .run(&doc, "data.autofilter", &[])
        .expect("filters without asking");
    doc.paint_tile(&mut worker, (0, 0, 3840, 3840), (256, 256))
        .expect("the buttons paint");
    // The whole column holds blanks too.
    assert_eq!(
        entries(&mut worker, &doc),
        ["", "a", "b"],
        "the first row heads"
    );
}

#[test]
fn each_value_counts_its_rows_case_folded_and_by_shown_text() {
    let row = |text: &str| {
        match text {
        "" => "<table:table-row><table:table-cell/></table:table-row>".to_string(),
        "#1" => r#"<table:table-row><table:table-cell office:value-type="float" office:value="1"><text:p>1</text:p></table:table-cell></table:table-row>"#.to_string(),
        text => format!("<table:table-row><table:table-cell><text:p>{text}</text:p></table:table-cell></table:table-row>"),
    }
    };
    let rows: String = ["Name", "a", "A", "b", "a", "", "c", "#1", "1"]
        .map(row)
        .concat();
    let book = BLOCK.replace(
        &BLOCK[BLOCK.find("<table:table-row>").expect("rows")
            ..BLOCK.find("</table:table>").expect("end")],
        &rows,
    );
    let (_dir, mut worker, doc) = open_book(&book);
    worker
        .run(&doc, "cell.goto", &["A1:A9"])
        .expect("marks the cells");
    worker.run(&doc, "data.autofilter", &[]).expect("filters");
    let json = worker
        .values(&doc, &sheet::cell_query(sheet::FILTER, 0, 0))
        .expect("the entries");
    let mut counts: Vec<(String, u32)> = sheet::filter_values(&json)
        .expect("parses")
        .entries
        .into_iter()
        .map(|e| (e.text.to_lowercase(), e.count))
        .collect();
    counts.sort();
    // Number 1 and text 1 are one entry.
    assert_eq!(
        counts,
        [
            ("".into(), 1),
            ("1".into(), 2),
            ("a".into(), 3),
            ("b".into(), 1),
            ("c".into(), 1)
        ]
    );
}

#[test]
fn a_value_hidden_by_another_column_still_counts_its_rows() {
    let row = |a: &str, b: &str| {
        format!(
            "<table:table-row><table:table-cell><text:p>{a}</text:p></table:table-cell><table:table-cell><text:p>{b}</text:p></table:table-cell></table:table-row>"
        )
    };
    let rows: String = [
        ("Name", "Keep"),
        ("red", "no"),
        ("red", "no"),
        ("blue", "yes"),
    ]
    .map(|(a, b)| row(a, b))
    .concat();
    let book = BLOCK.replace(
        &BLOCK[BLOCK.find("<table:table-row>").expect("rows")
            ..BLOCK.find("</table:table>").expect("end")],
        &rows,
    );
    let (_dir, mut worker, doc) = open_book(&book);
    worker
        .run(&doc, "cell.goto", &["A1:B4"])
        .expect("marks the cells");
    worker.run(&doc, "data.autofilter", &[]).expect("filters");
    // Column B keeps "yes" only: both red rows hide.
    worker
        .run(&doc, "cell.goto", &["B1"])
        .expect("into column B");
    let keep = r#"{"column":1,"conditions":[{"op":"values","values":["yes"]}]}"#;
    worker.run(&doc, "data.filter", &[keep]).expect("filters B");
    let json = worker
        .values(&doc, &sheet::cell_query(sheet::FILTER, 0, 0))
        .expect("the entries");
    let red = sheet::filter_values(&json)
        .expect("parses")
        .entries
        .into_iter()
        .find(|e| e.text == "red")
        .expect("red is listed");
    assert!(red.hidden, "other columns hide red");
    assert_eq!(red.count, 2, "both red rows count");
}

#[test]
fn an_or_filter_counts_values_by_the_lists_own_text() {
    let num = r#"<table:table-cell office:value-type="float" office:value="12"><text:p>12</text:p></table:table-cell>"#;
    let row = |a: &str, b: &str| {
        format!(
            "<table:table-row>{a}<table:table-cell><text:p>{b}</text:p></table:table-cell></table:table-row>"
        )
    };
    let head = "<table:table-cell><text:p>Price</text:p></table:table-cell>";
    let rows: String = [(head, "Tag"), (num, "x"), (num, "y")]
        .map(|(a, b)| row(a, b))
        .concat();
    let book = BLOCK.replace(
        &BLOCK[BLOCK.find("<table:table-row>").expect("rows")
            ..BLOCK.find("</table:table>").expect("end")],
        &rows,
    );
    let (_dir, mut worker, doc) = open_book(&book);
    // Currency: list text 12, filtering text $12.00.
    worker
        .run(&doc, "cell.goto", &["A2:A3"])
        .expect("marks the prices");
    worker
        .run(&doc, "number.currency", &[])
        .expect("formats as currency");
    worker
        .run(&doc, "cell.goto", &["A1:B3"])
        .expect("marks the cells");
    worker.run(&doc, "data.autofilter", &[]).expect("filters");
    let any = r#"{"conditions":[{"field":1,"op":"equals","value":"x","or":false},{"field":1,"op":"equals","value":"y","or":true}]}"#;
    worker
        .run(&doc, "data.filter", &[any])
        .expect("an OR filter");
    let json = worker
        .values(&doc, &sheet::cell_query(sheet::FILTER, 0, 0))
        .expect("the entries");
    let counts: Vec<(String, u32)> = sheet::filter_values(&json)
        .expect("parses")
        .entries
        .into_iter()
        .map(|e| (e.text, e.count))
        .collect();
    assert!(
        counts.iter().any(|(_, count)| *count == 2),
        "both prices count: {counts:?}"
    );
}

#[test]
fn the_text_1_and_the_number_1_are_one_entry() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let text = r#"<table:table-row><table:table-cell office:value-type="string"><text:p>1</text:p></table:table-cell></table:table-row>"#;
    let number = r#"<table:table-row><table:table-cell office:value-type="float" office:value="1"><text:p>1</text:p></table:table-cell></table:table-row>"#;
    let other = r#"<table:table-row><table:table-cell office:value-type="float" office:value="2"><text:p>2</text:p></table:table-cell></table:table-row>"#;
    let rows = format!(
        "<table:table-row><table:table-cell><text:p>Name</text:p></table:table-cell></table:table-row>{text}{number}{other}"
    );
    let book = BLOCK.replace(
        &BLOCK[BLOCK.find("<table:table-row>").expect("rows")
            ..BLOCK.find("</table:table>").expect("end")],
        &rows,
    );
    let (dir, mut worker, doc) = open_book(&book);
    worker
        .run(&doc, "cell.goto", &["A1:A4"])
        .expect("marks the cells");
    worker.run(&doc, "data.autofilter", &[]).expect("filters");
    let listed = |worker: &mut Worker| {
        let json = worker
            .values(&doc, &sheet::cell_query(sheet::FILTER, 0, 0))
            .expect("the entries");
        let entries = sheet::filter_values(&json).expect("parses").entries;
        entries
            .into_iter()
            .map(|e| (e.text, e.selected, e.count))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        listed(&mut worker),
        [("1".into(), true, 2), ("2".into(), true, 1)],
        "one 1, counting both rows"
    );
    // Header, text 1, number 1, number 2.
    let hides = |worker: &mut Worker, keep: &str| {
        worker.run(&doc, "cell.goto", &["A1"]).expect("A1");
        let query =
            format!(r#"{{"column":0,"conditions":[{{"op":"values","values":["{keep}"]}}]}}"#);
        worker.run(&doc, "data.filter", &[&query]).expect("filters");
        let xml = saved(worker, &doc, dir.path());
        xml.split("<table:table-row")
            .skip(1)
            .take(4)
            .map(|row| row.contains("table:visibility=\"filter\""))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        hides(&mut worker, "1"),
        [false, false, false, true],
        "keeping 1 keeps both"
    );
    assert_eq!(
        listed(&mut worker),
        [("1".into(), true, 2), ("2".into(), false, 1)]
    );
    assert_eq!(
        hides(&mut worker, "2"),
        [false, true, true, false],
        "dropping 1 drops both"
    );
    assert_eq!(
        listed(&mut worker),
        [("1".into(), false, 2), ("2".into(), true, 1)]
    );
}
#[test]
fn a_blank_and_a_number_shown_as_nothing_are_one_entry() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let cell = |value: u32| {
        format!(
            r#"<table:table-row><table:table-cell office:value-type="float" office:value="{value}"><text:p>{value}</text:p></table:table-cell></table:table-row>"#
        )
    };
    let blank = "<table:table-row><table:table-cell/></table:table-row>";
    let rows = format!(
        "<table:table-row><table:table-cell><text:p>Name</text:p></table:table-cell></table:table-row>{blank}{}{}",
        cell(1),
        cell(2)
    );
    let book = BLOCK.replace(
        &BLOCK[BLOCK.find("<table:table-row>").expect("rows")
            ..BLOCK.find("</table:table>").expect("end")],
        &rows,
    );
    let (dir, mut worker, doc) = open_book(&book);
    worker.run(&doc, "cell.goto", &["A3"]).expect("the 1");
    worker
        .run(&doc, "number.code", &[";;;"])
        .expect("shows nothing");
    worker
        .run(&doc, "cell.goto", &["A1:A4"])
        .expect("marks the cells");
    worker.run(&doc, "data.autofilter", &[]).expect("filters");
    let json = worker
        .values(&doc, &sheet::cell_query(sheet::FILTER, 0, 0))
        .expect("the entries");
    let listed: Vec<(String, u32)> = sheet::filter_values(&json)
        .expect("parses")
        .entries
        .into_iter()
        .map(|e| (e.text, e.count))
        .collect();
    assert_eq!(
        listed,
        [("".into(), 2), ("2".into(), 1)],
        "one empty entry for both"
    );
    worker.run(&doc, "cell.goto", &["A1"]).expect("A1");
    worker
        .run(
            &doc,
            "data.filter",
            &[r#"{"column":0,"conditions":[{"op":"values","values":["2"]}]}"#],
        )
        .expect("filters");
    let xml = saved(&mut worker, &doc, dir.path());
    let hidden: Vec<bool> = xml
        .split("<table:table-row")
        .skip(1)
        .take(4)
        .map(|row| row.contains("table:visibility=\"filter\""))
        .collect();
    assert_eq!(
        hidden,
        [false, true, true, false],
        "dropping the empty entry drops both"
    );
}
#[test]
fn texts_equal_without_case_are_one_entry_across_types() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let number = r#"<table:table-row><table:table-cell office:value-type="float" office:value="1"><text:p>1</text:p></table:table-cell></table:table-row>"#;
    let text = |t: &str| {
        format!(
            "<table:table-row><table:table-cell><text:p>{t}</text:p></table:table-cell></table:table-row>"
        )
    };
    let rows = format!("{}{number}{}{}", text("Name"), text("X1"), text("y"));
    let book = BLOCK.replace(
        &BLOCK[BLOCK.find("<table:table-row>").expect("rows")
            ..BLOCK.find("</table:table>").expect("end")],
        &rows,
    );
    let (dir, mut worker, doc) = open_book(&book);
    worker.run(&doc, "cell.goto", &["A2"]).expect("the 1");
    worker
        .run(&doc, "number.code", &[r#""x"0"#])
        .expect("shows x1");
    worker
        .run(&doc, "cell.goto", &["A1:A4"])
        .expect("marks the cells");
    worker.run(&doc, "data.autofilter", &[]).expect("filters");
    let json = worker
        .values(&doc, &sheet::cell_query(sheet::FILTER, 0, 0))
        .expect("the entries");
    let listed: Vec<(String, u32)> = sheet::filter_values(&json)
        .expect("parses")
        .entries
        .into_iter()
        .map(|e| (e.text.to_lowercase(), e.count))
        .collect();
    assert_eq!(
        listed,
        [("x1".into(), 2), ("y".into(), 1)],
        "x1 and X1 are one entry"
    );
    worker.run(&doc, "cell.goto", &["A1"]).expect("A1");
    worker
        .run(
            &doc,
            "data.filter",
            &[r#"{"column":0,"conditions":[{"op":"values","values":["y"]}]}"#],
        )
        .expect("filters");
    let xml = saved(&mut worker, &doc, dir.path());
    let hidden: Vec<bool> = xml
        .split("<table:table-row")
        .skip(1)
        .take(4)
        .map(|row| row.contains("table:visibility=\"filter\""))
        .collect();
    assert_eq!(
        hidden,
        [false, true, true, false],
        "dropping the entry drops both rows"
    );
}
#[test]
fn keeping_an_entry_equal_without_case_keeps_every_row_it_counts() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let number = |v: u32| {
        format!(
            r#"<table:table-row><table:table-cell office:value-type="float" office:value="{v}"><text:p>{v}</text:p></table:table-cell></table:table-row>"#
        )
    };
    let text = |t: &str| {
        format!(
            "<table:table-row><table:table-cell><text:p>{t}</text:p></table:table-cell></table:table-row>"
        )
    };
    let rows = format!("{}{}{}{}", text("Name"), number(1), number(2), text("y"));
    let book = BLOCK.replace(
        &BLOCK[BLOCK.find("<table:table-row>").expect("rows")
            ..BLOCK.find("</table:table>").expect("end")],
        &rows,
    );
    let (dir, mut worker, doc) = open_book(&book);
    for (cell, code) in [("A2", r#""x""#), ("A3", r#""X""#)] {
        worker.run(&doc, "cell.goto", &[cell]).expect("the cell");
        worker
            .run(&doc, "number.code", &[code])
            .expect("shows a letter");
    }
    worker
        .run(&doc, "cell.goto", &["A1:A4"])
        .expect("marks the cells");
    worker.run(&doc, "data.autofilter", &[]).expect("filters");
    let json = worker
        .values(&doc, &sheet::cell_query(sheet::FILTER, 0, 0))
        .expect("the entries");
    let entries = sheet::filter_values(&json).expect("parses").entries;
    let listed: Vec<(String, u32)> = entries
        .iter()
        .map(|e| (e.text.to_lowercase(), e.count))
        .collect();
    assert_eq!(
        listed,
        [("x".into(), 2), ("y".into(), 1)],
        "x and X are one entry"
    );
    let query = format!(
        r#"{{"column":0,"conditions":[{{"op":"values","values":["{}"]}}]}}"#,
        entries[0].text
    );
    worker.run(&doc, "cell.goto", &["A1"]).expect("A1");
    worker.run(&doc, "data.filter", &[&query]).expect("filters");
    let xml = saved(&mut worker, &doc, dir.path());
    let hidden: Vec<bool> = xml
        .split("<table:table-row")
        .skip(1)
        .take(4)
        .map(|row| row.contains("table:visibility=\"filter\""))
        .collect();
    assert_eq!(
        hidden,
        [false, false, false, true],
        "keeping the entry keeps both numbers"
    );
}
