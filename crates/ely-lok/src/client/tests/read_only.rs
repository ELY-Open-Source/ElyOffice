//! R23.8a: a read-only view refuses typing until released.

use super::input::{open, paragraphs, saved};
use super::*;

/// The kernel's Delete key code.
const DELETE: i32 = 1286;

#[test]
fn a_read_only_view_takes_no_keys_until_released() {
    if install().is_none() {
        eprintln!("SKIP: no pinned LOK build");
        return;
    }
    let (dir, mut worker, doc) = open(FODT);
    click(&mut worker, &doc, 150, 150);
    doc.set_read_only(&mut worker, true).expect("read-only on");
    worker.post_key(&doc, 'a' as u32, 512).expect("a posts");
    worker.post_key(&doc, 0, DELETE).expect("delete posts");
    let locked = paragraphs(&saved(&dir, &mut worker, &doc, "locked.fodt"));
    assert_eq!(locked, ["Hello 世界"], "typing and deleting are refused");
    doc.set_read_only(&mut worker, false)
        .expect("read-only off");
    worker.post_key(&doc, 'b' as u32, 512).expect("b posts");
    let open_again = paragraphs(&saved(&dir, &mut worker, &doc, "open.fodt"));
    assert_eq!(open_again, ["bHello 世界"], "typing lands again");
}

/// The workbook as flat XML.
fn sheets(dir: &tempfile::TempDir, worker: &mut Worker, doc: &Doc) -> String {
    let out = dir.path().join("out.fods");
    doc.save_as(worker, &crate::file_url(&out), "fods")
        .expect("saves");
    std::fs::read_to_string(&out).expect("the save reads")
}

/// Loads a file of these bytes; a stuck load fails.
fn loaded(name: &str, bytes: &[u8]) -> Option<(tempfile::TempDir, Worker, Doc)> {
    let Some(install) = install() else {
        eprintln!("SKIP: no pinned LOK build");
        return None;
    };
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut worker = Worker::spawn(&install, &dir.path().join("profile")).expect("the worker");
    let source = dir.path().join(name);
    std::fs::write(&source, bytes).expect("writes the file");
    let stopper = worker.stopper();
    let (done, wait) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let doc = worker.load(&crate::file_url(&source));
        done.send((worker, doc)).expect("the test waits");
    });
    let Ok((worker, doc)) = wait.recv_timeout(HANG) else {
        stopper.stop().expect("the stop lands");
        panic!("the load never returned");
    };
    Some((dir, worker, doc.expect("loads")))
}

#[test]
fn a_workbook_that_recommends_read_only_opens_to_edit() {
    let hint = r#"<fileSharing readOnlyRecommended="1"/>"#;
    let Some((dir, mut worker, doc)) = loaded("shared.xlsx", &super::widths::workbook(hint)) else {
        return;
    };
    worker.run(&doc, "cell.goto", &["D4"]).expect("a free cell");
    worker
        .run(&doc, "cell.enter", &["typed"])
        .expect("it takes an edit");
    let text = sheets(&dir, &mut worker, &doc);
    assert!(text.contains("typed"), "the edit is saved");
}

#[test]
fn a_workbook_with_a_password_to_modify_opens_read_only() {
    let lock = r#"<fileSharing userName="u" algorithmName="SHA-512" hashValue="AAAA" saltValue="AAAA" spinCount="1000"/>"#;
    let Some((dir, mut worker, doc)) = loaded("shared.xlsx", &super::widths::workbook(lock)) else {
        return;
    };
    worker.run(&doc, "cell.goto", &["D4"]).expect("a free cell");
    worker
        .run(&doc, "cell.enter", &["typed"])
        .expect_err("it takes no edit");
    let text = sheets(&dir, &mut worker, &doc);
    assert!(!text.contains("typed"), "nothing changed");
}

/// A text whose embedded font allows no editing.
fn restricted() -> Vec<u8> {
    let font = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/office/alias.ttf");
    let mut font = std::fs::read(font).expect("the font");
    let table = font
        .windows(4)
        .position(|tag| tag == b"OS/2")
        .expect("an OS/2 table");
    let at = font[table + 8..table + 12].try_into().expect("four bytes");
    let rights = u32::from_be_bytes(at) as usize + 8;
    // Preview and print alone.
    font[rights..rights + 2].copy_from_slice(&4u16.to_be_bytes());
    let names = r#"xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" xmlns:xlink="http://www.w3.org/1999/xlink" xmlns:loext="urn:org:documentfoundation:names:experimental:office:xmlns:loext:1.0" office:version="1.3""#;
    let odt = "application/vnd.oasis.opendocument.text";
    let content = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><office:document-content {names}><office:font-face-decls><style:font-face style:name="F" svg:font-family="'Ely Alias Sans'"><svg:font-face-src><svg:font-face-uri xlink:href="Fonts/f.ttf" xlink:type="simple"><svg:font-face-format svg:string="truetype"/></svg:font-face-uri></svg:font-face-src></style:font-face></office:font-face-decls><office:automatic-styles><style:style style:name="P" style:family="paragraph"><style:text-properties style:font-name="F"/></style:style></office:automatic-styles><office:body><office:text><text:p text:style-name="P">Hello</text:p></office:text></office:body></office:document-content>"#
    );
    let manifest = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><manifest:manifest xmlns:manifest="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0" manifest:version="1.3"><manifest:file-entry manifest:full-path="/" manifest:version="1.3" manifest:media-type="{odt}"/><manifest:file-entry manifest:full-path="content.xml" manifest:media-type="text/xml"/><manifest:file-entry manifest:full-path="Fonts/f.ttf" manifest:media-type="application/x-font-ttf"/></manifest:manifest>"#
    );
    super::zip::stored(&[
        ("mimetype".into(), odt.into()),
        ("content.xml".into(), content.into_bytes()),
        ("Fonts/f.ttf".into(), font),
        ("META-INF/manifest.xml".into(), manifest.into_bytes()),
    ])
}

#[test]
fn a_font_that_allows_no_editing_leaves_its_text_to_edit() {
    let Some((dir, mut worker, doc)) = loaded("font.odt", &restricted()) else {
        return;
    };
    click(&mut worker, &doc, 150, 150);
    worker.post_key(&doc, 'b' as u32, 512).expect("b posts");
    let text = paragraphs(&saved(&dir, &mut worker, &doc, "out.fodt"));
    assert!(
        text[0].contains('b') && text[0].len() == 6,
        "typing lands: {text:?}"
    );
}
