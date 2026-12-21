//! Word's line height for CJK fonts (GitHub #265).

use super::*;

const MOD1: i32 = 0x2000;
const HOME: i32 = 1028;
const DOWN: i32 = 1024;

/// The line pitch of each three-paragraph group, in twips.
fn pitches(worker: &mut Worker, doc: &Doc) -> Vec<i32> {
    let mut seen = Events::default();
    let mut tops = Vec::new();
    for keys in [vec![MOD1 | HOME]].into_iter().chain(vec![vec![DOWN]; 8]) {
        for key in keys {
            worker.post_key(doc, 0, key).expect("a key");
        }
        let last = tops.last().copied();
        let moved = |seen: &Events| seen.cursor.is_some_and(|at| Some(at.1) != last);
        seen = poll_until(worker, doc, &seen, HANG, moved);
        assert!(moved(&seen), "the cursor stays on line {}", tops.len());
        tops.push(seen.cursor.expect("a cursor").1);
    }
    tops.chunks(3).map(|top| (top[2] - top[0]) / 2).collect()
}

#[test]
fn a_cjk_font_s_line_is_as_high_as_words() {
    let Some(install) = install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut worker = Worker::spawn(&install, &dir.path().join("profile")).expect("the worker");
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/office/line-height.docx");
    let doc = worker.load(&crate::file_url(&fixture)).expect("loads");
    let seen = pitches(&mut worker, &doc);
    // 1.3 times the font's 1.437 em at 20 pt.
    assert!((seen[0] - 747).abs() <= 3, "Noto Serif SC: {seen:?}");
    // SimSun is one em; Times beside it adds nothing.
    if cfg!(windows) {
        assert!((seen[1] - 520).abs() <= 3, "SimSun: {seen:?}");
        assert!((seen[2] - 520).abs() <= 3, "SimSun with Times: {seen:?}");
    }
}
