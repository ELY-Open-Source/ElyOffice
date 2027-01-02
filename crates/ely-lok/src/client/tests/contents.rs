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

/// A Writer step: its name, its commands.
type Step = (
    &'static str,
    &'static [(&'static str, &'static [&'static str])],
);

/// Each starts in the table's second row.
const STEPS: [Step; 14] = [
    (
        "a style",
        &[("format.style", &["Box List Blue", "TableStyles"])],
    ),
    (
        "a style, then another",
        &[
            ("format.style", &["Academic", "TableStyles"]),
            ("format.style", &["Default Table Style", "TableStyles"]),
        ],
    ),
    (
        "a style, then a row",
        &[
            ("format.style", &["Elegant", "TableStyles"]),
            ("table.row_below", &[]),
        ],
    ),
    (
        "a style, then a column",
        &[
            ("format.style", &["Elegant", "TableStyles"]),
            ("table.column_right", &[]),
        ],
    ),
    (
        "a style, then a split",
        &[
            ("format.style", &["Financial", "TableStyles"]),
            ("table.split_table", &["3"]),
        ],
    ),
    (
        "a style, then merged cells",
        &[
            ("format.style", &["Box List Red", "TableStyles"]),
            ("table.select_row", &[]),
            ("table.merge", &[]),
        ],
    ),
    (
        "a style, then split cells",
        &[
            ("format.style", &["Box List Red", "TableStyles"]),
            ("table.split", &["2", "true"]),
        ],
    ),
    (
        "a style, then cleared",
        &[
            ("format.style", &["Box List Red", "TableStyles"]),
            ("table.select", &[]),
            ("format.clear", &[]),
        ],
    ),
    ("a split", &[("table.split_table", &["3"])]),
    ("to text", &[("table.to_text", &["\t"])]),
    ("widths", &[("table.optimal_width", &[])]),
    (
        "borders",
        &[(
            "table.borders",
            &["0:26:0", "0:26:0", "0:26:0", "0:26:0", "keep", "keep"],
        )],
    ),
    (
        "a watermark",
        &[(
            "page.watermark",
            &["DRAFT", "Liberation Sans", "45", "50", "12632256"],
        )],
    ),
    (
        "a replacement",
        &[(
            "find.replace",
            &["kept", "false", "3", "0", "16", "1", "kept"],
        )],
    ),
];

fn run(worker: &mut Worker, doc: &Doc, id: &str, values: &[&str]) {
    worker
        .run(doc, id, values)
        .unwrap_or_else(|error| panic!("{id}: {error}"));
}

/// The body's words in order, empty paragraphs aside.
fn words(worker: &mut Worker, doc: &Doc, dir: &std::path::Path) -> Vec<String> {
    let path = dir.join("read.fodt");
    doc.save_as(worker, &crate::file_url(&path), "fodt")
        .expect("saves");
    let flat = std::fs::read_to_string(&path).expect("reads");
    let (_, body) = flat.split_once("<office:text").expect("a body");
    let mut said = Vec::new();
    for part in body.split("<text:p").skip(1) {
        let part = part.split("</text:p>").next().expect("its end");
        let (head, part) = part.split_once('>').expect("its tag");
        if head.ends_with('/') {
            continue;
        }
        let part = part.replace("<text:tab/>", "\t").replace("<text:s/>", " ");
        let mut plain = String::new();
        for piece in part.split('<') {
            plain.push_str(piece.split_once('>').map_or(piece, |(_, after)| after));
        }
        said.extend(
            plain
                .split('\t')
                .filter(|word| !word.is_empty())
                .map(str::to_string),
        );
    }
    said
}

#[test]
fn writer_tables_keep_every_word_through_each_feature_and_file() {
    if skip() {
        return;
    }
    let rows = WORDS.map(|word| {
        let word = match word.strip_prefix(' ') {
            Some(rest) => format!("<text:s/>{rest}"),
            None => word.to_string(),
        };
        format!("<text:p>kept;{word}</text:p>")
    });
    let (dir, mut worker, doc) = open(&text(&rows.concat()));
    run(&mut worker, &doc, "edit.select_all", &[]);
    run(&mut worker, &doc, "table.from_text", &[";", "true"]);
    let want: Vec<String> = WORDS
        .iter()
        .flat_map(|word| ["kept".to_string(), word.to_string()])
        .collect();
    let mut wrong = Vec::new();
    let mut look = |what: String, got: Vec<String>| {
        if got != want {
            let first = got.iter().zip(&want).find(|(got, want)| got != want);
            wrong.push(format!(
                "{what}: {} of {}, {first:?}",
                got.len(),
                want.len()
            ));
        }
    };
    look("made".into(), words(&mut worker, &doc, dir.path()));
    for format in ["docx", "odt"] {
        let source = dir.path().join(format!("source.{format}"));
        doc.save_as(&mut worker, &crate::file_url(&source), format)
            .expect("the source");
        for (name, commands) in STEPS {
            let now = worker.load(&crate::file_url(&source)).expect("opens");
            worker.post_key(&now, 0, 1024).expect("down a row");
            let before = steps(&mut worker, &now);
            for (id, values) in commands {
                run(&mut worker, &now, id, values);
            }
            let what = format!("{format}, {name}");
            look(what.clone(), words(&mut worker, &now, dir.path()));
            let out = dir.path().join(format!("out.{format}"));
            now.save_as(&mut worker, &crate::file_url(&out), format)
                .expect("saves");
            let again = worker.load(&crate::file_url(&out)).expect("reopens");
            look(
                format!("{what}, reopened"),
                words(&mut worker, &again, dir.path()),
            );
            worker.close_doc(again).expect("closes");
            while steps(&mut worker, &now) > before {
                run(&mut worker, &now, "edit.undo", &[]);
            }
            look(
                format!("{what}, undone"),
                words(&mut worker, &now, dir.path()),
            );
            worker.close_doc(now).expect("closes");
        }
    }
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
  <style:style style:name="Q" style:family="table-cell" style:data-style-name="N2"/>
 </office:automatic-styles>
 <office:body><office:text><table:table table:name="T"><table:table-column table:number-columns-repeated="2"/>
  <table:table-row><table:table-cell table:style-name="P" office:value-type="percentage" office:value="0.125"><text:p>12.5%</text:p></table:table-cell><table:table-cell table:style-name="Q" office:value-type="float" office:value="1.5"><text:p>1.500</text:p></table:table-cell></table:table-row>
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
}

#[test]
fn sheets_keep_every_cell_through_tables_sparklines_and_protected_rows() {
    if skip() {
        return;
    }
    let rows: String = WORDS
        .iter()
        .enumerate()
        .map(|(at, word)| {
            let word = match word.strip_prefix(' ') {
                Some(rest) => format!("<text:s/>{rest}"),
                None => word.to_string(),
            };
            let line = at + 2;
            format!(
                r#"<table:table-row><table:table-cell office:value-type="string"><text:p>{word}</text:p></table:table-cell><table:table-cell office:value-type="float" office:value="{line}"><text:p>{line}</text:p></table:table-cell><table:table-cell table:formula="of:=[.B{line}]*2" office:value-type="float"/></table:table-row>"#
            )
        })
        .collect();
    let (dir, mut worker, doc) = open_book(&format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
 xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:of="urn:oasis:names:tc:opendocument:xmlns:of:1.2"
 xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.spreadsheet">
 <office:body><office:spreadsheet><table:table table:name="S"><table:table-row><table:table-cell><text:p>Word</text:p></table:table-cell><table:table-cell><text:p>Number</text:p></table:table-cell><table:table-cell><text:p>Twice</text:p></table:table-cell></table:table-row>{rows}</table:table></office:spreadsheet></office:body>
</office:document>"#
    ));
    let look = |worker: &mut Worker, doc: &Doc| -> Vec<String> {
        cells(worker, doc, "A1:C20")
            .replace("\r\n", "\n")
            .split('\n')
            .filter(|line| !line.replace('\t', "").is_empty())
            .map(str::to_string)
            .collect()
    };
    let want = look(&mut worker, &doc);
    for (line, (at, word)) in want[1..].iter().zip(WORDS.iter().enumerate()) {
        assert_eq!(*line, format!("{word}\t{}\t{}", at + 2, (at + 2) * 2));
    }
    let free = ["selectLocked", "selectUnlocked", "insertRows", "deleteRows"].map(String::from);
    let protect = crate::sheet::protect_json("pw", &free);
    let style = "2450411,15725567,16777215,1";
    let first = steps(&mut worker, &doc);
    for (name, commands) in [
        (
            "named",
            vec![("table.style", vec!["A1:C17", style, "", "Words"])],
        ),
        ("renamed", vec![("table.rename", vec!["Words", "Said"])]),
        (
            "sparklines",
            vec![("sparkline", vec!["insert", "E2:E17", "B2:C17", "line"])],
        ),
        (
            "a row in, a row out",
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
            "protected, a row in",
            vec![
                ("cell.goto", vec!["A3"]),
                ("cells.lock", vec!["false"]),
                ("sheet.protect", vec![protect.as_str()]),
                ("cell.goto", vec!["A3"]),
                ("rows.insert_below", vec![]),
            ],
        ),
    ] {
        for (id, values) in commands {
            run(&mut worker, &doc, id, &values);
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
    while steps(&mut worker, &doc) > first {
        run(&mut worker, &doc, "edit.undo", &[]);
    }
    assert_eq!(look(&mut worker, &doc), want, "all undone");
}

#[test]
fn replacing_over_slides_changes_only_the_word() {
    if skip() {
        return;
    }
    let rest: String = WORDS
        .iter()
        .map(|word| format!("<text:p>{}</text:p>", word.trim()))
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
        let out = dir.path().join("read.fodp");
        doc.save_as(worker, &crate::file_url(&out), "fodp")
            .expect("saves");
        let flat = std::fs::read_to_string(&out).expect("reads");
        let (_, body) = flat.split_once("<office:presentation").expect("slides");
        let said = paragraphs(body).into_iter();
        said.filter(|line| !line.is_empty()).collect()
    };
    let before = look(&mut worker, &doc);
    assert_eq!(before.len(), 2 * (WORDS.len() + 1));
    let want: Vec<String> = before
        .iter()
        .map(|line| line.replace("Hello", "Hi"))
        .collect();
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
