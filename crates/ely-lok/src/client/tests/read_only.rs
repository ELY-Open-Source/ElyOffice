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

/// Opens a text embedding a font, types, and saves it.
fn typed(name: &str) -> Option<bool> {
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/office")
        .join(name);
    let bytes = std::fs::read(fixture).expect("the fixture");
    let (dir, mut worker, doc) = loaded(name, &bytes)?;
    click(&mut worker, &doc, 150, 150);
    worker.post_key(&doc, 'b' as u32, 512).expect("b posts");
    let text = paragraphs(&saved(&dir, &mut worker, &doc, "out.fodt"));
    assert!(
        text[0].contains('b') && text[0].len() == 6,
        "typing lands: {text:?}"
    );
    Some(doc.dropped_font())
}

#[test]
fn a_font_that_bars_editing_is_dropped_and_told() {
    for name in ["font-restricted.odt", "font-restricted.docx"] {
        let Some(dropped) = typed(name) else {
            return;
        };
        assert!(dropped, "{name}: the load tells of the font it dropped");
    }
    assert_eq!(typed("font-free.odt"), Some(false), "a free font stays");
}
