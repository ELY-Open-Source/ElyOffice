//! The formula bar's draft gives the kernel's hints (R27.102, #176).

use super::input::FODS;
use super::*;
use crate::sheet;

const SETTLE: std::time::Duration = std::time::Duration::from_secs(3);

/// The last modified state reported in `seen`.
fn modified(seen: &Events) -> Option<&str> {
    seen.states
        .iter()
        .rev()
        .find(|(name, _)| name == ".uno:ModifiedStatus")
        .map(|(_, value)| value.as_str())
}

#[test]
fn a_formula_bar_draft_offers_functions_and_usage_and_enters_nothing() {
    let Some(install) = install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut worker = Worker::spawn(&install, &dir.path().join("profile")).expect("the worker");
    let source = dir.path().join("in.fods");
    write(&source, FODS);
    let doc = worker
        .load(&crate::file_url(&source))
        .expect("the sheet loads");
    let seen = poll_until(&mut worker, &doc, &Events::default(), HANG, |seen| {
        seen.cell.cursor.is_some()
    });
    worker
        .run(&doc, "cell.goto", &["D9"])
        .expect("an empty cell");
    worker
        .run(&doc, "cell.draft", &["=SU", "3"])
        .expect("the draft");
    let offered = poll_until(&mut worker, &doc, &seen, HANG, |seen| {
        seen.cell.functions.iter().any(|f| f.name == "SUMIF")
    });
    assert!(
        offered.cell.functions.iter().any(|f| f.name == "SUM"),
        "the word before the caret is completed"
    );
    // The caret inside the call: its argument, not the list.
    worker
        .run(&doc, "cell.draft", &["=SUMIF(A1,)", "10"])
        .expect("the draft");
    let usage = poll_until(&mut worker, &doc, &offered, HANG, |seen| {
        seen.cell.usage.contains('►')
    });
    assert!(
        usage.cell.usage.contains("► Criteria"),
        "{}",
        usage.cell.usage
    );
    assert!(usage.cell.functions.is_empty(), "the list gives way");
    worker
        .run(&doc, "cell.draft", &["", "-1"])
        .expect("the draft ends");
    let ended = poll_until(&mut worker, &doc, &usage, SETTLE, |seen| {
        seen.cell.usage.is_empty()
    });
    assert!(ended.cell.usage.is_empty(), "the hint goes with the draft");
    assert_ne!(modified(&ended), Some("true"), "a draft is no edit");
    let read = worker
        .values(&doc, &sheet::cell_at_query("S!D9"))
        .expect("reads D9");
    assert_eq!(
        sheet::cell_at(&read).expect("D9").text,
        "",
        "nothing is entered"
    );
}

#[test]
fn a_draft_leaves_the_user_s_own_cell_edit_as_typed() {
    let Some(install) = install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut worker = Worker::spawn(&install, &dir.path().join("profile")).expect("the worker");
    let source = dir.path().join("in.fods");
    write(&source, FODS);
    let doc = worker
        .load(&crate::file_url(&source))
        .expect("the sheet loads");
    let seen = poll_until(&mut worker, &doc, &Events::default(), HANG, |seen| {
        seen.cell.cursor.is_some()
    });
    worker
        .run(&doc, "cell.goto", &["D9"])
        .expect("an empty cell");
    for c in "ab".chars() {
        worker.post_key(&doc, c as u32, 0).expect("a key posts");
    }
    let typed = poll_until(&mut worker, &doc, &seen, HANG, |seen| {
        seen.cell.formula == "ab"
    });
    worker
        .run(&doc, "cell.draft", &["=SU", "3"])
        .expect("the draft");
    worker
        .run(&doc, "cell.draft", &["", "-1"])
        .expect("the draft ends");
    let after = poll_until(&mut worker, &doc, &typed, SETTLE, |_| false);
    assert!(
        after.cell.functions.is_empty(),
        "the user's edit gives the draft no list"
    );
    worker.post_key(&doc, 0, 1280).expect("Enter enters");
    poll_until(&mut worker, &doc, &after, SETTLE, |_| false);
    let read = worker
        .values(&doc, &sheet::cell_at_query("S!D9"))
        .expect("reads D9");
    assert_eq!(
        sheet::cell_at(&read).expect("D9").text,
        "ab",
        "the user's edit is entered as typed"
    );
}
