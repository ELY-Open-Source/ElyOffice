//! Clicks in Writer page margins: lines, headers, footers.

use super::input::{open, paragraphs, saved};
use super::*;

/// How long an input may take to show.
const SETTLE: std::time::Duration = std::time::Duration::from_secs(3);
/// Three paragraphs on a page with 2 cm margins.
const LINES_FODT: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text">
 <office:automatic-styles><style:page-layout style:name="pm1"><style:page-layout-properties fo:page-width="21cm" fo:page-height="29.7cm" fo:margin-top="2cm" fo:margin-bottom="2cm" fo:margin-left="2cm" fo:margin-right="2cm"/></style:page-layout></office:automatic-styles>
 <office:master-styles><style:master-page style:name="Standard" style:page-layout-name="pm1"/></office:master-styles>
 <office:body><office:text><text:p>first line</text:p><text:p/><text:p>third</text:p></office:text></office:body>
</office:document>"#;

#[test]
fn a_click_in_the_left_margin_selects_the_line() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    // Page at the 284-twip border; body 1134 twips in.
    let (margin, body) = (284 + 500, 284 + 1134);
    let line = |n: i32| body + 140 + n * 276;
    let (dir, mut worker, doc) = open(LINES_FODT);
    let settle = |worker: &mut Worker| {
        poll_until(worker, &doc, &Events::default(), SETTLE, |_| false);
    };
    click(&mut worker, &doc, margin, line(0));
    settle(&mut worker);
    let text = doc.selection_text(&mut worker).expect("the selection");
    assert_eq!(
        text.trim_end(),
        "first line",
        "the whole first line: {text:?}"
    );
    click(&mut worker, &doc, margin, line(1));
    settle(&mut worker);
    worker.post_key(&doc, 0, 1286).expect("delete");
    settle(&mut worker);
    assert_eq!(
        paragraphs(&saved(&dir, &mut worker, &doc, "out.fodt")),
        ["first line", "third"],
        "the empty line goes"
    );
}
/// A double click: two presses, the second counted twice.
fn double_click(worker: &mut Worker, doc: &Doc, x: i32, y: i32) {
    for (kind, count) in [(0, 1), (1, 1), (0, 2), (1, 2)] {
        let event = Mouse {
            kind,
            x,
            y,
            count,
            buttons: 1,
            modifiers: 0,
        };
        worker.post_mouse(doc, event).expect("the click posts");
    }
}

#[test]
fn a_double_click_in_an_empty_margin_opens_its_header_or_footer() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    // A4 at the 284-twip border, 16838 twips tall, 1134 margins.
    let (x, top, bottom) = (284 + 1134 + 500, 284 + 500, 284 + 16838 - 500);
    let (dir, mut worker, doc) = open(LINES_FODT);
    let settle = |worker: &mut Worker| {
        poll_until(worker, &doc, &Events::default(), SETTLE, |_| false);
    };
    double_click(&mut worker, &doc, x, top);
    settle(&mut worker);
    super::roundtrip::type_in(&mut worker, &doc, "Head");
    settle(&mut worker);
    double_click(&mut worker, &doc, x, bottom);
    settle(&mut worker);
    super::roundtrip::type_in(&mut worker, &doc, "Foot");
    settle(&mut worker);
    let docx = dir.path().join("out.docx");
    doc.save_as(&mut worker, &crate::file_url(&docx), "docx")
        .expect("saves docx");
    let again = worker
        .load(&crate::file_url(&docx))
        .expect("the docx loads");
    let xml = saved(&dir, &mut worker, &again, "out.fodt");
    let part = |tag: &str| {
        xml.find(&format!("<style:{tag}>")).map(|at| {
            xml[at..at + xml[at..].find(&format!("</style:{tag}>")).expect("closes")].to_string()
        })
    };
    assert!(
        part("header").is_some_and(|header| header.contains("Head")),
        "the header holds the words"
    );
    assert!(
        part("footer").is_some_and(|footer| footer.contains("Foot")),
        "the footer holds the words"
    );
    let body = &xml[xml.find("<office:body>").expect("a body")..];
    assert_eq!(
        paragraphs(body),
        ["first line", "", "third"],
        "the body is untouched"
    );
}
/// Two paragraphs, the last one empty.
const LAST_EMPTY_FODT: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text">
 <office:automatic-styles><style:page-layout style:name="pm1"><style:page-layout-properties fo:page-width="21cm" fo:page-height="29.7cm" fo:margin-top="2cm" fo:margin-bottom="2cm" fo:margin-left="2cm" fo:margin-right="2cm"/></style:page-layout></office:automatic-styles>
 <office:master-styles><style:master-page style:name="Standard" style:page-layout-name="pm1"/></office:master-styles>
 <office:body><office:text><text:p>first line</text:p><text:p/></office:text></office:body>
</office:document>"#;

#[test]
fn the_documents_empty_last_line_goes_with_delete() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (margin, body) = (284 + 500, 284 + 1134);
    let (dir, mut worker, doc) = open(LAST_EMPTY_FODT);
    click(&mut worker, &doc, margin, body + 140 + 276);
    poll_until(&mut worker, &doc, &Events::default(), SETTLE, |_| false);
    worker.post_key(&doc, 0, 1286).expect("delete");
    poll_until(&mut worker, &doc, &Events::default(), SETTLE, |_| false);
    assert_eq!(
        paragraphs(&saved(&dir, &mut worker, &doc, "out.fodt")),
        ["first line"]
    );
}

/// A footnote low on a page without a footer.
const NOTE_FODT: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text">
 <office:automatic-styles><style:page-layout style:name="pm1"><style:page-layout-properties fo:page-width="21cm" fo:page-height="29.7cm" fo:margin-top="2cm" fo:margin-bottom="2cm" fo:margin-left="2cm" fo:margin-right="2cm"/></style:page-layout></office:automatic-styles>
 <office:master-styles><style:master-page style:name="Standard" style:page-layout-name="pm1"/></office:master-styles>
 <office:body><office:text><text:p>text<text:note text:id="n1" text:note-class="footnote"><text:note-citation>1</text:note-citation><text:note-body><text:p>footnote words</text:p></text:note-body></text:note></text:p></office:text></office:body>
</office:document>"#;

#[test]
fn a_double_click_on_a_footnote_adds_no_footer() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    // The footnote line sits just above the bottom margin.
    let (x, note) = (284 + 1134 + 300, 284 + 16838 - 1134 - 150);
    let (dir, mut worker, doc) = open(NOTE_FODT);
    double_click(&mut worker, &doc, x, note);
    poll_until(&mut worker, &doc, &Events::default(), SETTLE, |_| false);
    let xml = saved(&dir, &mut worker, &doc, "out.fodt");
    assert!(
        !xml.contains("<style:footer>"),
        "the footnote keeps its own double click"
    );
}

#[test]
fn a_margin_click_beside_no_line_selects_nothing() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (margin, body) = (284 + 500, 284 + 1134);
    let (_dir, mut worker, doc) = open(LINES_FODT);
    // Far below the three lines, still inside the body's height.
    click(&mut worker, &doc, margin, body + 6000);
    poll_until(&mut worker, &doc, &Events::default(), SETTLE, |_| false);
    assert_eq!(
        doc.selection_text(&mut worker).expect("the selection"),
        "",
        "no line is taken"
    );
}

#[test]
fn a_ctrl_double_click_in_the_margin_adds_no_header() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    // vcl KEY_MOD1.
    let (x, top, mod1) = (284 + 1134 + 500, 284 + 500, 0x2000);
    let (dir, mut worker, doc) = open(LINES_FODT);
    for (kind, count) in [(0, 1), (1, 1), (0, 2), (1, 2)] {
        let event = Mouse {
            kind,
            x,
            y: top,
            count,
            buttons: 1,
            modifiers: mod1,
        };
        worker.post_mouse(&doc, event).expect("the click posts");
    }
    poll_until(&mut worker, &doc, &Events::default(), SETTLE, |_| false);
    assert!(
        !saved(&dir, &mut worker, &doc, "out.fodt").contains("<style:header>"),
        "a modified click keeps Writer's meaning"
    );
}
/// A one-row, two-cell table with 2 cm margins.
const TABLE_FODT: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text">
 <office:automatic-styles><style:page-layout style:name="pm1"><style:page-layout-properties fo:page-width="21cm" fo:page-height="29.7cm" fo:margin-top="2cm" fo:margin-bottom="2cm" fo:margin-left="2cm" fo:margin-right="2cm"/></style:page-layout></office:automatic-styles>
 <office:master-styles><style:master-page style:name="Standard" style:page-layout-name="pm1"/></office:master-styles>
 <office:body><office:text><table:table table:name="T"><table:table-column table:number-columns-repeated="2"/><table:table-row><table:table-cell><text:p>left</text:p></table:table-cell><table:table-cell><text:p>right</text:p></table:table-cell></table:table-row></table:table><text:p>after</text:p></office:text></office:body>
</office:document>"#;

#[test]
fn a_margin_click_beside_a_table_row_stays_in_its_cell() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (margin, body) = (284 + 500, 284 + 1134);
    let (dir, mut worker, doc) = open(TABLE_FODT);
    click(&mut worker, &doc, margin, body + 140);
    poll_until(&mut worker, &doc, &Events::default(), SETTLE, |_| false);
    assert_eq!(
        doc.selection_text(&mut worker)
            .expect("the selection")
            .trim_end(),
        "left",
        "the cell's line"
    );
    worker.post_key(&doc, 0, 1286).expect("delete");
    poll_until(&mut worker, &doc, &Events::default(), SETTLE, |_| false);
    let xml = saved(&dir, &mut worker, &doc, "out.fodt");
    assert_eq!(
        xml.matches("<table:table-cell").count(),
        2,
        "both cells stay"
    );
    assert_eq!(
        paragraphs(&xml[xml.find("<office:body>").expect("a body")..]),
        ["", "right", "after"],
        "only the words go"
    );
}
/// A one-cell table whose cell holds `cell`, then a paragraph.
fn cell_fodt(cell: &str) -> String {
    TABLE_FODT.replace(
        "<table:table-column table:number-columns-repeated=\"2\"/><table:table-row><table:table-cell><text:p>left</text:p></table:table-cell><table:table-cell><text:p>right</text:p></table:table-cell>",
        &format!("<table:table-column/><table:table-row><table:table-cell>{cell}</table:table-cell>"),
    )
}

#[test]
fn an_empty_line_in_a_cell_goes_with_delete() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (margin, body) = (284 + 500, 284 + 1134);
    for (name, cell, line) in [
        ("first", "<text:p/><text:p>kept</text:p>", 0),
        ("last", "<text:p>kept</text:p><text:p/>", 1),
    ] {
        let (dir, mut worker, doc) = open(&cell_fodt(cell));
        click(&mut worker, &doc, margin, body + 140 + line * 276);
        poll_until(&mut worker, &doc, &Events::default(), SETTLE, |_| false);
        worker.post_key(&doc, 0, 1286).expect("delete");
        poll_until(&mut worker, &doc, &Events::default(), SETTLE, |_| false);
        let xml = saved(&dir, &mut worker, &doc, "out.fodt");
        assert_eq!(
            paragraphs(&xml[xml.find("<office:body>").expect("a body")..]),
            ["kept", "after"],
            "{name}"
        );
    }
}

/// Page one's style has a footer; page two's lacks one.
const TWO_STYLES_FODT: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text">
 <office:automatic-styles><style:page-layout style:name="pm1"><style:page-layout-properties fo:page-width="21cm" fo:page-height="29.7cm" fo:margin-top="2cm" fo:margin-bottom="2cm" fo:margin-left="2cm" fo:margin-right="2cm"/></style:page-layout><style:style style:name="P2" style:family="paragraph" style:master-page-name="Second"/></office:automatic-styles>
 <office:master-styles><style:master-page style:name="Standard" style:page-layout-name="pm1"><style:footer><text:p>Internal</text:p></style:footer></style:master-page><style:master-page style:name="Second" style:page-layout-name="pm1"/></office:master-styles>
 <office:body><office:text><text:p>one</text:p><text:p text:style-name="P2">two</text:p></office:text></office:body>
</office:document>"#;

/// The footer of master page `name` in saved `xml`.
fn footer_of<'a>(xml: &'a str, name: &str) -> &'a str {
    let page = &xml[xml
        .find(&format!("<style:master-page style:name=\"{name}\""))
        .expect("the page style")..];
    &page[..page.find("</style:master-page>").unwrap_or(page.len())]
}

#[test]
fn jump_to_footer_adds_one_only_to_the_cursors_page() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = open(TWO_STYLES_FODT);
    click(&mut worker, &doc, 284 + 1134 + 300, 284 + 1134 + 140);
    worker.post_key(&doc, 0, 0x2000 | 1029).expect("ctrl end");
    worker
        .run(&doc, "footer.page_of_count", &[])
        .expect("the fields go in");
    poll_until(&mut worker, &doc, &Events::default(), SETTLE, |_| false);
    let xml = saved(&dir, &mut worker, &doc, "out.fodt");
    let first = footer_of(&xml, "Standard");
    assert!(
        first.contains("Internal") && !first.contains("<text:page-number"),
        "page one's footer stays: {first}"
    );
    let second = footer_of(&xml, "Second");
    assert!(
        second.contains("<text:page-number"),
        "page two gets a footer with the field: {second}"
    );
    assert_eq!(
        paragraphs(&xml[xml.find("<office:body>").expect("a body")..]),
        ["one", "two"],
        "the body keeps no field"
    );
}

#[test]
fn page_of_count_refuses_a_footer_it_cannot_enter() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let locked = r#"<style:footer><text:section text:name="Locked" text:protected="true"><text:p>Internal</text:p></text:section></style:footer>"#;
    let (dir, mut worker, doc) = open(&TWO_STYLES_FODT.replace(
        "<style:footer><text:p>Internal</text:p></style:footer>",
        locked,
    ));
    click(&mut worker, &doc, 284 + 1134 + 300, 284 + 1134 + 140);
    let refused = worker
        .run(&doc, "footer.page_of_count", &[])
        .expect_err("the footer is locked");
    log::info!("refused: {refused}");
    poll_until(&mut worker, &doc, &Events::default(), SETTLE, |_| false);
    let xml = saved(&dir, &mut worker, &doc, "out.fodt");
    assert!(
        !xml.contains("<text:page-number"),
        "no field anywhere: {xml}"
    );
    assert_eq!(
        paragraphs(&xml[xml.find("<office:body>").expect("a body")..]),
        ["one", "two"],
        "the body is untouched"
    );
}

/// `body` loaded where only one undo step is kept.
fn open_one_undo(name: &str, body: &str) -> (tempfile::TempDir, Worker, Doc) {
    let install = install().expect("the pinned LOK build");
    let dir = tempfile::tempdir().expect("a temp dir");
    let profile = dir.path().join("profile");
    std::fs::create_dir_all(profile.join("user")).expect("the profile");
    std::fs::write(profile.join("user/registrymodifications.xcu"), r#"<?xml version="1.0" encoding="UTF-8"?>
<oor:items xmlns:oor="http://openoffice.org/2001/registry">
<item oor:path="/org.openoffice.Office.Common/Undo"><prop oor:name="Steps" oor:op="fuse"><value>1</value></prop></item>
</oor:items>"#).expect("the setting");
    let source = dir.path().join(name);
    std::fs::write(&source, body).expect("the source writes");
    let mut worker = Worker::spawn(&install, &profile).expect("the worker");
    let doc = worker
        .load(&crate::file_url(&source))
        .expect("the document loads");
    (dir, worker, doc)
}

#[test]
fn a_refused_locked_footer_keeps_the_users_undo() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let locked = r#"<style:footer><text:section text:name="Locked" text:protected="true"><text:p>Internal</text:p></text:section></style:footer>"#;
    let body = TWO_STYLES_FODT.replace(
        "<style:footer><text:p>Internal</text:p></style:footer>",
        locked,
    );
    let (dir, mut worker, doc) = open_one_undo("in.fodt", &body);
    click(&mut worker, &doc, 284 + 1134 + 300, 284 + 1134 + 140);
    worker.post_key(&doc, 'x' as u32, 535).expect("a typed x");
    let refused = worker
        .run(&doc, "footer.page_of_count", &[])
        .expect_err("the footer is locked");
    log::info!("refused: {refused}");
    worker
        .run(&doc, "edit.undo", &[])
        .expect("the x can still be undone");
    poll_until(&mut worker, &doc, &Events::default(), SETTLE, |_| false);
    let xml = saved(&dir, &mut worker, &doc, "out.fodt");
    assert_eq!(
        paragraphs(&xml[xml.find("<office:body>").expect("a body")..]),
        ["one", "two"],
        "the x is undone"
    );
}

#[test]
fn a_footer_whose_first_line_is_hidden_takes_no_fields_into_the_body() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let hidden = r#"<style:footer><text:p><text:hidden-paragraph text:condition="ooow:TRUE" text:is-hidden="true"/>Hidden</text:p><text:p>Shown</text:p></style:footer><style:master-page style:name="Unused" style:page-layout-name="pm1">"#;
    let body = TWO_STYLES_FODT
        .replace(
            "<style:footer><text:p>Internal</text:p></style:footer>",
            hidden,
        )
        .replace(
            r#"<style:master-page style:name="Second" style:page-layout-name="pm1"/>"#,
            "</style:master-page>",
        )
        .replace(
            r#"<text:p>one</text:p><text:p text:style-name="P2">two</text:p>"#,
            "<text:p>one</text:p>",
        )
        .replace(
            r#" office:version="1.3""#,
            r#" xmlns:ooow="http://openoffice.org/2004/writer" office:version="1.3""#,
        );
    let (dir, mut worker, doc) = open(&body);
    match worker.run(&doc, "footer.page_of_count", &[]) {
        Ok(()) => log::info!("the fields went in"),
        Err(refused) => log::info!("refused: {refused}"),
    }
    poll_until(&mut worker, &doc, &Events::default(), SETTLE, |_| false);
    let xml = saved(&dir, &mut worker, &doc, "out.fodt");
    assert_eq!(
        paragraphs(&xml[xml.find("<office:body>").expect("a body")..]),
        ["one"],
        "the body is untouched: {xml}"
    );
}

#[test]
fn a_refused_new_footer_keeps_the_users_redo() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    // Web layout has no footer frames.
    let (dir, mut worker, doc) = open_one_undo("in.html", "<html><body><p>one</p></body></html>");
    worker.post_key(&doc, 'x' as u32, 535).expect("a typed x");
    worker.run(&doc, "edit.undo", &[]).expect("the x goes");
    let refused = worker
        .run(&doc, "footer.page_of_count", &[])
        .expect_err("web layout shows no footer");
    log::info!("refused: {refused}");
    worker
        .run(&doc, "edit.redo", &[])
        .expect("the x comes back");
    poll_until(&mut worker, &doc, &Events::default(), SETTLE, |_| false);
    let out = dir.path().join("out.html");
    doc.save_as(&mut worker, &crate::file_url(&out), "html")
        .expect("saves html");
    let html = std::fs::read_to_string(&out).expect("the save reads");
    assert!(html.contains("xone"), "the redo survives: {html}");
}

/// Saved file after page two's footer count, `then` and `typed`.
fn page_two_after(then: &[&str], typed: bool) -> String {
    let (dir, mut worker, doc) = open(TWO_STYLES_FODT);
    click(&mut worker, &doc, 284 + 1134 + 300, 284 + 1134 + 140);
    worker.post_key(&doc, 0, 0x2000 | 1029).expect("ctrl end");
    worker
        .run(&doc, "footer.page_of_count", &[])
        .expect("the fields go in");
    for id in then {
        worker.run(&doc, id, &[]).expect("the step runs");
    }
    if typed {
        worker.post_key(&doc, 'x' as u32, 535).expect("a typed x");
    }
    poll_until(&mut worker, &doc, &Events::default(), SETTLE, |_| false);
    saved(&dir, &mut worker, &doc, "out.fodt")
}

#[test]
fn one_undo_takes_back_a_new_footer_and_its_fields() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let xml = page_two_after(&["edit.undo"], true);
    assert!(
        !footer_of(&xml, "Second").contains("<style:footer"),
        "the new footer goes: {xml}"
    );
    assert!(
        footer_of(&xml, "Standard").contains("Internal"),
        "page one's footer stays"
    );
    assert_eq!(
        paragraphs(&xml[xml.find("<office:body>").expect("a body")..]),
        ["one", "twox"],
        "typing goes back to the body"
    );
}

#[test]
fn one_redo_brings_the_footer_and_its_fields_back() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let xml = page_two_after(&["edit.undo", "edit.redo"], false);
    let second = footer_of(&xml, "Second");
    assert!(
        second.contains("<text:page-number") && second.contains("<text:page-count"),
        "both fields: {second}"
    );
}

#[test]
fn one_undo_in_an_existing_footer_takes_back_only_the_fields() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = open(TWO_STYLES_FODT);
    click(&mut worker, &doc, 284 + 1134 + 300, 284 + 1134 + 140);
    worker
        .run(&doc, "footer.page_of_count", &[])
        .expect("the fields go in");
    worker.run(&doc, "edit.undo", &[]).expect("one undo");
    poll_until(&mut worker, &doc, &Events::default(), SETTLE, |_| false);
    let xml = saved(&dir, &mut worker, &doc, "out.fodt");
    let first = footer_of(&xml, "Standard");
    assert!(
        first.contains("Internal") && !first.contains("<text:page-number"),
        "the old footer, no field: {first}"
    );
}

/// GitHub #290: a different first page has its own parts.
#[test]
fn a_new_header_or_footer_opens_on_the_cursors_own_page() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    for (jump, new, there) in [
        ("header.go", "header", "footer"),
        ("footer.go", "footer", "header"),
    ] {
        let parts = format!(
            "<style:{there}><text:p>Rest</text:p></style:{there}>\
             <style:{there}-first><text:p>First</text:p></style:{there}-first>"
        );
        let body = TWO_STYLES_FODT
            .replace(
                "<style:footer><text:p>Internal</text:p></style:footer>",
                &parts,
            )
            .replace(
                "style:master-page-name=\"Second\"/>",
                "><style:paragraph-properties fo:break-before=\"page\"/></style:style>",
            );
        assert!(body.contains("break-before") && body.contains("-first>"));
        let (dir, mut worker, doc) = open(&body);
        worker.post_key(&doc, 0, 0x2000 | 1028).expect("ctrl home");
        worker.run(&doc, jump, &[]).expect("it opens and enters");
        for ch in "Mine".chars() {
            worker.post_key(&doc, ch as u32, 0).expect("type");
        }
        let xml = saved(&dir, &mut worker, &doc, "out.fodt");
        let part = |tag: &str| {
            let (_, rest) = xml
                .split_once(&format!("<style:{tag}>"))
                .unwrap_or_default();
            rest.split(&format!("</style:{tag}>"))
                .next()
                .unwrap_or_default()
        };
        let first = part(&format!("{new}-first"));
        assert!(first.contains("Mine"), "{jump}: {xml}");
        assert!(!part(new).contains("Mine"), "{jump}: the other pages");
        assert_eq!(
            paragraphs(&xml[xml.find("<office:body>").expect("a body")..]),
            ["one", "two"],
            "{jump}: the body"
        );
    }
}

/// Web layout has neither; the refusal changes nothing.
#[test]
fn a_part_with_no_place_is_refused_and_leaves_the_redo() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    for jump in ["header.go", "footer.go"] {
        let (dir, mut worker, doc) =
            open_one_undo("in.html", "<html><body><p>one</p></body></html>");
        worker.post_key(&doc, 'x' as u32, 535).expect("a typed x");
        worker.run(&doc, "edit.undo", &[]).expect("the x goes");
        let refused = worker.run(&doc, jump, &[]).expect_err("no place for it");
        assert!(crate::is_nothing(&refused), "{jump}: {refused}");
        worker
            .run(&doc, "edit.redo", &[])
            .expect("the x comes back");
        poll_until(&mut worker, &doc, &Events::default(), SETTLE, |_| false);
        let out = dir.path().join("out.html");
        doc.save_as(&mut worker, &crate::file_url(&out), "html")
            .expect("saves html");
        let html = std::fs::read_to_string(&out).expect("the save reads");
        assert!(html.contains("xone"), "{jump}: {html}");
    }
}

/// GitHub #290: a selection stays only when nothing is entered.
#[test]
fn a_selection_in_the_body_does_not_keep_a_jump_out() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let part = |tag: &str, open: &str, close: &str| {
        format!("<style:{tag}>{open}<text:p>Kept</text:p>{close}</style:{tag}>")
    };
    let guard = "<text:section text:name=\"S\" text:protected=\"true\">";
    for (jump, tag) in [("header.go", "header"), ("footer.go", "footer")] {
        for (parts, enters) in [
            (String::new(), true),
            (part(tag, "", ""), true),
            (part(tag, guard, "</text:section>"), false),
        ] {
            let old = "<style:footer><text:p>Internal</text:p></style:footer>";
            let (dir, mut worker, doc) = open(&TWO_STYLES_FODT.replace(old, &parts));
            worker.post_key(&doc, 0, 0x2000 | 1028).expect("ctrl home");
            // Shift with End selects the paragraph.
            worker.post_key(&doc, 0, 1029 | 0x1000).expect("shift end");
            poll_until(&mut worker, &doc, &Events::default(), SETTLE, |_| false);
            let picked = doc.selection_text(&mut worker).expect("the selection");
            assert_eq!(picked.trim(), "one");
            let jumped = worker.run(&doc, jump, &[]);
            assert_eq!(jumped.is_ok(), enters, "{jump}: {parts}");
            if !enters {
                let left = doc.selection_text(&mut worker).expect("the selection");
                assert_eq!(left, picked, "{jump} leaves the selection");
                continue;
            }
            worker.post_key(&doc, 'x' as u32, 535).expect("a typed x");
            let xml = saved(&dir, &mut worker, &doc, "out.fodt");
            let (_, rest) = xml.split_once(&format!("<style:{tag}>")).expect("the part");
            let (inside, _) = rest
                .split_once(&format!("</style:{tag}>"))
                .expect("its end");
            assert!(inside.contains(">x"), "{jump}: {inside}");
            assert_eq!(
                paragraphs(&xml[xml.find("<office:body>").expect("a body")..]),
                ["one", "two"],
                "{jump}: the body"
            );
        }
    }
}

/// GitHub #290: find all's matches, or cells, stay selected too.
#[test]
fn a_refused_jump_keeps_every_selection() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let cell = |text: &str| format!("<table:table-cell><text:p>{text}</text:p></table:table-cell>");
    let row = |a: &str, b: &str| {
        let (a, b) = (cell(a), cell(b));
        format!("<table:table-row>{a}{b}</table:table-row>")
    };
    let columns = "<table:table-column table:number-columns-repeated=\"2\"/>";
    let rows = row("pick", "no") + &row("pick", "nor");
    let table = format!("<table:table table:name=\"T\">{columns}{rows}</table:table>");
    let words = "<text:p>pick one, pick two</text:p>";
    let all = ["pick", "false", "1", "256", "0", "1"];
    let guard = "<text:section text:name=\"S\" text:protected=\"true\">";
    for (jump, tag) in [("header.go", "header"), ("footer.go", "footer")] {
        for (open_tag, close_tag, enters) in [("", "", true), (guard, "</text:section>", false)] {
            for (body, cells) in [(words, false), (table.as_str(), true)] {
                let part = format!(
                    "<style:{tag}>{open_tag}<text:p>Kept</text:p>{close_tag}</style:{tag}>"
                );
                let fodt = TWO_STYLES_FODT
                    .replace("xmlns:text=", "xmlns:table=\"urn:oasis:names:tc:opendocument:xmlns:table:1.0\" xmlns:text=")
                    .replace("<style:footer><text:p>Internal</text:p></style:footer>", &part)
                    .replace("<text:p>one</text:p>", body);
                let (_dir, mut worker, doc) = open(&fodt);
                worker.post_key(&doc, 0, 0x2000 | 1028).expect("ctrl home");
                if cells {
                    // Shift with Down selects the cells of two rows.
                    worker.post_key(&doc, 0, 1024 | 0x1000).expect("shift down");
                } else {
                    worker.run(&doc, "find.run", &all).expect("finds all");
                }
                poll_until(&mut worker, &doc, &Events::default(), SETTLE, |_| false);
                let picked = doc.selection_text(&mut worker).expect("the selection");
                assert_eq!(picked.matches("pick").count(), 2, "{picked}");
                let jumped = worker.run(&doc, jump, &[]);
                assert_eq!(jumped.is_ok(), enters, "{jump}, cells {cells}");
                if !enters {
                    let left = doc.selection_text(&mut worker).expect("the selection");
                    assert_eq!(left, picked, "{jump}, cells {cells}: all stay");
                }
            }
        }
    }
}

/// GitHub #290: a rectangle over two lines stays one.
#[test]
fn a_refused_jump_keeps_a_rectangle() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let lines = "<text:p>pick one</text:p><text:p>pick two</text:p>";
    let guard = "<text:section text:name=\"S\" text:protected=\"true\">";
    for (jump, tag) in [("header.go", "header"), ("footer.go", "footer")] {
        for (open_tag, close_tag, enters) in [("", "", true), (guard, "</text:section>", false)] {
            let part =
                format!("<style:{tag}>{open_tag}<text:p>Kept</text:p>{close_tag}</style:{tag}>");
            let fodt = TWO_STYLES_FODT
                .replace(
                    "<style:footer><text:p>Internal</text:p></style:footer>",
                    &part,
                )
                .replace("<text:p>one</text:p>", lines);
            let (_dir, mut worker, doc) = open(&fodt);
            worker.post_key(&doc, 0, 0x2000 | 1028).expect("ctrl home");
            let start = poll_until(&mut worker, &doc, &Events::default(), SETTLE, |_| false);
            let (x, y, _, h) = start.cursor.expect("the caret");
            // Alt drags a rectangle over both lines.
            for (kind, dx, dy) in [(0, 0, 0), (2, 200, h), (2, 400, h), (1, 400, h)] {
                let event = Mouse {
                    kind,
                    x: x + dx,
                    y: y + h / 2 + dy,
                    count: 1,
                    buttons: 1,
                    modifiers: 0x4000,
                };
                worker.post_mouse(&doc, event).expect("the drag posts");
            }
            poll_until(&mut worker, &doc, &start, SETTLE, |_| false);
            let picked = doc.selection_text(&mut worker).expect("the selection");
            let rows: Vec<&str> = picked.lines().collect();
            assert!(rows.len() == 2 && rows[0] == rows[1], "{picked:?}");
            let jumped = worker.run(&doc, jump, &[]);
            assert_eq!(jumped.is_ok(), enters, "{jump}");
            if !enters {
                let left = doc.selection_text(&mut worker).expect("the selection");
                assert_eq!(left, picked, "{jump}: still a rectangle");
            }
        }
    }
}
