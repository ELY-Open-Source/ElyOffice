//! #211: a stalled idle layout names what holds it, once.

use super::super::paged::long_docx;
use super::*;

/// This test's stall lines; other workers log here too.
fn stalls(early: usize) -> Vec<String> {
    let head = format!(
        "INFO lok-worker: idle layout stalled at {early} pages 10s after load, held by input \
         (progress false, action false, queued "
    );
    let heard = HEARD.lock().expect("the heard log");
    // The next request may already be queued.
    let ours = heard
        .iter()
        .filter(|line| line.starts_with(&head) && line.ends_with(", waits 1)"));
    ours.cloned().collect()
}

#[test]
fn a_layout_held_by_a_waiting_client_is_logged_once() {
    if skip() {
        return;
    }
    listen();
    let dir = tempfile::tempdir().expect("a temp dir");
    let install = install().expect("the pinned LOK build");
    let (docx, full) = long_docx(&install, dir.path());
    let mut worker = Worker::spawn(&install, &dir.path().join("profile")).expect("the worker");
    worker.build_id().expect("the worker answers");
    // A client stuck waiting keeps the idle layout yielding.
    let waiter = worker.waiter();
    waiter.note(true);
    let doc = worker
        .load(&crate::file_url(&docx))
        .expect("the docx loads");
    let early = doc.pages(&mut worker).expect("pages at load").len();
    let deadline = std::time::Instant::now() + HANG;
    let mut seen = Events::default();
    // Requests carry the check; it runs once.
    while stalls(early).is_empty() && std::time::Instant::now() < deadline {
        seen = worker.poll_events(&doc, seen.seq, 250).expect("polls");
        doc.pages(&mut worker).expect("pages");
    }
    for _ in 0..4 {
        doc.pages(&mut worker).expect("pages after the check");
    }
    let said = stalls(early);
    assert_eq!(said.len(), 1, "{full} pages in all: {said:?}");
    waiter.note(false);
    let mut late = early;
    while late < full && std::time::Instant::now() < deadline + HANG {
        let batch = worker.poll_events(&doc, seen.seq, 250).expect("polls");
        if batch.resized != seen.resized {
            late = doc.pages(&mut worker).expect("pages on resize").len();
        }
        seen = batch;
    }
    assert_eq!(late, full, "the layout goes on once nothing waits");
}
