//! #211: a pending idle layout is noted as observed, once.

use std::time::{Duration, Instant};

use super::super::input::open;
use super::super::paged::long_docx;
use super::*;

/// The worker notes a document this long after its load.
const AFTER: Duration = Duration::from_secs(10);

/// What this worker said about pending layouts, once drained.
fn noted(mut worker: Worker) -> Vec<String> {
    worker.shutdown().expect("the worker stops");
    let said = worker.stderr.said();
    let pending = said
        .lines
        .into_iter()
        .filter(|line| line.contains("idle layout pending"));
    pending.collect()
}

/// Polls `doc` until `since` is `AFTER` old.
fn past_the_check(worker: &mut Worker, doc: &Doc, since: Instant) -> Events {
    let mut seen = Events::default();
    while since.elapsed() < AFTER {
        seen = worker.poll_events(doc, seen.seq, 250).expect("polls");
    }
    seen
}

#[test]
fn a_layout_held_by_a_waiting_client_is_noted_once() {
    if skip() {
        return;
    }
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
    let loaded = Instant::now();
    let mut seen = past_the_check(&mut worker, &doc, loaded);
    // Each request after this one carries no second check.
    for _ in 0..3 {
        doc.pages(&mut worker).expect("pages");
    }
    let held = doc.pages(&mut worker).expect("pages held").len();
    assert!(
        held < full,
        "the wait held the layout at {held} of {full} pages"
    );
    waiter.note(false);
    let mut late = held;
    let deadline = Instant::now() + HANG;
    while late < full && Instant::now() < deadline {
        let batch = worker.poll_events(&doc, seen.seq, 250).expect("polls");
        if batch.resized != seen.resized {
            late = doc.pages(&mut worker).expect("pages on resize").len();
        }
        seen = batch;
    }
    assert_eq!(late, full, "the layout goes on once nothing waits");
    worker.close_doc(doc).expect("closes");
    let said = noted(worker);
    let head = format!(
        "idle layout pending at {held} pages, 10s after load (progress false, action false, queued "
    );
    let ours = |line: &&String| line.contains(&head) && line.ends_with(", waits 1)");
    assert!(matches!(&said[..], [line] if ours(&line)), "{said:?}");
}

#[test]
fn a_short_document_edited_after_load_is_not_noted() {
    if skip() {
        return;
    }
    let (_dir, mut worker, doc) = open(FODT);
    let loaded = Instant::now();
    worker
        .post_key(&doc, 'x' as u32, 535)
        .expect("an edit after load");
    past_the_check(&mut worker, &doc, loaded);
    // The check follows an edit, as an app's would.
    worker
        .post_key(&doc, 'y' as u32, 536)
        .expect("an edit at the check");
    doc.pages(&mut worker).expect("pages");
    worker.close_doc(doc).expect("closes");
    assert_eq!(noted(worker), Vec::<String>::new());
}
