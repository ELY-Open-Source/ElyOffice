//! §7: Word's structures come back as Word reads them.

use std::path::Path;

use super::independent::read_with;
use super::*;

/// Saves Word's `fixture`, then Ely's output; reads both as `case`.
fn saved_twice(fixture: &str, case: &str) {
    let Some(install) = install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut worker = Worker::spawn(&install, &dir.path().join("profile")).expect("the worker");
    let mut source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/office")
        .join(fixture);
    for name in ["first.docx", "again.docx"] {
        let doc = worker.load(&crate::file_url(&source)).expect("loads");
        let out = dir.path().join(name);
        doc.save_as(&mut worker, &crate::file_url(&out), "docx")
            .expect("saves");
        worker.close_doc(doc).expect("closes");
        read_with("ooxml_word.py", &out, case);
        source = out;
    }
}

#[test]
fn equation_minus_signs_save_as_math() {
    saved_twice("equation.docx", "equation");
}

#[test]
fn word_formulas_save_as_word_formulas() {
    saved_twice("formulas.docx", "formulas");
}

#[test]
fn a_formula_from_word_is_edited_in_its_place() {
    let Some(install) = install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut worker = Worker::spawn(&install, &dir.path().join("profile")).expect("the worker");
    let source =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/office/formulas.docx");
    let doc = worker.load(&crate::file_url(&source)).expect("loads");
    let formula = |worker: &mut Worker| {
        let json = worker.values(&doc, ".uno:Formula").expect("it reads");
        crate::review::formula(&json).expect("it parses")
    };
    // Along the first line, from its caret to its formula.
    let start = poll_until(&mut worker, &doc, &Events::default(), HANG, |seen| {
        seen.cursor.is_some()
    });
    let (left, top, _, height) = start.cursor.expect("the caret on the first line");
    let mut seen = start;
    for x in (left..left + 4000).step_by(100) {
        for kind in [0, 1] {
            let click = Mouse {
                kind,
                x,
                y: top + height / 2,
                count: 1,
                buttons: 1,
                modifiers: 0,
            };
            worker.post_mouse(&doc, click).expect("the click posts");
        }
        let before = Events {
            cursor: None,
            ..seen
        };
        seen = poll_until(&mut worker, &doc, &before, HANG, |seen| {
            seen.formula || seen.cursor.is_some()
        });
        if seen.formula {
            break;
        }
    }
    assert!(seen.formula, "a click selects Word's formula");
    let was = formula(&mut worker).expect("its text");
    assert!(was.contains("over"), "{was}");
    worker
        .run(&doc, "formula.insert", &["c over d"])
        .expect("the edit goes in");
    let out = dir.path().join("out.docx");
    doc.save_as(&mut worker, &crate::file_url(&out), "docx")
        .expect("saves");
    read_with("ooxml_word.py", &out, "formula-edited");
}

#[test]
fn an_edited_formula_saves_as_word_s_own() {
    let Some(install) = install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut worker = Worker::spawn(&install, &dir.path().join("profile")).expect("the worker");
    let source = dir.path().join("note.fodt");
    std::fs::write(&source, FODT).expect("writes");
    let doc = worker.load(&crate::file_url(&source)).expect("loads");
    // The second replaces the first, still selected.
    for formula in ["a over b", "c over d"] {
        worker
            .run(&doc, "formula.insert", &[formula])
            .expect("the formula goes in");
    }
    let out = dir.path().join("out.docx");
    doc.save_as(&mut worker, &crate::file_url(&out), "docx")
        .expect("saves");
    read_with("ooxml_word.py", &out, "one-formula");
}

#[test]
fn word_punctuation_compression_is_kept() {
    saved_twice("compress.docx", "compress");
}

#[test]
fn titled_toc_field_ends_in_its_own_paragraph() {
    saved_twice("toc.docx", "toc-end");
}

#[test]
fn an_untitled_toc_ends_in_the_paragraph_after_it() {
    saved_twice("toc-untitled.docx", "toc-alone");
    saved_twice("toc-bare.docx", "toc-alone");
}

#[test]
fn a_writer_toc_keeps_the_text_after_it() {
    saved_twice("toc-native.fodt", "toc-native");
}

#[test]
fn text_after_a_toc_field_end_stays_outside_the_field() {
    saved_twice("toc-tail.docx", "toc-tail");
    saved_twice("toc-tail-untitled.docx", "toc-tail");
    saved_twice("toc-tail-entry.docx", "toc-tail");
    saved_twice("toc-tail-entry-untitled.docx", "toc-tail");
}

#[test]
fn a_text_box_after_a_toc_field_end_stays_outside_the_field() {
    saved_twice("toc-shape.docx", "toc-shape");
    saved_twice("toc-shape-untitled.docx", "toc-shape");
}

#[test]
fn an_inline_content_control_keeps_the_toc_end_alone() {
    saved_twice("toc-inline.docx", "toc-end");
}

/// Whether the kernel has reported the document modified.
pub(super) fn modified(seen: &Events) -> bool {
    seen.states
        .iter()
        .any(|(name, state)| name == ".uno:ModifiedStatus" && state == "true")
}

#[test]
fn a_docx_with_page_references_opens_unmodified() {
    let Some(install) = install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut worker = Worker::spawn(&install, &dir.path().join("profile")).expect("the worker");
    let source =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/office/redline.docx");
    let doc = worker.load(&crate::file_url(&source)).expect("loads");
    // A late mark fails too, however loaded the machine.
    let loaded = poll_until(&mut worker, &doc, &Events::default(), HANG, modified);
    assert!(!modified(&loaded), "the load marked it modified");
    doc.paint_tile(&mut worker, (0, 0, 3840, 3840), (256, 256))
        .expect("the page paints");
    let painted = poll_until(&mut worker, &doc, &loaded, HANG, modified);
    assert!(!modified(&painted), "the first paint marked it modified");
}

#[test]
fn a_change_without_a_date_stays_apart_from_a_real_1970_one() {
    let Some(install) = install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let document = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body><w:p><w:ins w:id="1" w:author="A"><w:r><w:t>undated</w:t></w:r></w:ins><w:ins w:id="2" w:author="B" w:date="2026-03-04T09:30:00Z"><w:r><w:t> dated</w:t></w:r></w:ins><w:ins w:id="3" w:author="C" w:date="1970-01-01T00:00:00Z"><w:r><w:t> epoch</w:t></w:r></w:ins><w:ins w:id="4" w:author="D" w:date="1970-01-01T08:00:00Z"><w:r><w:t> morning</w:t></w:r></w:ins></w:p></w:body></w:document>"#;
    let types = r#"<?xml version="1.0" encoding="UTF-8"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>"#;
    let rels = r#"<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#;
    let parts = [
        ("[Content_Types].xml", types),
        ("_rels/.rels", rels),
        ("word/document.xml", document),
    ];
    let entries: Vec<(String, Vec<u8>)> = parts
        .iter()
        .map(|(name, body)| (name.to_string(), body.as_bytes().to_vec()))
        .collect();
    let dir = tempfile::tempdir().expect("a temp dir");
    let path = dir.path().join("changes.docx");
    std::fs::write(&path, super::zip::stored(&entries)).expect("the docx writes");
    let mut worker = Worker::spawn(&install, &dir.path().join("profile")).expect("the worker");
    let doc = worker
        .load(&crate::file_url(&path))
        .expect("the docx loads");
    let times = |worker: &mut Worker, doc: &Doc| -> Vec<(String, String)> {
        let json = worker
            .values(doc, ".uno:AcceptTrackedChanges")
            .expect("the changes");
        crate::review::changes(&json)
            .expect("parses")
            .into_iter()
            .map(|change| (change.author, change.at))
            .collect()
    };
    // Only A shows "Time unknown" in ElyDoc.
    let expected: Vec<(String, String)> = [
        ("A", ""),
        ("B", "2026-03-04T09:30:00"),
        ("C", "1970-01-01"),
        ("D", "1970-01-01T08:00:00"),
    ]
    .map(|(who, at)| (who.into(), at.into()))
    .into();
    assert_eq!(times(&mut worker, &doc), expected, "as loaded");
    let again = dir.path().join("again.docx");
    doc.save_as(&mut worker, &crate::file_url(&again), "docx")
        .expect("saves docx");
    let reloaded = worker
        .load(&crate::file_url(&again))
        .expect("the saved docx loads");
    assert_eq!(times(&mut worker, &reloaded), expected, "after a docx save");
    let odt = dir.path().join("again.odt");
    reloaded
        .save_as(&mut worker, &crate::file_url(&odt), "odt")
        .expect("saves odt");
    let from_odt = worker
        .load(&crate::file_url(&odt))
        .expect("the saved odt loads");
    assert_eq!(times(&mut worker, &from_odt), expected, "after an odt save");
}

#[test]
fn an_odf_save_without_personal_info_keeps_every_time_unknown() {
    let Some(install) = install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let change = |id: &str, at: &str| {
        format!(
            r#"<text:changed-region xml:id="{id}" text:id="{id}"><text:insertion><office:change-info><dc:creator>A</dc:creator><dc:date>{at}</dc:date></office:change-info></text:insertion></text:changed-region>"#
        )
    };
    let fodt = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:dc="http://purl.org/dc/elements/1.1/" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text"><office:body><office:text><text:tracked-changes>{}{}</text:tracked-changes><text:p><text:change-start text:change-id="ct1"/>one<text:change-end text:change-id="ct1"/> <text:change-start text:change-id="ct2"/>two<text:change-end text:change-id="ct2"/></text:p></office:text></office:body></office:document>"#,
        change("ct1", "2026-03-04T09:30:00"),
        change("ct2", "1970-01-01T08:00:00"),
    );
    let dir = tempfile::tempdir().expect("a temp dir");
    let profile = dir.path().join("profile");
    std::fs::create_dir_all(profile.join("user")).expect("the profile");
    std::fs::write(profile.join("user/registrymodifications.xcu"), r#"<?xml version="1.0" encoding="UTF-8"?>
<oor:items xmlns:oor="http://openoffice.org/2001/registry">
<item oor:path="/org.openoffice.Office.Common/Security/Scripting"><prop oor:name="RemovePersonalInfoOnSaving" oor:op="fuse"><value>true</value></prop></item>
</oor:items>"#).expect("the setting");
    let path = dir.path().join("changes.fodt");
    std::fs::write(&path, fodt).expect("the fodt writes");
    let mut worker = Worker::spawn(&install, &profile).expect("the worker");
    let doc = worker
        .load(&crate::file_url(&path))
        .expect("the fodt loads");
    let odt = dir.path().join("again.odt");
    doc.save_as(&mut worker, &crate::file_url(&odt), "odt")
        .expect("saves odt");
    let from_odt = worker
        .load(&crate::file_url(&odt))
        .expect("the saved odt loads");
    let json = worker
        .values(&from_odt, ".uno:AcceptTrackedChanges")
        .expect("the changes");
    let times: Vec<String> = crate::review::changes(&json)
        .expect("parses")
        .into_iter()
        .map(|change| change.at)
        .collect();
    assert_eq!(times, ["", ""], "removed times read back as unknown");
}

#[test]
fn an_odf_change_at_any_written_time_keeps_it() {
    let Some(install) = install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let change = |id: &str, at: &str| {
        format!(
            r#"<text:changed-region xml:id="{id}" text:id="{id}"><text:insertion><office:change-info><dc:creator>A</dc:creator><dc:date>{at}</dc:date></office:change-info></text:insertion></text:changed-region>"#
        )
    };
    let fodt = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:dc="http://purl.org/dc/elements/1.1/" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text"><office:body><office:text><text:tracked-changes>{}{}</text:tracked-changes><text:p><text:change-start text:change-id="ct1"/>one<text:change-end text:change-id="ct1"/> <text:change-start text:change-id="ct2"/>two<text:change-end text:change-id="ct2"/></text:p></office:text></office:body></office:document>"#,
        change("ct1", "1970-01-01T00:00:00.000000001"),
        change("ct2", "1970-01-01T00:00:00"),
    );
    let dir = tempfile::tempdir().expect("a temp dir");
    let path = dir.path().join("changes.fodt");
    std::fs::write(&path, fodt).expect("the fodt writes");
    let mut worker = Worker::spawn(&install, &dir.path().join("profile")).expect("the worker");
    let doc = worker
        .load(&crate::file_url(&path))
        .expect("the fodt loads");
    let json = worker
        .values(&doc, ".uno:AcceptTrackedChanges")
        .expect("the changes");
    let times: Vec<String> = crate::review::changes(&json)
        .expect("parses")
        .into_iter()
        .map(|change| change.at)
        .collect();
    assert_eq!(
        times,
        ["1970-01-01T00:00:00,000000001", "1970-01-01"],
        "both written times stay times"
    );
}
