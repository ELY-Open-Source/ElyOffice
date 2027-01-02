//! What no one asked to change stays, word for word.

use super::analysis::{cells, skip, steps};
use super::input::{open, paragraphs, saved};
use super::jumps::text;
use super::sheet::open_book;
use super::*;

/// Words a number format would rewrite.
const WORDS: [&str; 16] = [
    "$18",
    "12%",
    "007",
    "3/4",
    "12:30",
    "2027-01-02",
    "1,234.50",
    "TRUE",
    "-5",
    "(5)",
    "1.5E+10",
    "110101199003071234",
    "4111111111111111",
    " 42",
    "42 ",
    "+1 555 0100",
];

/// As ODF writes a space in front.
fn spaced(word: &str) -> String {
    word.strip_prefix(' ')
        .map_or(word.to_string(), |rest| format!("<text:s/>{rest}"))
}

/// A Writer step: its name, its commands.
type Step = (
    &'static str,
    &'static [(&'static str, &'static [&'static str])],
);

/// What a step may do to the words.
#[derive(Clone, Copy)]
enum Change {
    None,
    /// The third line alone gains something before its words.
    Here,
    Moved,
    Case,
    /// TRUE reads yes.
    Word,
    /// Each kept reads changed.
    Each,
    /// R32.15: a list drops a line's first spaces.
    Led,
}

/// Each starts in the table's second row.
const STEPS: [(Change, Step); 16] = [
    (
        Change::None,
        (
            "a style",
            &[("format.style", &["Box List Blue", "TableStyles"])],
        ),
    ),
    (
        Change::None,
        (
            "a style, then another",
            &[
                ("format.style", &["Academic", "TableStyles"]),
                ("format.style", &["Default Table Style", "TableStyles"]),
            ],
        ),
    ),
    (
        Change::None,
        (
            "a style, then a row",
            &[
                ("format.style", &["Elegant", "TableStyles"]),
                ("table.row_below", &[]),
            ],
        ),
    ),
    (
        Change::None,
        (
            "a style, then a column",
            &[
                ("format.style", &["Elegant", "TableStyles"]),
                ("table.column_right", &[]),
            ],
        ),
    ),
    (
        Change::None,
        (
            "a style, then a split",
            &[
                ("format.style", &["Financial", "TableStyles"]),
                ("table.split_table", &["3"]),
            ],
        ),
    ),
    (
        Change::None,
        (
            "a style, then merged cells",
            &[
                ("format.style", &["Box List Red", "TableStyles"]),
                ("table.select_row", &[]),
                ("table.merge", &[]),
            ],
        ),
    ),
    (
        Change::None,
        (
            "a style, then split cells",
            &[
                ("format.style", &["Box List Red", "TableStyles"]),
                ("table.split", &["2", "true"]),
            ],
        ),
    ),
    (
        Change::None,
        (
            "a style, then cleared",
            &[
                ("format.style", &["Box List Red", "TableStyles"]),
                ("table.select", &[]),
                ("format.clear", &[]),
            ],
        ),
    ),
    (Change::None, ("a split", &[("table.split_table", &["3"])])),
    (Change::None, ("to text", &[("table.to_text", &["\t"])])),
    (Change::None, ("widths", &[("table.optimal_width", &[])])),
    (
        Change::None,
        (
            "borders",
            &[(
                "table.borders",
                &["0:26:0", "0:26:0", "0:26:0", "0:26:0", "keep", "keep"],
            )],
        ),
    ),
    (
        Change::None,
        (
            "a watermark",
            &[(
                "page.watermark",
                &["DRAFT", "Liberation Sans", "45", "50", "12632256"],
            )],
        ),
    ),
    (
        Change::Each,
        (
            "a replacement",
            &[(
                "find.replace",
                &["kept", "false", "3", "0", "16", "1", "changed"],
            )],
        ),
    ),
    (
        Change::None,
        ("a cell in the middle", &[("table.vert_center", &[])]),
    ),
    (
        Change::None,
        ("a cell at the foot", &[("table.vert_bottom", &[])]),
    ),
];

fn run(worker: &mut Worker, doc: &Doc, id: &str, values: &[&str]) {
    worker
        .run(doc, id, values)
        .unwrap_or_else(|error| panic!("{id}: {error}"));
}

/// The document as flat XML, its own facts aside.
fn flat(worker: &mut Worker, doc: &Doc, dir: &std::path::Path, format: &str) -> String {
    let path = dir.join(format!("read.{format}"));
    doc.save_as(worker, &crate::file_url(&path), format)
        .expect("saves");
    let all = std::fs::read_to_string(&path).expect("reads");
    let (_, looks) = all.split_once("<office:font-face-decls").expect("fonts");
    looks.to_string()
}

fn words(worker: &mut Worker, doc: &Doc, dir: &std::path::Path) -> Vec<String> {
    said(&flat(worker, doc, dir, "fodt"))
}

/// The body's words in order, empty paragraphs aside.
fn said(flat: &str) -> Vec<String> {
    let (_, body) = flat.split_once("<office:body>").expect("a body");
    let (mut said, mut open) = (Vec::new(), Vec::new());
    for piece in body.split('<') {
        let (tag, after) = piece.split_once('>').unwrap_or(("", piece));
        let name = tag.split([' ', '\n', '/']).next().unwrap_or_default();
        match tag {
            "/text:p" | "/text:h" => drop(open.pop()),
            _ if matches!(name, "text:p" | "text:h") && !tag.ends_with('/') => {
                open.push(said.len());
                said.push(String::new());
            }
            _ => {}
        }
        let Some(&at) = open.last() else { continue };
        let line: &mut String = &mut said[at];
        match name {
            "text:tab" => line.push('\t'),
            "text:s" => {
                let count = tag
                    .split("text:c=\"")
                    .nth(1)
                    .and_then(|n| n.split('"').next());
                line.extend(std::iter::repeat_n(
                    ' ',
                    count.map_or(1, |n| n.parse().expect("a count")),
                ));
            }
            _ => {}
        }
        // Pictures' bytes and the file's own indents are no words.
        if name != "office:binary-data" && !(after.starts_with('\n') && after.trim().is_empty()) {
            line.push_str(after);
        }
    }
    said.iter()
        .flat_map(|line| line.split('\t'))
        .filter(|word| !word.is_empty())
        .map(str::to_string)
        .collect()
}

/// Undoes to `before`, step by step; how many.
fn undone(worker: &mut Worker, doc: &Doc, before: usize) -> usize {
    let made = steps(worker, doc)
        .checked_sub(before)
        .expect("steps add up");
    for left in (before..before + made).rev() {
        run(worker, doc, "edit.undo", &[]);
        assert_eq!(steps(worker, doc), left, "one undo takes one step");
    }
    made
}

/// These only select, or renew what is new already.
const IDLE: [&str; 4] = [
    "edit.select_all",
    "table.select",
    "table.select_row",
    "field.update_all",
];

/// Each step done, reopened and undone, from line `down`.
fn through(
    worker: &mut Worker,
    doc: &Doc,
    dir: &std::path::Path,
    (all, down): (&[(Change, Step)], usize),
    want: &[String],
) -> Vec<String> {
    let png = super::layout::png(dir, "blue.png", [0, 0, 255, 255]);
    let mut wrong = Vec::new();
    for format in ["docx", "odt"] {
        let source = dir.join(format!("source.{format}"));
        doc.save_as(worker, &crate::file_url(&source), format)
            .expect("the source");
        for (change, (name, commands)) in all {
            let now = worker.load(&crate::file_url(&source)).expect("opens");
            for _ in 0..down {
                worker.post_key(&now, 0, 1024).expect("down a line");
            }
            let before = steps(worker, &now);
            let mut last = flat(worker, &now, dir, "fodt");
            for (id, values) in *commands {
                let values: Vec<&str> = values
                    .iter()
                    .map(|value| if *value == "PNG" { png.as_str() } else { value })
                    .collect();
                if let Err(error) = worker.run(&now, id, &values) {
                    wrong.push(format!("{format}, {name}: {id} says {error}"));
                }
                let xml = flat(worker, &now, dir, "fodt");
                if xml == last && !IDLE.contains(id) {
                    wrong.push(format!("{format}, {name}: {id} did nothing"));
                }
                if let [style, "TableStyles"] = values[..]
                    && style != "Default Table Style"
                    && !xml.contains(&format!("table:template-name=\"{style}\""))
                {
                    wrong.push(format!("{format}, {name}: no {style}"));
                }
                last = xml;
            }
            let mut look = |when: &str, change: Change, got: Vec<String>| {
                if !allowed(change, &got, want) {
                    wrong.push(format!("{format}, {name}, {when}: {got:?}"));
                }
            };
            look("done", *change, words(worker, &now, dir));
            let out = dir.join(format!("out.{format}"));
            now.save_as(worker, &crate::file_url(&out), format)
                .expect("saves");
            let again = worker.load(&crate::file_url(&out)).expect("reopens");
            look("reopened", *change, words(worker, &again, dir));
            worker.close_doc(again).expect("closes");
            let made = undone(worker, &now, before);
            look("undone", Change::None, words(worker, &now, dir));
            // R32.15: a watermark records no step.
            if made == 0 && *name != "a watermark" {
                wrong.push(format!("{format}, {name}: no undo step"));
            }
            worker.close_doc(now).expect("closes");
        }
    }
    wrong
}

#[test]
fn writer_tables_keep_every_word_through_each_feature_and_file() {
    if skip() {
        return;
    }
    let rows = WORDS.map(|word| format!("<text:p>kept;{}</text:p>", spaced(word)));
    let (dir, mut worker, doc) = open(&text(&rows.concat()));
    run(&mut worker, &doc, "edit.select_all", &[]);
    run(&mut worker, &doc, "table.from_text", &[";", "true"]);
    let want: Vec<String> = WORDS
        .iter()
        .flat_map(|word| ["kept".to_string(), word.to_string()])
        .collect();
    assert_eq!(words(&mut worker, &doc, dir.path()), want, "made");
    let wrong = through(&mut worker, &doc, dir.path(), (&STEPS, 1), &want);
    assert!(wrong.is_empty(), "{} changed: {wrong:#?}", wrong.len());
}

/// Typed values and formulas stay as they are.
#[test]
fn a_table_style_keeps_formats_and_formulas() {
    if skip() {
        return;
    }
    const BOOK: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
 xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0"
 xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0"
 xmlns:number="urn:oasis:names:tc:opendocument:xmlns:datastyle:1.0"
 xmlns:ooow="http://openoffice.org/2004/writer"
 xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0"
 office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text">
 <office:automatic-styles>
  <number:percentage-style style:name="N1"><number:number number:decimal-places="1" number:min-integer-digits="1"/><number:text>%</number:text></number:percentage-style>
  <number:number-style style:name="N2"><number:number number:decimal-places="3" number:min-integer-digits="1"/></number:number-style>
  <style:style style:name="P" style:family="table-cell" style:data-style-name="N1"/>
  <style:style style:name="R" style:family="table-row"><style:table-row-properties style:row-height="2cm"/></style:style>
  <style:style style:name="Q" style:family="table-cell" style:data-style-name="N2"/>
 </office:automatic-styles>
 <office:body><office:text><table:table table:name="T"><table:table-column table:number-columns-repeated="2"/>
  <table:table-row table:style-name="R"><table:table-cell table:style-name="P" office:value-type="percentage" office:value="0.125"><text:p>12.5%</text:p></table:table-cell><table:table-cell table:style-name="Q" office:value-type="float" office:value="1.5"><text:p>1.500</text:p></table:table-cell></table:table-row>
  <table:table-row><table:table-cell table:style-name="Q" table:formula="ooow:&lt;B1&gt;*2" office:value-type="float" office:value="3"><text:p>3.000</text:p></table:table-cell><table:table-cell><text:p>007</text:p></table:table-cell></table:table-row>
 </table:table><text:p/></office:text></office:body>
</office:document>"#;
    /// Each cell's value, formula and words.
    fn read(flat: &str) -> Vec<String> {
        flat.split("<table:table-cell")
            .skip(1)
            .map(|cell| {
                let (head, rest) = cell.split_once('>').expect("its tag");
                let of = |name: &str| {
                    let (_, value) = head.split_once(&format!("{name}=\"")).unwrap_or(("", "\""));
                    value.split('"').next().unwrap_or_default().to_string()
                };
                let words = paragraphs(rest.split("</table:table-cell>").next().expect("its end"));
                let (value, formula) = (of("office:value"), of("table:formula"));
                format!("{value}|{formula}|{}", words.join(" "))
            })
            .collect()
    }
    let (dir, mut worker, doc) = open(BOOK);
    let want = read(&saved(&dir, &mut worker, &doc, "before.fodt"));
    assert_eq!(
        want,
        [
            "0.125||12.5%",
            "1.5||1.500",
            "3|ooow:&lt;B1&gt;*2|3.000",
            "||007"
        ]
    );
    let before = steps(&mut worker, &doc);
    run(&mut worker, &doc, "table.select", &[]);
    run(&mut worker, &doc, "table.optimal_height", &[]);
    let flat = saved(&dir, &mut worker, &doc, "fitted.fodt");
    assert_eq!(read(&flat), want, "a row made to fit");
    for name in ["Box List Blue", "Academic", "Default Table Style"] {
        run(&mut worker, &doc, "format.style", &[name, "TableStyles"]);
        let flat = saved(&dir, &mut worker, &doc, "styled.fodt");
        assert_eq!(read(&flat), want, "{name}");
    }
    let odt = dir.path().join("styled.odt");
    doc.save_as(&mut worker, &crate::file_url(&odt), "odt")
        .expect("saves");
    let again = worker.load(&crate::file_url(&odt)).expect("reopens");
    let flat = saved(&dir, &mut worker, &again, "again.fodt");
    assert_eq!(read(&flat), want, "reopened");
    assert!(undone(&mut worker, &doc, before) >= 4, "each was a step");
    // Undo drops a formula's stored result; opening works it out.
    let odt = dir.path().join("undone.odt");
    doc.save_as(&mut worker, &crate::file_url(&odt), "odt")
        .expect("saves");
    let again = worker.load(&crate::file_url(&odt)).expect("reopens");
    let flat = saved(&dir, &mut worker, &again, "undone.fodt");
    assert_eq!(read(&flat), want, "undone");
}

/// Words, numbers and formulas under a header.
fn book() -> String {
    let rows: String = WORDS
        .iter()
        .enumerate()
        .map(|(at, word)| {
            let word = spaced(word);
            let line = at + 2;
            format!(
                r#"<table:table-row><table:table-cell office:value-type="string"><text:p>{word}</text:p></table:table-cell><table:table-cell office:value-type="float" office:value="{line}"><text:p>{line}</text:p></table:table-cell><table:table-cell table:formula="of:=[.B{line}]*2" office:value-type="float"/></table:table-row>"#
            )
        })
        .collect();
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
 xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:of="urn:oasis:names:tc:opendocument:xmlns:of:1.2"
 xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.spreadsheet">
 <office:body><office:spreadsheet><table:table table:name="S"><table:table-row><table:table-cell><text:p>Word</text:p></table:table-cell><table:table-cell><text:p>Number</text:p></table:table-cell><table:table-cell><text:p>Twice</text:p></table:table-cell></table:table-row>{rows}</table:table></office:spreadsheet></office:body>
</office:document>"#
    )
}

#[test]
fn sheets_keep_every_cell_through_tables_sparklines_and_protected_rows() {
    if skip() {
        return;
    }
    let (dir, mut worker, doc) = open_book(&book());
    let look = |worker: &mut Worker, doc: &Doc| -> Vec<String> {
        // Escape lets go of a new chart.
        worker.post_key(doc, 0, 1281).expect("Escape posts");
        cells(worker, doc, "A1:C20")
            .replace("\r\n", "\n")
            .split('\n')
            .map(str::to_string)
            .take(20)
            .collect()
    };
    let mut want = look(&mut worker, &doc);
    let plain = want.clone();
    assert!(want[16].contains("555") && want[17].trim().is_empty());
    for (line, (at, word)) in want[1..].iter().zip(WORDS.iter().enumerate()) {
        assert_eq!(*line, format!("{word}\t{}\t{}", at + 2, (at + 2) * 2));
    }
    let free = ["selectLocked", "selectUnlocked", "insertRows", "deleteRows"].map(String::from);
    let protect = crate::sheet::protect_json("pw", &free);
    let style = "2450411,15725567,16777215,1";
    let doughnut = crate::sheet::Look {
        kind: "doughnut".into(),
        ..Default::default()
    };
    let doughnut = doughnut.to_json();
    let first = steps(&mut worker, &doc);
    for (name, blank, commands) in [
        (
            "named",
            None,
            vec![("table.style", vec!["A1:C17", style, "", "Words"])],
        ),
        (
            "renamed",
            None,
            vec![("table.rename", vec!["Words", "Said"])],
        ),
        (
            "a doughnut",
            None,
            vec![("chart.insert", vec!["B2:C5", "false", doughnut.as_str()])],
        ),
        (
            "a function",
            None,
            vec![
                ("cell.goto", vec!["H1"]),
                ("cell.enter", vec!["=SUM(B2:B3)"]),
            ],
        ),
        (
            "sparklines",
            None,
            vec![("sparkline", vec!["insert", "E2:E17", "B2:C17", "line"])],
        ),
        (
            "a row in, a row out",
            Some(8),
            vec![
                ("cell.goto", vec!["A5"]),
                ("rows.insert_below", vec![]),
                ("cell.goto", vec!["A6"]),
                ("rows.delete", vec![]),
                ("cell.goto", vec!["A9"]),
                ("rows.insert_above", vec![]),
            ],
        ),
        (
            "protected, rows in and out",
            Some(6),
            vec![
                ("cell.goto", vec!["1:20"]),
                ("cells.lock", vec!["false"]),
                ("sheet.protect", vec![protect.as_str()]),
                ("cell.goto", vec!["A3"]),
                ("rows.insert_below", vec![]),
                ("cell.goto", vec!["A4"]),
                ("rows.delete", vec![]),
                ("cell.goto", vec!["A7"]),
                ("rows.insert_above", vec![]),
            ],
        ),
    ] {
        let before = steps(&mut worker, &doc);
        for (id, values) in commands {
            run(&mut worker, &doc, id, &values);
        }
        assert!(steps(&mut worker, &doc) > before, "{name} is a step");
        if name == "a function" {
            assert_eq!(cells(&mut worker, &doc, "H1").trim(), "5");
        }
        if let Some(at) = blank {
            want.insert(at, "\t\t".into());
            want.truncate(20);
        }
        assert_eq!(look(&mut worker, &doc), want, "{name}");
        for format in ["xlsx", "ods"] {
            let out = dir.path().join(format!("out.{format}"));
            doc.save_as(&mut worker, &crate::file_url(&out), format)
                .expect("saves");
            let again = worker.load(&crate::file_url(&out)).expect("reopens");
            assert_eq!(look(&mut worker, &again), want, "{name}, {format}");
            worker.close_doc(again).expect("closes");
        }
    }
    assert!(undone(&mut worker, &doc, first) >= 11, "each was a step");
    assert_eq!(look(&mut worker, &doc), plain, "all undone");
}

/// Only an unlocked row goes, where that is allowed.
#[test]
fn a_protected_sheet_loses_only_the_row_it_may() {
    if skip() {
        return;
    }
    let look = |worker: &mut Worker, doc: &Doc| {
        let all = cells(worker, doc, "A1:C20").replace("\r\n", "\n");
        let lines = all.split('\n').take(20).map(str::to_string);
        lines.collect::<Vec<_>>()
    };
    for allowed in [false, true] {
        let (dir, mut worker, doc) = open_book(&book());
        let want = look(&mut worker, &doc);
        run(&mut worker, &doc, "cell.goto", &["4:4"]);
        run(&mut worker, &doc, "cells.lock", &["false"]);
        let mut may = ["selectLocked", "selectUnlocked"]
            .map(String::from)
            .to_vec();
        may.extend(allowed.then(|| "deleteRows".to_string()));
        let protect = crate::sheet::protect_json("pw", &may);
        run(&mut worker, &doc, "sheet.protect", &[&protect]);
        let before = steps(&mut worker, &doc);
        for locked in ["A3", "A5", "A17", "A3:A4", "A4:A5"] {
            run(&mut worker, &doc, "cell.goto", &[locked]);
            let gone = worker.run(&doc, "rows.delete", &[]);
            assert!(gone.is_err(), "{locked} goes, {allowed}");
            assert_eq!(look(&mut worker, &doc), want, "{locked}, {allowed}");
        }
        run(&mut worker, &doc, "cell.goto", &["A4"]);
        let gone = worker.run(&doc, "rows.delete", &[]);
        assert_eq!(gone.is_ok(), allowed, "{gone:?}");
        let mut left = want.clone();
        if allowed {
            left.remove(3);
        }
        // B4 went; the formulas below follow their own rows.
        assert_eq!(look(&mut worker, &doc), left, "row 4, {allowed}");
        for format in ["xlsx", "ods"] {
            let out = dir.path().join(format!("out.{format}"));
            doc.save_as(&mut worker, &crate::file_url(&out), format)
                .expect("saves");
            let again = worker.load(&crate::file_url(&out)).expect("reopens");
            assert_eq!(look(&mut worker, &again), left, "{format}, {allowed}");
            worker.close_doc(again).expect("closes");
        }
        assert_eq!(undone(&mut worker, &doc, before), usize::from(allowed));
        assert_eq!(look(&mut worker, &doc), want, "undone, {allowed}");
    }
}

#[test]
fn replacing_over_slides_changes_only_the_word() {
    if skip() {
        return;
    }
    let rest: String = WORDS
        .iter()
        .map(|word| format!("<text:p>{}</text:p>", spaced(word)))
        .collect();
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut worker = Worker::spawn(&install().expect("LOK"), &dir.path().join("p")).expect("up");
    let path = dir.path().join("deck.fodp");
    let deck = super::show::DECK
        .replace(
            "<text:p>First</text:p>",
            &format!("<text:p>Hello one</text:p>{rest}"),
        )
        .replace(
            "<text:p>Second</text:p>",
            &format!("<text:p>Hello two</text:p>{rest}"),
        );
    std::fs::write(&path, deck).expect("writes");
    let doc = worker.load(&crate::file_url(&path)).expect("loads");
    let look = |worker: &mut Worker, doc: &Doc| -> Vec<String> {
        said(&flat(worker, doc, dir.path(), "fodp"))
    };
    fn both<'a>(one: &'a str, two: &'a str) -> Vec<&'a str> {
        [&[one], &WORDS[..], &[two], &WORDS[..]].concat()
    }
    let before = both("Hello one", "Hello two");
    let want = both("Hi one", "Hi two");
    assert_eq!(look(&mut worker, &doc), before);
    let all = ["Hello", "false", "3", "256", "0", "1", "Hi"];
    run(&mut worker, &doc, "find.replace", &all);
    assert_eq!(look(&mut worker, &doc), want, "replaced");
    for format in ["pptx", "odp"] {
        let out = dir.path().join(format!("out.{format}"));
        doc.save_as(&mut worker, &crate::file_url(&out), format)
            .expect("saves");
        let again = worker.load(&crate::file_url(&out)).expect("reopens");
        assert_eq!(look(&mut worker, &again), want, "{format}");
        worker.close_doc(again).expect("closes");
    }
    run(&mut worker, &doc, "edit.undo", &[]);
    assert_eq!(look(&mut worker, &doc), before, "undone");
}

/// On plain lines, from the start of the third.
const LINES: [(Change, Step); 28] = [
    (
        Change::None,
        (
            "a heading",
            &[("format.style", &["Heading 1", "ParagraphStyles"])],
        ),
    ),
    (
        Change::None,
        ("line spacing", &[("paragraph.line_spacing", &["0", "130"])]),
    ),
    (
        Change::None,
        (
            "a border",
            &[(
                "paragraph.border",
                &["0:35:0", "0:35:0", "0:35:0", "0:35:0"],
            )],
        ),
    ),
    (
        Change::None,
        (
            "an indent",
            &[("paragraph.indent_set", &["hanging", "720"])],
        ),
    ),
    (
        Change::None,
        ("kept with the next", &[("paragraph.keep_next", &["true"])]),
    ),
    (
        Change::None,
        (
            "margins",
            &[("page.margins", &["1270", "1270", "1270", "1270"])],
        ),
    ),
    (
        Change::None,
        (
            "looks",
            &[
                ("edit.select_all", &[]),
                ("format.double_underline", &[]),
                ("format.overline", &[]),
                ("format.shadow", &[]),
                ("format.outline", &[]),
                ("format.small_caps", &[]),
                ("format.spacing", &["106"]),
            ],
        ),
    ),
    (
        Change::None,
        (
            "looks cleared",
            &[
                ("edit.select_all", &[]),
                ("format.bold", &[]),
                ("format.clear", &[]),
            ],
        ),
    ),
    (
        Change::Led,
        (
            "bullets",
            &[("edit.select_all", &[]), ("list.bullets", &[])],
        ),
    ),
    (
        Change::Case,
        (
            "other case",
            &[("edit.select_all", &[]), ("format.case_toggle", &[])],
        ),
    ),
    (Change::Moved, ("moved up", &[("paragraph.move_up", &[])])),
    (
        Change::Moved,
        ("moved down", &[("paragraph.move_down", &[])]),
    ),
    (Change::None, ("a line break", &[("text.line_break", &[])])),
    (Change::Here, ("a hard space", &[("text.nbsp", &[])])),
    (Change::Here, ("a hard hyphen", &[("text.nbhyphen", &[])])),
    (
        Change::Here,
        ("a soft hyphen", &[("text.soft_hyphen", &[])]),
    ),
    (
        Change::Here,
        ("dates", &[("field.date", &[]), ("field.date_var", &[])]),
    ),
    (
        Change::Here,
        ("times", &[("field.time", &[]), ("field.time_var", &[])]),
    ),
    (
        Change::None,
        (
            "facts",
            &[
                ("field.title", &[]),
                ("field.author", &[]),
                ("field.subject", &[]),
                ("field.update_all", &[]),
            ],
        ),
    ),
    (Change::None, ("a header", &[("header.go", &[])])),
    (Change::None, ("a footer", &[("footer.go", &[])])),
    (
        Change::None,
        (
            "a bookmark",
            &[
                ("bookmark.insert", &["Here"]),
                ("bookmark.delete", &["Here"]),
            ],
        ),
    ),
    (
        Change::None,
        (
            "a link",
            &[
                ("edit.select_all", &[]),
                ("link.insert", &["", "https://example.com/"]),
                ("link.remove", &[]),
            ],
        ),
    ),
    (
        Change::None,
        (
            "a picture turned",
            &[
                ("image.insert", &["PNG"]),
                ("image.flip_h", &[]),
                ("image.flip_v", &[]),
                ("image.rotate_left", &[]),
                ("image.rotate_right", &[]),
                ("image.rotate_right", &[]),
                ("image.rotate_reset", &[]),
                ("image.wrap_behind", &[]),
            ],
        ),
    ),
    (
        Change::None,
        (
            "a shape turned",
            &[
                ("draw.shape", &["ellipse", "true"]),
                ("image.flip_h", &[]),
                ("image.flip_v", &[]),
            ],
        ),
    ),
    (
        Change::None,
        (
            "a table of it",
            &[
                ("edit.select_all", &[]),
                ("table.from_text", &[";", "true"]),
            ],
        ),
    ),
    (
        Change::None,
        (
            "a watermark",
            &[(
                "page.watermark",
                &["DRAFT", "Liberation Sans", "45", "50", "12632256"],
            )],
        ),
    ),
    (
        Change::Word,
        (
            "a replacement",
            &[(
                "find.replace",
                &["TRUE", "false", "3", "0", "16", "1", "yes"],
            )],
        ),
    ),
];

/// Whether `got` is `want` but for `change`.
fn allowed(change: Change, got: &[String], want: &[String]) -> bool {
    let low =
        |words: &[String]| -> Vec<String> { words.iter().map(|w| w.to_lowercase()).collect() };
    let sorted = |words: &[String]| {
        let mut words = words.to_vec();
        words.sort();
        words
    };
    match change {
        Change::None => got == want,
        Change::Led => got.iter().eq(want.iter().map(|word| word.trim_start())),
        Change::Case => got != want && low(got) == low(want),
        Change::Moved => got != want && sorted(got) == sorted(want),
        Change::Word => got
            .iter()
            .eq(want.iter().map(|w| if w == "TRUE" { "yes" } else { w })),
        Change::Each => {
            let changed = want.iter().filter(|word| *word == "kept").count();
            changed == WORDS.len()
                && got
                    .iter()
                    .eq(want.iter().map(|w| if w == "kept" { "changed" } else { w }))
        }
        Change::Here => {
            got.len() == want.len()
                && got[2] != want[2]
                && got[2].ends_with(&want[2])
                && got[..2] == want[..2]
                && got[3..] == want[3..]
        }
    }
}

#[test]
fn writer_lines_keep_every_word_through_each_feature_and_file() {
    if skip() {
        return;
    }
    let lines = WORDS.map(|word| format!("<text:p>{}</text:p>", spaced(word)));
    let (dir, mut worker, doc) = open(&text(&lines.concat()));
    let want: Vec<String> = WORDS.map(str::to_string).to_vec();
    assert_eq!(words(&mut worker, &doc, dir.path()), want);
    let wrong = through(&mut worker, &doc, dir.path(), (&LINES, 2), &want);
    assert!(wrong.is_empty(), "{} changed: {wrong:#?}", wrong.len());
}

/// Typed, then left: a cell takes it as typed.
#[test]
fn a_new_table_keeps_what_is_typed_in_it() {
    if skip() {
        return;
    }
    let (dir, mut worker, doc) = open(&text("<text:p/>"));
    run(&mut worker, &doc, "table.insert", &["2", "3"]);
    let typed = ["007", "12%", "1.50", "$18", "-5", "4111111111111111"];
    let fill = |worker: &mut Worker| {
        for word in typed {
            for c in word.chars() {
                worker.post_key(&doc, c as u32, 0).expect("types");
            }
            // Tab; past the last cell it adds a row.
            worker.post_key(&doc, 0, 1282).expect("the next cell");
        }
    };
    fill(&mut worker);
    assert_eq!(words(&mut worker, &doc, dir.path()), typed, "a new table");
    run(
        &mut worker,
        &doc,
        "format.style",
        &["Box List Blue", "TableStyles"],
    );
    fill(&mut worker);
    let twice = [typed, typed].concat();
    assert_eq!(words(&mut worker, &doc, dir.path()), twice, "a styled one");
    for format in ["docx", "odt"] {
        let out = dir.path().join(format!("typed.{format}"));
        doc.save_as(&mut worker, &crate::file_url(&out), format)
            .expect("saves");
        let again = worker.load(&crate::file_url(&out)).expect("reopens");
        assert_eq!(words(&mut worker, &again, dir.path()), twice, "{format}");
        worker.close_doc(again).expect("closes");
    }
}

#[test]
fn a_slide_s_tools_keep_its_words() {
    if skip() {
        return;
    }
    let (dir, mut worker, doc) = super::show::open_deck();
    worker.run(&doc, "draw.text", &["true"]).expect("a box");
    for c in "007 12% $18".chars() {
        worker.post_key(&doc, c as u32, 0).expect("types");
    }
    let look = |worker: &mut Worker, doc: &Doc| -> Vec<String> {
        said(&flat(worker, doc, dir.path(), "fodp"))
    };
    let want = look(&mut worker, &doc);
    assert!(want.contains(&"007 12% $18".to_string()), "{want:?}");
    let before = steps(&mut worker, &doc);
    let mut last = flat(&mut worker, &doc, dir.path(), "fodp");
    for id in [
        "edit.select_all",
        "format.bold",
        "format.grow",
        "format.shadow",
        "list.bullets",
        "show.demote",
        "show.promote",
        "list.numbering",
        "paragraph.center",
        "show.clear_format",
    ] {
        run(&mut worker, &doc, id, &[]);
        let xml = flat(&mut worker, &doc, dir.path(), "fodp");
        assert!(xml != last || IDLE.contains(&id), "{id} did nothing");
        assert_eq!(said(&xml), want, "{id}");
        last = xml;
    }
    for format in ["pptx", "odp"] {
        let out = dir.path().join(format!("tools.{format}"));
        doc.save_as(&mut worker, &crate::file_url(&out), format)
            .expect("saves");
        let again = worker.load(&crate::file_url(&out)).expect("reopens");
        assert_eq!(look(&mut worker, &again), want, "{format}");
        worker.close_doc(again).expect("closes");
    }
    // Typing keeps its own history; Escape ends it.
    worker.post_key(&doc, 0, 1281).expect("Escape posts");
    for _ in 0..40 {
        if steps(&mut worker, &doc) <= before {
            break;
        }
        run(&mut worker, &doc, "edit.undo", &[]);
    }
    assert_eq!(steps(&mut worker, &doc), before, "all undone");
    let xml = flat(&mut worker, &doc, dir.path(), "fodp");
    assert_ne!(xml, last, "the looks went back");
    assert_eq!(said(&xml), want, "undone");
}
