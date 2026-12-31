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

/// Loads a workbook with this `fileSharing`; a stuck load fails.
fn shared(install: &std::path::Path, sharing: &str) -> (tempfile::TempDir, Worker, Doc) {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut worker = Worker::spawn(install, &dir.path().join("profile")).expect("the worker");
    let source = dir.path().join("shared.xlsx");
    std::fs::write(&source, super::widths::workbook(sharing)).expect("writes the workbook");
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
    (dir, worker, doc.expect("loads"))
}

#[test]
fn a_workbook_that_recommends_read_only_opens_to_edit() {
    let Some(install) = install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let hint = r#"<fileSharing readOnlyRecommended="1"/>"#;
    let (dir, mut worker, doc) = shared(&install, hint);
    worker.run(&doc, "cell.goto", &["D4"]).expect("a free cell");
    worker
        .run(&doc, "cell.enter", &["typed"])
        .expect("it takes an edit");
    let text = sheets(&dir, &mut worker, &doc);
    assert!(text.contains("typed"), "the edit is saved");
}

#[test]
fn a_workbook_with_a_password_to_modify_opens_read_only() {
    let Some(install) = install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let lock = r#"<fileSharing userName="u" algorithmName="SHA-512" hashValue="AAAA" saltValue="AAAA" spinCount="1000"/>"#;
    let (dir, mut worker, doc) = shared(&install, lock);
    worker.run(&doc, "cell.goto", &["D4"]).expect("a free cell");
    worker
        .run(&doc, "cell.enter", &["typed"])
        .expect_err("it takes no edit");
    let text = sheets(&dir, &mut worker, &doc);
    assert!(!text.contains("typed"), "nothing changed");
}
