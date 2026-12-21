use super::analysis::{cells, skip, steps};
use super::rules::row;
use super::sheet::open_book;
use super::*;
use crate::sheet::{
    self, Scale,
    csv::{Column, Encoding, Import},
};

/// Two sheets: S1 heads a sum, S2 holds a list.
fn book() -> String {
    let first = [row(&["Name", "Total"]), row(&["Sum"])].concat();
    let second: String = [["Item", "Note"], ["Pen", "a;b"], ["Ink", "2"]]
        .iter()
        .map(|cells| row(cells))
        .collect();
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
 xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0"
 xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.spreadsheet">
 <office:body><office:spreadsheet>
 <table:table table:name="S1">{first}</table:table>
 <table:table table:name="S2">{second}</table:table>
 </office:spreadsheet></office:body>
</office:document>"#
    )
}

fn import(dir: &Path, worker: &mut Worker, bytes: &[u8], how: &Import) -> Doc {
    import_as("in.csv", dir, worker, bytes, how)
}

fn import_as(name: &str, dir: &Path, worker: &mut Worker, bytes: &[u8], how: &Import) -> Doc {
    let path = dir.join(name);
    std::fs::write(&path, bytes).expect("writes");
    worker
        .import(&crate::file_url(&path), how)
        .expect("imports")
}

fn flat(worker: &mut Worker, doc: &Doc, dir: &Path) -> String {
    let out = dir.join("out.fods");
    doc.save_as(worker, &crate::file_url(&out), "fods")
        .expect("saves");
    std::fs::read_to_string(out).expect("reads")
}

#[test]
fn csv_imports_keep_codes_and_leave_formulas_as_text() {
    if skip() {
        return;
    }
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut worker = Worker::spawn(&install().expect("LOK"), &dir.path().join("p")).expect("up");
    let text = "Account,Code,Amount,Formula,When\n00123,12345678901234567890,1.5,=1+1,2026-03-04\n";
    let how = Import {
        separator: ',',
        quote: Some('"'),
        encoding: Encoding::Utf8,
        columns: vec![
            Column::Text,
            Column::Text,
            Column::Standard,
            Column::Standard,
            Column::DateYmd,
        ],
        font: String::new(),
    };
    let doc = import(dir.path(), &mut worker, text.as_bytes(), &how);
    let xml = flat(&mut worker, &doc, dir.path());
    assert!(xml.contains("<text:p>00123</text:p>"), "the zero stays");
    assert!(
        xml.contains("<text:p>12345678901234567890</text:p>"),
        "the long code stays text"
    );
    assert!(
        xml.contains(r#"office:value="1.5""#),
        "the amount is a number"
    );
    assert!(!xml.contains("table:formula"), "no text ran as a formula");
    assert!(
        xml.contains("<text:p>=1+1</text:p>"),
        "the formula text stays"
    );
    assert!(
        xml.contains(r#"office:date-value="2026-03-04""#),
        "the date column reads year first"
    );
}

#[test]
fn csv_imports_take_the_encoding_separator_and_quote() {
    if skip() {
        return;
    }
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut worker = Worker::spawn(&install().expect("LOK"), &dir.path().join("p")).expect("up");
    // 名称<TAB>值 / '苹果<TAB>x'<TAB>3 in GB18030.
    let mut bytes = vec![0xC3, 0xFB, 0xB3, 0xC6, b'\t', 0xD6, 0xB5, b'\n', b'\''];
    bytes.extend([0xC6, 0xBB, 0xB9, 0xFB]);
    bytes.extend(b"\tx'\t3\n");
    let how = Import {
        separator: '\t',
        quote: Some('\''),
        encoding: Encoding::Gb18030,
        columns: Vec::new(),
        font: String::new(),
    };
    let doc = import(dir.path(), &mut worker, &bytes, &how);
    let xml = flat(&mut worker, &doc, dir.path());
    assert!(xml.contains("<text:p>名称</text:p>") && xml.contains("<text:p>值</text:p>"));
    assert!(
        xml.contains("<text:p>苹果<text:tab/>x</text:p>"),
        "the quote holds the tab"
    );
    assert!(xml.contains(r#"office:value="3""#), "the number reads");
}

#[test]
fn shift_jis_imports_as_excel_writes_it() {
    if skip() {
        return;
    }
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut worker = Worker::spawn(&install().expect("LOK"), &dir.path().join("p")).expect("up");
    // ①㈱～日本 as Japanese Excel saves it: Windows-932.
    let bytes = [
        0x87, 0x40, 0x87, 0x8A, 0x81, 0x60, 0x93, 0xFA, 0x96, 0x7B, b'\n',
    ];
    let how = Import {
        separator: ',',
        quote: Some('"'),
        encoding: Encoding::ShiftJis,
        columns: Vec::new(),
        font: String::new(),
    };
    let doc = import(dir.path(), &mut worker, &bytes, &how);
    let xml = flat(&mut worker, &doc, dir.path());
    assert!(
        xml.contains("<text:p>①㈱～日本</text:p>"),
        "Windows-932 characters read"
    );
}

#[test]
fn csv_imports_read_vietnamese_windows_1258() {
    if skip() {
        return;
    }
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut worker = Worker::spawn(&install().expect("LOK"), &dir.path().join("p")).expect("up");
    // Vietnamese Excel writes ẵ as ă plus combining tilde.
    let bytes = [
        0xD0, 0xE0, b' ', b'N', 0xE3, 0xDE, b'n', b'g', b',', b'3', b'\n',
    ];
    let how = Import {
        separator: ',',
        quote: Some('"'),
        encoding: Encoding::Windows1258,
        columns: Vec::new(),
        font: String::new(),
    };
    let doc = import(dir.path(), &mut worker, &bytes, &how);
    let xml = flat(&mut worker, &doc, dir.path());
    assert!(xml.contains("<text:p>Đà Nă\u{303}ng</text:p>"), "{xml}");
    assert!(xml.contains(r#"office:value="3""#), "the number reads");
}

#[test]
fn a_txt_file_imports_as_a_sheet() {
    if skip() {
        return;
    }
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut worker = Worker::spawn(&install().expect("LOK"), &dir.path().join("p")).expect("up");
    let how = Import {
        separator: ',',
        quote: Some('"'),
        encoding: Encoding::Utf8,
        columns: vec![Column::Text],
        font: String::new(),
    };
    let doc = import_as(
        "notes.txt",
        dir.path(),
        &mut worker,
        b"Account,Value\n00123,1.5\n",
        &how,
    );
    assert_eq!(
        doc.sheets(&mut worker).expect("sheets").list.len(),
        1,
        "a sheet, not a page"
    );
    assert_eq!(cells(&mut worker, &doc, "A2"), "00123");
}

#[test]
fn text_exports_write_the_shown_sheet_as_values() {
    if skip() {
        return;
    }
    let (dir, mut worker, doc) = open_book(&book());
    worker.run(&doc, "cell.goto", &["B2"]).expect("B2");
    worker.run(&doc, "cell.enter", &["=1+2"]).expect("the sum");
    let out = dir.path().join("out.csv");
    doc.export_text(&mut worker, &crate::file_url(&out), ';')
        .expect("exports S1");
    // Windows writes CSV lines with CRLF, as RFC 4180 does.
    let first = std::fs::read_to_string(&out)
        .expect("reads")
        .replace("\r\n", "\n");
    assert_eq!(first, "Name;Total\nSum;3\n", "values, not formulas");
    doc.show_sheet(&mut worker, 1).expect("S2");
    doc.export_text(&mut worker, &crate::file_url(&out), ';')
        .expect("exports S2");
    let second = std::fs::read_to_string(&out)
        .expect("reads")
        .replace("\r\n", "\n");
    assert_eq!(second, "Item;Note\nPen;\"a;b\"\nInk;2\n", "only S2");
}

fn layout(worker: &mut Worker, doc: &Doc) -> sheet::PrintLayout {
    let json = worker.values(doc, sheet::LAYOUT).expect("the layout");
    sheet::print_layout(&json).expect("parses")
}

#[test]
fn print_layouts_set_areas_titles_page_and_breaks() {
    if skip() {
        return;
    }
    let (dir, mut worker, doc) = open_book(&book());
    let fresh = layout(&mut worker, &doc);
    assert_eq!(fresh.areas, Vec::<String>::new());
    assert_eq!(fresh.scale, Scale::Percent(100));
    assert_eq!(fresh.sheets, ["S1", "S2"], "one page style");
    let before = steps(&mut worker, &doc);
    worker
        .run(&doc, "print.area", &["$A$1:$B$2", "$1:$1", "$A:$A"])
        .expect("sets the area");
    let page = sheet::page_json(true, Scale::Fit(1, 0));
    worker
        .run(&doc, "page.setup", &[&page])
        .expect("sets the page");
    assert_eq!(steps(&mut worker, &doc), before + 2, "two undo steps");
    let set = layout(&mut worker, &doc);
    assert_eq!(set.areas, ["$A$1:$B$2"]);
    assert_eq!((set.rows, set.columns), (Some((1, 1)), Some((1, 1))));
    assert_eq!((set.landscape, set.scale), (true, Scale::Fit(1, 0)));
    let wide = sheet::page_json(true, Scale::Percent(500));
    assert!(
        worker.run(&doc, "page.setup", &[&wide]).is_err(),
        "500% is refused"
    );
    worker.run(&doc, "cell.goto", &["B3"]).expect("B3");
    worker.run(&doc, "break.row", &[]).expect("a row break");
    assert!(layout(&mut worker, &doc).row_break);
    worker.run(&doc, "break.row_remove", &[]).expect("removed");
    assert!(!layout(&mut worker, &doc).row_break);
    let xlsx = dir.path().join("out.xlsx");
    doc.save_as(&mut worker, &crate::file_url(&xlsx), "xlsx")
        .expect("saves");
    let again = worker.load(&crate::file_url(&xlsx)).expect("reloads");
    let kept = layout(&mut worker, &again);
    assert_eq!(kept.areas, ["$A$1:$B$2"], "the area survives XLSX");
    assert_eq!((kept.rows, kept.columns), (Some((1, 1)), Some((1, 1))));
    assert_eq!((kept.landscape, kept.scale), (true, Scale::Fit(1, 0)));
}

fn protection(worker: &mut Worker, doc: &Doc) -> sheet::Protection {
    let json = worker
        .values(doc, sheet::PROTECTION)
        .expect("the protection");
    sheet::protection(&json).expect("parses")
}

#[test]
fn protection_guards_locked_cells_and_keeps_its_password() {
    if skip() {
        return;
    }
    let (_dir, mut worker, doc) = open_book(&book());
    worker.run(&doc, "cell.goto", &["B1"]).expect("B1");
    worker
        .run(&doc, "cells.lock", &["false"])
        .expect("unlocks B1");
    let allow = vec!["selectLocked".to_string(), "selectUnlocked".to_string()];
    let on = sheet::protect_json("pw", &allow);
    worker.run(&doc, "sheet.protect", &[&on]).expect("protects");
    let read = protection(&mut worker, &doc);
    assert!(read.protected && read.password);
    assert_eq!(read.allow, allow);
    worker.run(&doc, "cell.goto", &["A1"]).expect("A1");
    let _ = worker.run(&doc, "cell.enter", &["x"]);
    assert_eq!(cells(&mut worker, &doc, "A1"), "Name", "A1 is locked");
    worker.run(&doc, "cell.goto", &["B1"]).expect("B1");
    worker
        .run(&doc, "cell.enter", &["y"])
        .expect("B1 takes text");
    assert_eq!(cells(&mut worker, &doc, "B1"), "y");
    let wrong = sheet::unprotect_json("nope");
    assert!(worker.run(&doc, "sheet.protect", &[&wrong]).is_err());
    assert!(protection(&mut worker, &doc).protected, "still protected");
    let right = sheet::unprotect_json("pw");
    worker
        .run(&doc, "sheet.protect", &[&right])
        .expect("unprotects");
    assert!(!protection(&mut worker, &doc).protected);
}

/// A cell's formula and value in an OOXML sheet.
fn ooxml_cell(column: &str, formula: &str, value: &str) -> String {
    format!(r#"<c r="{column}1"><f>{formula}</f><v>{value}</v></c>"#)
}

#[test]
fn excel_caches_recompute_unless_the_function_is_unknown() {
    if skip() {
        return;
    }
    let (dir, mut worker, doc) = open_book(&book());
    let xlsx = dir.path().join("saved.xlsx");
    doc.save_as(&mut worker, &crate::file_url(&xlsx), "xlsx")
        .expect("saves");
    let mut parts = super::zip::entries(&std::fs::read(&xlsx).expect("reads the xlsx"));
    let (_, sheet) = parts
        .iter_mut()
        .find(|(name, _)| name == "xl/worksheets/sheet1.xml")
        .expect("the sheet");
    // Excel caches: an unknown function's and a stale one.
    let xml = String::from_utf8(sheet.clone()).expect("UTF-8");
    let at = xml.find("<sheetData>").expect("sheet data") + "<sheetData>".len();
    let both = ooxml_cell("A", "FUTUREFN(1)", "42") + &ooxml_cell("B", "1+1", "7");
    let row = format!(r#"<row r="1">{both}</row>"#);
    let end = xml[at..].find("</row>").expect("row one") + at + "</row>".len();
    *sheet = format!("{}{row}{}", &xml[..at], &xml[end..]).into_bytes();
    let excel = dir.path().join("excel.xlsx");
    std::fs::write(&excel, super::zip::stored(&parts)).expect("writes");
    let opened = worker.load(&crate::file_url(&excel)).expect("loads");
    // The file's result, which the banner names (D-02).
    assert_eq!(cells(&mut worker, &opened, "A1"), "42", "the file's result");
    let named = sheet::kept(&worker.values(&opened, sheet::KEPT).expect("reads")).expect("parses");
    assert_eq!(named.len(), 1, "{named:?}");
    assert_eq!(
        cells(&mut worker, &opened, "B1"),
        "2",
        "a stale cache recomputes"
    );
    let again = dir.path().join("again.fods");
    opened
        .save_as(&mut worker, &crate::file_url(&again), "fods")
        .expect("saves");
    let kept = std::fs::read_to_string(again).expect("reads");
    assert!(
        kept.contains("of:=FUTUREFN(1)"),
        "the formula stays as written"
    );
}

#[test]
fn linked_values_stay_as_saved_and_are_named() {
    if skip() {
        return;
    }
    let (dir, mut worker, doc) = open_book(&book());
    let source = dir.path().join("source.ods");
    doc.save_as(&mut worker, &crate::file_url(&source), "ods")
        .expect("saves the source");
    let reader = worker
        .load(&crate::file_url(&dir.path().join("book.fods")))
        .expect("a second copy");
    let formula = format!("='{}/[source.ods]S1'!A1", dir.path().display());
    worker.run(&reader, "cell.goto", &["D1"]).expect("D1");
    worker
        .run(&reader, "cell.enter", &[&formula])
        .expect("the link");
    assert_eq!(cells(&mut worker, &reader, "D1"), "Name");
    let saved = dir.path().join("reader.xlsx");
    reader
        .save_as(&mut worker, &crate::file_url(&saved), "xlsx")
        .expect("saves");
    std::fs::remove_file(&source).expect("the source goes");
    let offline = worker.load(&crate::file_url(&saved)).expect("reloads");
    assert_eq!(
        cells(&mut worker, &offline, "D1"),
        "Name",
        "the old value stays"
    );
    let links = crate::links::sources(&worker.values(&offline, crate::links::LIST).expect("reads"))
        .expect("parses");
    assert_eq!(links, [crate::file_url(&source)], "the source is named");
    let plain = crate::links::sources(&worker.values(&doc, crate::links::LIST).expect("reads"))
        .expect("parses");
    assert!(plain.is_empty());
}

// The Default style takes it before the rows (#261).
#[test]
fn csv_imports_take_the_cells_font_and_nothing_to_undo() {
    if skip() {
        return;
    }
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut worker = Worker::spawn(&install().expect("LOK"), &dir.path().join("p")).expect("up");
    let mut how = Import {
        separator: ',',
        quote: Some('"'),
        encoding: Encoding::Utf8,
        columns: Vec::new(),
        font: "Liberation Mono".into(),
    };
    let text = "Name,名称\n1,2\n".as_bytes();
    let doc = import(dir.path(), &mut worker, text, &how);
    let seen = poll_until(&mut worker, &doc, &Events::default(), HANG, |seen| {
        seen.states.iter().any(|(state, _)| state == ".uno:Undo")
    });
    let undo = seen.states.iter().rfind(|(state, _)| state == ".uno:Undo");
    let undo = undo.map(|(_, value)| value.as_str());
    assert_eq!(undo, Some("disabled"), "the font is no step");
    let xml = flat(&mut worker, &doc, dir.path());
    let style = |xml: &str| {
        let from = xml
            .find(r#"<style:style style:name="Default""#)
            .expect("a style");
        let to = xml[from..].find("</style:style>").expect("its end");
        xml[from..from + to].to_string()
    };
    let named = style(&xml);
    for script in ["", "-asian", "-complex"] {
        let font = format!(r#"style:font-name{script}="Liberation Mono""#);
        assert!(named.contains(&font), "{font} in {named}");
    }
    // Without one, the kernel's default stays.
    how.font.clear();
    let doc = import_as("plain.csv", dir.path(), &mut worker, text, &how);
    let xml = flat(&mut worker, &doc, dir.path());
    assert!(!style(&xml).contains("Liberation Mono"), "{}", style(&xml));
}
