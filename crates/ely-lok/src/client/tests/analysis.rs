use super::rules::row;
use super::sheet::open_book;
use super::*;
use crate::sheet::{self, Layout, Look};

const SETTLE: std::time::Duration = std::time::Duration::from_secs(3);

/// Region, Year, Sales; four rows.
fn data() -> String {
    let rows: String = [
        ["Region", "Year", "Sales"],
        ["East", "2025", "3"],
        ["West", "2025", "1"],
        ["East", "2026", "4"],
        ["West", "2026", "2"],
    ]
    .iter()
    .map(|cells| row(cells))
    .collect();
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
 xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0"
 xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.spreadsheet">
 <office:body><office:spreadsheet><table:table table:name="S">{rows}</table:table></office:spreadsheet></office:body>
</office:document>"#
    )
}

pub(super) fn cells(worker: &mut Worker, doc: &Doc, range: &str) -> String {
    worker.run(doc, "cell.goto", &[range]).expect("the range");
    doc.selection_text(worker).expect("the text")
}

/// `range` as the kernel writes it.
fn written(worker: &mut Worker, doc: &Doc, range: &str) -> String {
    worker.run(doc, "cell.goto", &[range]).expect("the range");
    let read = worker.values(doc, sheet::SELECTED).expect("the selection");
    sheet::selected_range(&read)
        .expect("parses")
        .expect("one range")
        .range
}

fn pivot_here(worker: &mut Worker, doc: &Doc) -> Option<sheet::Pivot> {
    let read = worker.values(doc, sheet::PIVOT).expect("the pivot read");
    sheet::pivot(&read).expect("parses")
}

fn chart_here(worker: &mut Worker, doc: &Doc) -> Option<sheet::Chart> {
    let read = worker.values(doc, sheet::CHART).expect("the chart read");
    sheet::chart(&read).expect("parses")
}

/// Undo steps in the kernel's history.
pub(super) fn steps(worker: &mut Worker, doc: &Doc) -> usize {
    let json = worker.values(doc, ".uno:Undo").expect("the history");
    let value: serde_json::Value = serde_json::from_str(&json).expect("parses");
    value["actions"].as_array().map_or(0, Vec::len)
}

pub(super) fn skip() -> bool {
    let missing = install().is_none();
    if missing {
        eprintln!("SKIP: no pinned LOK build");
    }
    missing
}

#[test]
fn pivot_tables_make_change_and_refresh() {
    if skip() {
        return;
    }
    let (_dir, mut worker, doc) = open_book(&data());
    let (source, dest, other) = (
        written(&mut worker, &doc, "A1:C5"),
        written(&mut worker, &doc, "E1"),
        written(&mut worker, &doc, "K1"),
    );
    worker
        .run(&doc, "cell.goto", &["A1:C7"])
        .expect("past the data");
    let read = worker.values(&doc, sheet::SELECTED).expect("the selection");
    let wide = sheet::selected_range(&read).expect("parses").expect("one");
    assert_eq!(wide.data, source, "the data inside, without empty rows");
    worker.run(&doc, "cell.goto", &["E1"]).expect("E1");
    assert_eq!(pivot_here(&mut worker, &doc), None, "no pivot yet");
    let layout = Layout {
        rows: vec!["Region".into()],
        data: vec![("Sales".into(), "sum".into())],
        ..Layout::default()
    };
    let spec = layout.to_json(&source, &dest);
    worker.run(&doc, "pivot.make", &[&spec]).expect("makes");
    let made = cells(&mut worker, &doc, "E1:F4");
    assert!(
        made.contains("East\t7") && made.contains("West\t3"),
        "{made:?}"
    );
    worker.run(&doc, "cell.goto", &["E2"]).expect("on it");
    let here = pivot_here(&mut worker, &doc).expect("a pivot");
    assert_eq!(here.source, source);
    assert_eq!(here.fields, ["Region", "Year", "Sales"]);
    // The kernel places the data layout field in the columns.
    let placed = Layout {
        columns: vec![String::new()],
        ..layout.clone()
    };
    assert_eq!(here.layout, placed);

    let changed = Layout {
        columns: vec!["Year".into(), String::new()],
        data: vec![("Sales".into(), "max".into())],
        ..placed
    };
    worker
        .run(&doc, "pivot.make", &[&changed.to_json("", "")])
        .expect("changes");
    worker.run(&doc, "cell.goto", &["E2"]).expect("on it");
    let here = pivot_here(&mut worker, &doc).expect("still a pivot");
    assert_eq!(here.layout, changed, "fields and function changed in place");

    worker.run(&doc, "cell.goto", &["C2"]).expect("C2");
    worker.run(&doc, "cell.enter", &["9"]).expect("enters");
    worker.run(&doc, "cell.goto", &["E3"]).expect("on it");
    worker.run(&doc, "pivot.refresh", &[]).expect("refreshes");
    let fresh = cells(&mut worker, &doc, "E1:H5");
    assert!(
        fresh.contains("East\t9\t4"),
        "the new value shows: {fresh:?}"
    );

    let bad = Layout {
        data: vec![("Nope".into(), "sum".into())],
        ..Layout::default()
    };
    worker.run(&doc, "cell.goto", &["K1"]).expect("K1");
    let refused = worker
        .run(&doc, "pivot.make", &[&bad.to_json(&source, &other)])
        .expect_err("an unknown field fails");
    // The words reach the user; the log gets their kind.
    assert!(!refused.to_string().is_empty());
    assert_eq!(crate::logged(&refused), "Other (words withheld)");
}

#[test]
fn charts_insert_and_change_in_one_step() {
    if skip() {
        return;
    }
    let (_dir, mut worker, doc) = open_book(&data());
    let (all, part) = (
        written(&mut worker, &doc, "A1:C5"),
        written(&mut worker, &doc, "A1:C3"),
    );
    worker.run(&doc, "cell.goto", &["A1"]).expect("A1");
    assert_eq!(chart_here(&mut worker, &doc), None, "no chart yet");
    let look = Look {
        kind: "column".into(),
        title: "Sales".into(),
        legend: true,
        x_title: "Region".into(),
        y_title: "Units".into(),
    };
    worker
        .run(&doc, "chart.insert", &[&all, "false", &look.to_json()])
        .expect("inserts");
    let chart = chart_here(&mut worker, &doc).expect("the new chart is selected");
    assert_eq!((&chart.look, &chart.range), (&look, &all));

    let pie = Look {
        kind: "pie".into(),
        title: String::new(),
        legend: false,
        ..Look::default()
    };
    worker
        .run(
            &doc,
            "chart.change",
            &[&chart.name, &part, "true", "true", &pie.to_json()],
        )
        .expect("changes");
    let changed = chart_here(&mut worker, &doc).expect("still selected");
    assert_eq!(changed.look, pie);
    assert_eq!(changed.range, part);
    worker.run(&doc, "edit.undo", &[]).expect("one undo");
    let back = chart_here(&mut worker, &doc).expect("still selected");
    assert_eq!((back.look, back.range), (look.clone(), chart.range.clone()));

    let before = steps(&mut worker, &doc);
    for bad in ["bad range", "NoSheet!A1:B3"] {
        let change = [chart.name.as_str(), bad, "true", "true", &pie.to_json()];
        assert!(
            worker.run(&doc, "chart.change", &change).is_err(),
            "{bad} changes nothing"
        );
        worker.run(&doc, "cell.goto", &["A1"]).expect("A1");
        let insert = [bad, "false", &look.to_json()];
        assert!(
            worker.run(&doc, "chart.insert", &insert).is_err(),
            "{bad} inserts nothing"
        );
    }
    assert_eq!(steps(&mut worker, &doc), before, "nothing changed");

    let wrong = Look {
        kind: "donut".into(),
        ..pie
    };
    assert!(
        worker
            .run(
                &doc,
                "chart.change",
                &[&chart.name, &part, "true", "true", &wrong.to_json()],
            )
            .is_err(),
        "an unknown kind fails"
    );
}

#[test]
fn a_read_layout_applies_back_unchanged() {
    if skip() {
        return;
    }
    let (_dir, mut worker, doc) = open_book(&data());
    let (source, dest) = (
        written(&mut worker, &doc, "A1:C5"),
        written(&mut worker, &doc, "E1"),
    );
    let across = Layout {
        rows: vec!["Region".into()],
        columns: vec![String::new()],
        data: vec![
            ("Sales".into(), "sum".into()),
            ("Year".into(), "max".into()),
        ],
        ..Layout::default()
    };
    worker
        .run(&doc, "pivot.make", &[&across.to_json(&source, &dest)])
        .expect("makes");
    let before = cells(&mut worker, &doc, "E1:G4");
    worker.run(&doc, "cell.goto", &["E2"]).expect("on it");
    let read = pivot_here(&mut worker, &doc).expect("a pivot").layout;
    assert_eq!(read, across, "the data field reads in place");
    worker
        .run(&doc, "pivot.make", &[&read.to_json("", "")])
        .expect("applies");
    assert_eq!(cells(&mut worker, &doc, "E1:G4"), before, "nothing moved");
}

/// The data with a pivot table that sums Region's subtotals.
fn with_subtotals() -> String {
    let table = r#"<table:data-pilot-tables><table:data-pilot-table table:name="P" table:target-range-address="S.E1:G14"><table:source-cell-range table:cell-range-address="S.A1:C5"/><table:data-pilot-field table:source-field-name="Region" table:orientation="row"><table:data-pilot-level table:show-empty="false"><table:data-pilot-subtotals><table:data-pilot-subtotal table:function="sum"/></table:data-pilot-subtotals></table:data-pilot-level></table:data-pilot-field><table:data-pilot-field table:source-field-name="Year" table:orientation="row"><table:data-pilot-level table:show-empty="false"/></table:data-pilot-field><table:data-pilot-field table:source-field-name="Sales" table:orientation="data" table:function="sum"/><table:data-pilot-field table:source-field-name="" table:is-data-layout-field="true" table:orientation="column"/></table:data-pilot-table></table:data-pilot-tables>"#;
    data().replace(
        "</office:spreadsheet>",
        &format!("{table}</office:spreadsheet>"),
    )
}

#[test]
fn a_read_layout_keeps_subtotals() {
    if skip() {
        return;
    }
    let (_dir, mut worker, doc) = open_book(&with_subtotals());
    worker.run(&doc, "cell.goto", &["E3"]).expect("on it");
    worker.run(&doc, "pivot.refresh", &[]).expect("refreshes");
    let before = cells(&mut worker, &doc, "E1:G14");
    assert!(
        before.contains("East Sum - Sales"),
        "the subtotal shows: {before:?}"
    );
    worker.run(&doc, "cell.goto", &["E3"]).expect("on it");
    let read = pivot_here(&mut worker, &doc).expect("a pivot").layout;
    worker
        .run(&doc, "pivot.make", &[&read.to_json("", "")])
        .expect("applies");
    assert_eq!(cells(&mut worker, &doc, "E1:G14"), before, "nothing moved");
}

/// The book saved as flat XML, read back as text.
fn saved(worker: &mut Worker, doc: &Doc, path: &std::path::Path) -> String {
    doc.save_as(worker, &crate::file_url(path), "fods")
        .expect("saves");
    std::fs::read_to_string(path).expect("reads")
}

#[test]
fn undoing_a_new_kind_brings_the_whole_chart_back() {
    if skip() {
        return;
    }
    let (dir, mut worker, doc) = open_book(&data());
    let all = written(&mut worker, &doc, "A1:C5");
    let look = Look {
        kind: "column".into(),
        legend: true,
        ..Look::default()
    };
    worker
        .run(&doc, "chart.insert", &[&all, "false", &look.to_json()])
        .expect("inserts");
    let name = chart_here(&mut worker, &doc).expect("selected").name;
    let flat = dir.path().join("stacked.fods");
    let text = saved(&mut worker, &doc, &flat);
    // The plot area's style gains stacking.
    let plot = r#"chart:include-hidden-cells="false""#;
    assert!(text.contains(plot), "the plot area style");
    let stacked = format!(r#"chart:stacked="true" {plot}"#);
    std::fs::write(&flat, text.replace(plot, &stacked)).expect("stacks it");
    worker.close_doc(doc).expect("closes");
    let doc = worker.load(&crate::file_url(&flat)).expect("reloads");
    let before = saved(&mut worker, &doc, &dir.path().join("before.fods"));
    assert!(
        before.contains(r#"chart:stacked="true""#),
        "the kernel reads it stacked"
    );
    let pie = Look {
        kind: "pie".into(),
        ..look
    };
    let change = [name.as_str(), &all, "true", "true", &pie.to_json()];
    worker.run(&doc, "chart.change", &change).expect("changes");
    worker.run(&doc, "edit.undo", &[]).expect("one undo");
    let back = saved(&mut worker, &doc, &dir.path().join("back.fods"));
    assert!(
        back.contains(r#"chart:stacked="true""#),
        "the stacking came back"
    );
}

/// A sheet of ones filling each `(columns, rows)` block.
fn blocks(
    filled: &[(
        std::ops::RangeInclusive<usize>,
        std::ops::RangeInclusive<usize>,
    )],
) -> String {
    sheet(&rows_of(filled))
}

/// Rows of ones filling each `(columns, rows)` block.
fn rows_of(
    filled: &[(
        std::ops::RangeInclusive<usize>,
        std::ops::RangeInclusive<usize>,
    )],
) -> String {
    let height = filled
        .iter()
        .map(|(_, rows)| *rows.end())
        .max()
        .unwrap_or(0);
    (1..=height)
        .map(|r| {
            let cells: String = (0..20)
                .map(|c| match filled.iter().any(|(cols, rows)| cols.contains(&c) && rows.contains(&r)) {
                    true => r#"<table:table-cell office:value-type="float" office:value="1"><text:p>1</text:p></table:table-cell>"#,
                    false => "<table:table-cell/>",
                })
                .collect();
            format!("<table:table-row>{cells}</table:table-row>")
        })
        .collect()
}

/// Charts `source` and checks it clears each data block.
fn charted(
    sheet: &str,
    visible: (i32, i32, i32, i32),
    (source, stand): (&str, &str),
    data: &[(&str, &str)],
) {
    let (_dir, mut worker, doc) = open_book(sheet);
    doc.visible_area(&mut worker, visible, (256, 3840))
        .expect("the area");
    let mut seen = poll_until(&mut worker, &doc, &Events::default(), SETTLE, |_| false);
    let mut cell = |worker: &mut Worker, name: &str| {
        worker.run(&doc, "cell.goto", &[name]).expect("the cell");
        let before = seen.cell.cursor;
        seen = poll_until(worker, &doc, &seen, HANG, |now| {
            now.cell.cursor.is_some() && now.cell.cursor != before
        });
        seen.cell.cursor.expect("the cell's rect")
    };
    let spans: Vec<_> = data
        .iter()
        .map(|(from, to)| (cell(&mut worker, from), cell(&mut worker, to)))
        .collect();
    let all = written(&mut worker, &doc, source);
    worker
        .run(&doc, "cell.goto", &[stand])
        .expect("where the chart goes");
    worker
        .run(
            &doc,
            "chart.insert",
            &[
                &all,
                "false",
                &Look {
                    kind: "column".into(),
                    ..Look::default()
                }
                .to_json(),
            ],
        )
        .expect("inserts");
    let framed = poll_until(&mut worker, &doc, &seen, HANG, |now| now.graphic.is_some());
    let (x, y, w, h) = framed.graphic.expect("the chart is selected");
    for ((a, b), (from, to)) in spans.iter().zip(data) {
        let clear = x >= b.0 + b.2 || x + w <= a.0 || y >= b.1 + b.3 || y + h <= a.1;
        assert!(clear, "the chart {:?} covers {from}:{to}", (x, y, w, h));
    }
}

/// A sheet body as flat XML.
fn sheet(rows: &str) -> String {
    sheets(&[("S", rows)])
}

/// Named sheets as one flat XML book.
fn sheets(tables: &[(&str, &str)]) -> String {
    let tables: String = tables
        .iter()
        .map(|(name, rows)| format!(r#"<table:table table:name="{name}">{rows}</table:table>"#))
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

const ONE: &str = r#"<table:table-cell office:value-type="float" office:value="1"><text:p>1</text:p></table:table-cell>"#;

#[test]
fn a_new_chart_lands_beside_its_data() {
    if skip() {
        return;
    }
    // Its own data, a neighbour past two empty columns.
    charted(
        &blocks(&[(0..=2, 1..=5), (5..=15, 1..=20)]),
        (0, 0, 15000, 10000),
        ("A1:C5", "A1"),
        &[("A1", "C5"), ("F1", "P20")],
    );
    // Data wider and taller than the view.
    charted(
        &blocks(&[(0..=15, 1..=50)]),
        (0, 0, 15000, 10000),
        ("A1:P50", "A1"),
        &[("A1", "P50")],
    );
    // A view narrower than the chart.
    charted(
        &blocks(&[(0..=2, 1..=5)]),
        (0, 0, 6000, 3500),
        ("A1:C5", "A1"),
        &[("A1", "C5")],
    );
    // A merged block beside the data is taken, not free.
    let merged = format!(
        r#"<table:table-row>{ONE}{ONE}{ONE}<table:table-cell table:number-columns-spanned="13" table:number-rows-spanned="20"><text:p>MERGED</text:p></table:table-cell></table:table-row><table:table-row table:number-rows-repeated="4">{ONE}{ONE}{ONE}</table:table-row>"#
    );
    charted(
        &sheet(&merged),
        (0, 0, 15000, 10000),
        ("A1:C5", "A1"),
        &[("A1", "C5"), ("D1", "D1")],
    );
    // Data in the last cells: left or above.
    let corner = |above: usize| {
        let empty = 1048574 - above;
        format!(
            r#"<table:table-row table:number-rows-repeated="{empty}"><table:table-cell table:number-columns-repeated="16384"/></table:table-row><table:table-row table:number-rows-repeated="2"><table:table-cell table:number-columns-repeated="16382"/>{ONE}{ONE}</table:table-row>"#
        )
    };
    charted(
        &sheet(&corner(0)),
        (0, 0, 15000, 10000),
        ("XFC1048575:XFD1048576", "A1"),
        &[("XFC1048575", "XFD1048576")],
    );
    // Corner data, a block at A1: room elsewhere.
    let full = format!("{}{}", rows_of(&[(0..=15, 1..=20)]), corner(20));
    charted(
        &sheet(&full),
        (0, 0, 15000, 10000),
        ("XFC1048575:XFD1048576", "A1"),
        &[("A1", "P20"), ("XFC1048575", "XFD1048576")],
    );
    // Data on S, chart on T: T's cells stay clear.
    let two = sheets(&[
        ("S", &rows_of(&[(0..=2, 1..=5)])),
        ("T", &rows_of(&[(0..=15, 1..=20)])),
    ]);
    charted(
        &two,
        (0, 0, 15000, 10000),
        ("S!A1:C5", "T!A1"),
        &[("T!A1", "T!P20")],
    );
}

#[test]
fn new_chart_kinds_read_back_and_undo() {
    if skip() {
        return;
    }
    let (_dir, mut worker, doc) = open_book(&data());
    let all = written(&mut worker, &doc, "A1:C5");
    let look = Look {
        kind: "stackedcolumn".into(),
        legend: true,
        ..Look::default()
    };
    worker
        .run(&doc, "chart.insert", &[&all, "false", &look.to_json()])
        .expect("inserts");
    let chart = chart_here(&mut worker, &doc).expect("selected");
    assert_eq!(chart.look.kind, "stackedcolumn");
    for kind in sheet::CHART_KINDS {
        let next = Look {
            kind: kind.into(),
            ..chart.look.clone()
        };
        let change = [
            chart.name.as_str(),
            all.as_str(),
            "true",
            "true",
            &next.to_json(),
        ];
        worker.run(&doc, "chart.change", &change).expect("changes");
        let read = chart_here(&mut worker, &doc).expect("still selected");
        assert_eq!(read.look.kind, kind, "{kind}");
    }
    worker.run(&doc, "edit.undo", &[]).expect("one undo");
    let back = chart_here(&mut worker, &doc).expect("still selected");
    assert_eq!(back.look.kind, "bubble", "the kind before stock");
}

/// The sparkline in `cell`.
pub(super) fn spark_in(worker: &mut Worker, doc: &Doc, cell: &str) -> Option<(String, String)> {
    worker.run(doc, "cell.goto", &[cell]).expect("the cell");
    let read = worker.values(doc, sheet::SPARKLINE).expect("reads");
    let spark = sheet::sparkline(&read).expect("parses")?;
    Some((spark.kind, spark.data))
}

#[test]
fn sparklines_insert_change_and_delete() {
    if skip() {
        return;
    }
    let (_dir, mut worker, doc) = open_book(&data());
    let data = written(&mut worker, &doc, "C2:C5");
    let less = written(&mut worker, &doc, "C2:C4");
    // One column is one sparkline in one cell.
    let place = written(&mut worker, &doc, "E2");
    let mut run = |command: &str, values: &[&str]| {
        worker.run(&doc, command, values).expect(command);
        spark_in(&mut worker, &doc, "E2")
    };
    let line = Some(("line".to_string(), data.clone()));
    let column = Some(("column".to_string(), less.clone()));
    assert_eq!(run("sparkline", &["insert", &place, &data, "line"]), line);
    assert_eq!(
        run("sparkline", &["change", &place, &less, "column"]),
        column
    );
    assert_eq!(run("edit.undo", &[]), line, "kind and data are one step");
    assert_eq!(run("edit.redo", &[]), column);
    assert_eq!(run("sparkline", &["delete", &place, "", ""]), None);
    assert_eq!(run("edit.undo", &[]), column, "the deleted one is back");
    // The change now reaches a sparkline made anew.
    assert_eq!(run("edit.undo", &[]), line);
    assert_eq!(run("edit.undo", &[]), None);
    assert_eq!(run("edit.redo", &[]), line);
    assert_eq!(run("edit.redo", &[]), column);
}

#[test]
fn a_sparkline_that_cannot_be_drawn_changes_nothing() {
    if skip() {
        return;
    }
    let (_dir, mut worker, doc) = open_book(&data());
    let data = written(&mut worker, &doc, "C2:C5");
    let block = written(&mut worker, &doc, "B2:C5");
    let place = written(&mut worker, &doc, "E2");
    worker
        .run(&doc, "sparkline", &["insert", &place, &data, "line"])
        .expect("inserts");
    let before = steps(&mut worker, &doc);
    let mut refused = |values: [&str; 4]| {
        let error = worker
            .run(&doc, "sparkline", &values)
            .expect_err("no such sparkline");
        assert!(crate::is_refused(&error), "{values:?}: {error}");
        assert_eq!(steps(&mut worker, &doc), before, "{values:?}");
        let kept = Some(("line".to_string(), data.clone()));
        assert_eq!(spark_in(&mut worker, &doc, "E2"), kept, "{values:?}");
    };
    refused(["change", &place, &block, "column"]);
    refused(["change", &place, "Nowhere!A1:A4", "column"]);
    refused(["change", &place, &data, "pie"]);
    refused(["insert", &place, &block, "line"]);
    let protect = sheet::protect_json("pw", &[]);
    worker
        .run(&doc, "sheet.protect", &[&protect])
        .expect("protects");
    let mut held = |values: [&str; 4]| {
        let error = worker
            .run(&doc, "sparkline", &values)
            .expect_err("the cells are locked");
        assert!(crate::is_refused(&error), "{values:?}: {error}");
        let kept = Some(("line".to_string(), data.clone()));
        assert_eq!(spark_in(&mut worker, &doc, "E2"), kept, "{values:?}");
    };
    held(["change", &place, &data, "column"]);
    held(["delete", &place, "", ""]);
}

#[test]
fn a_new_title_keeps_percent_columns() {
    if skip() {
        return;
    }
    let (dir, mut worker, doc) = open_book(&data());
    let all = written(&mut worker, &doc, "A1:C5");
    let look = Look {
        kind: "column".into(),
        legend: true,
        ..Look::default()
    };
    worker
        .run(&doc, "chart.insert", &[&all, "false", &look.to_json()])
        .expect("inserts");
    let chart = chart_here(&mut worker, &doc).expect("selected");
    let flat = dir.path().join("percent.fods");
    let text = saved(&mut worker, &doc, &flat);
    let plot = r#"chart:include-hidden-cells="false""#;
    let percent = r#"chart:percentage="true""#;
    assert!(text.contains(plot), "the plot area style");
    let text = text.replace(plot, &format!("{percent} {plot}"));
    std::fs::write(&flat, text).expect("writes");
    worker.close_doc(doc).expect("closes");
    let doc = worker.load(&crate::file_url(&flat)).expect("reloads");
    let mut change = |kind: &str, title: &str, file: &str| {
        let next = Look {
            kind: kind.into(),
            title: title.into(),
            ..chart.look.clone()
        };
        let values = [
            chart.name.as_str(),
            &chart.range,
            "true",
            "true",
            &next.to_json(),
        ];
        worker.run(&doc, "chart.change", &values).expect("changes");
        saved(&mut worker, &doc, &dir.path().join(file))
    };
    // Percent columns read as the nearest kind.
    let titled = change("stackedcolumn", "Shares", "titled.fods");
    assert!(titled.contains("Shares") && titled.contains(percent));
    let plain = change("column", "Shares", "plain.fods");
    assert!(!plain.contains(percent), "another kind drops it");
}

#[test]
fn a_pivot_chart_follows_its_table() {
    if skip() {
        return;
    }
    let (_dir, mut worker, doc) = open_book(&data());
    let (source, dest) = (
        written(&mut worker, &doc, "A1:C5"),
        written(&mut worker, &doc, "E1"),
    );
    let layout = Layout {
        rows: vec!["Region".into()],
        data: vec![("Sales".into(), "sum".into())],
        ..Layout::default()
    };
    worker
        .run(&doc, "pivot.make", &[&layout.to_json(&source, &dest)])
        .expect("makes");
    worker.run(&doc, "cell.goto", &["E2"]).expect("on it");
    let pivot = pivot_here(&mut worker, &doc).expect("a pivot");
    let look = Look {
        kind: "column".into(),
        legend: true,
        ..Look::default()
    };
    worker
        .run(
            &doc,
            "chart.insert",
            &[&pivot.name, "false", &look.to_json()],
        )
        .expect("charts the table");
    let chart = chart_here(&mut worker, &doc).expect("the pivot chart");
    assert!(chart.pivot, "it draws a pivot table");
    assert_eq!(chart.look.kind, "column");
    assert_eq!(chart.range, pivot.name, "the range names the pivot table");
    let line = Look {
        kind: "line".into(),
        ..chart.look.clone()
    };
    worker
        .run(
            &doc,
            "chart.change",
            &[
                chart.name.as_str(),
                pivot.name.as_str(),
                "true",
                "true",
                &line.to_json(),
            ],
        )
        .expect("look changes");
    let changed = chart_here(&mut worker, &doc).expect("still selected");
    assert_eq!(changed.look.kind, "line");
    assert_eq!(changed.range, pivot.name);
    worker.run(&doc, "edit.undo", &[]).expect("undo look");
    let back = chart_here(&mut worker, &doc).expect("still selected");
    assert_eq!(back.look.kind, "column");
    worker.run(&doc, "edit.undo", &[]).expect("one undo");
    worker.run(&doc, "cell.goto", &["A1"]).expect("A1");
    assert_eq!(chart_here(&mut worker, &doc), None, "the chart is gone");
}

#[test]
fn a_chart_of_cells_takes_no_pivot_name() {
    if skip() {
        return;
    }
    let (_dir, mut worker, doc) = open_book(&data());
    let (source, dest) = (
        written(&mut worker, &doc, "A1:C5"),
        written(&mut worker, &doc, "E1"),
    );
    let layout = Layout {
        rows: vec!["Region".into()],
        data: vec![("Sales".into(), "sum".into())],
        ..Layout::default()
    };
    worker
        .run(&doc, "pivot.make", &[&layout.to_json(&source, &dest)])
        .expect("makes");
    worker.run(&doc, "cell.goto", &["E2"]).expect("on it");
    let pivot = pivot_here(&mut worker, &doc).expect("a pivot").name;
    let look = Look {
        kind: "column".into(),
        ..Look::default()
    };
    // Each chart, and a range that is not its kind.
    for (range, other) in [(&source, &pivot), (&pivot, &source)] {
        worker
            .run(&doc, "chart.insert", &[range, "false", &look.to_json()])
            .expect("inserts");
        let chart = chart_here(&mut worker, &doc).expect("selected");
        assert_eq!(chart.pivot, *range == pivot);
        let line = Look {
            kind: "line".into(),
            ..look.clone()
        };
        let change = [&chart.name, other, "true", "true", &line.to_json()];
        let before = steps(&mut worker, &doc);
        let error = worker
            .run(&doc, "chart.change", &change)
            .expect_err("another kind of range");
        assert!(crate::is_refused(&error), "{other}: {error}");
        assert_eq!(steps(&mut worker, &doc), before, "{other}");
        assert_eq!(chart_here(&mut worker, &doc), Some(chart), "{other}");
    }
}
