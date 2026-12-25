//! #211: a pending idle layout is noted as observed, once.

use std::time::{Duration, Instant};

use super::super::input::open;
use super::super::paged::long_docx;
use super::*;

/// The worker notes a document this long after its load.
const AFTER: Duration = Duration::from_secs(10);
/// The worker skips a document edited this recently.
const IDLE: Duration = Duration::from_secs(1);

/// What this worker said about pending layouts since loading `name`.
fn noted(mut worker: Worker, name: &str) -> Vec<String> {
    worker.shutdown().expect("the worker stops");
    let said = worker.stderr.said().lines;
    // Its load line kept: nothing after it fell out.
    let load = said
        .iter()
        .position(|line| line.contains("lok-worker: loaded file:") && line.contains(name));
    let Some(load) = load else {
        panic!("the relay dropped the load of {name}: {said:?}");
    };
    let pending = said
        .into_iter()
        .skip(load)
        .filter(|line| line.contains("idle layout pending"));
    pending.collect()
}

/// Requests pages and tiles until `since` is `AFTER` old.
fn busy_past_the_check(worker: &mut Worker, doc: &Doc, since: Instant) {
    let mut seen = Events::default();
    while since.elapsed() < AFTER {
        doc.pages(worker).expect("pages");
        doc.paint_tile(worker, (0, 0, 3840, 3840), (256, 256))
            .expect("a tile");
        seen = worker.poll_events(doc, seen.seq, 100).expect("polls");
    }
}

/// Loads `docx`, lets it grow once, then holds it again.
fn held_midway(
    worker: &mut Worker,
    waiter: &Waiter,
    docx: &std::path::Path,
    full: usize,
) -> (Doc, Instant, usize) {
    let mut tries = 1;
    loop {
        let doc = worker.load(&crate::file_url(docx)).expect("the docx loads");
        let loaded = Instant::now();
        let at_load = doc.pages(worker).expect("pages at load").len();
        waiter.note(false);
        let (mut seen, deadline) = (Events::default(), Instant::now() + HANG);
        while seen.resized == 0 && Instant::now() < deadline {
            seen = worker.poll_events(&doc, seen.seq, 250).expect("polls");
        }
        waiter.note(true);
        assert!(seen.resized > 0, "the layout did not grow");
        // A busy machine may finish it before the hold.
        if tries == 5 || doc.pages(worker).expect("pages").len() < full {
            return (doc, loaded, at_load);
        }
        eprintln!("try {tries}: all {full} pages came before the hold");
        worker.close_doc(doc).expect("closes");
        tries += 1;
    }
}

/// Lets the layout go on until `doc` has `full` pages.
fn released(worker: &mut Worker, waiter: &Waiter, doc: &Doc, full: usize) -> usize {
    waiter.note(false);
    let (mut seen, mut late) = (Events::default(), 0);
    let mut deadline = Instant::now() + HANG;
    while late < full && Instant::now() < deadline {
        let batch = worker.poll_events(doc, seen.seq, 250).expect("polls");
        if batch.resized != seen.resized || late == 0 {
            let now = doc.pages(worker).expect("pages on resize").len();
            // Each new page restarts the wait.
            if now > late {
                deadline = Instant::now() + HANG;
            }
            late = now;
        }
        seen = batch;
    }
    late
}

/// The line at `held` pages: age, sized pages, first-run timer.
fn the_line(said: &[String], held: usize) -> (u64, u64, bool) {
    let [line] = said else {
        panic!("not one line: {said:?}");
    };
    let head = format!("idle layout pending at {held} pages, ");
    let rest = line
        .split_once(&head)
        .map(|(_, rest)| rest)
        .unwrap_or_else(|| panic!("{line}"));
    let (age, rest) = rest.split_once("s after load (sized ").expect(line);
    let (sized, rest) = rest.split_once(", ").expect(line);
    let (before, rest) = rest.split_once(", lok start ").expect(line);
    let (lok_start, rest) = rest.split_once(", ").expect(line);
    assert_eq!(
        before, "progress false, action false, scheduled true",
        "{line}"
    );
    let rest = rest
        .strip_prefix("blocked false, view idle true, idle runs ")
        .expect(line);
    let (runs, rest) = rest.split_once(", timer ").expect(line);
    let (timer, rest) = rest.split_once(" ms, callbacks ").expect(line);
    let (callbacks, rest) = rest.split_once(", idle waits ").expect(line);
    let (idle_waits, rest) = rest.split_once(", queued ").expect(line);
    let queued = rest.strip_suffix(", waits 1)").expect(line);
    for count in [runs, callbacks, idle_waits, queued] {
        count.parse::<u64>().expect(line);
    }
    timer.parse::<i64>().expect(line);
    (
        age.parse().expect(line),
        sized.parse().expect(line),
        lok_start.parse().expect(line),
    )
}

#[test]
fn a_layout_held_by_a_waiting_client_is_noted_once() {
    if skip() {
        return;
    }
    let dir = tempfile::tempdir().expect("a temp dir");
    let install = install().expect("the pinned LOK build");
    let (docx, full) = long_docx(&install, dir.path(), 125);
    let mut worker = Worker::spawn(&install, &dir.path().join("profile")).expect("the worker");
    worker.build_id().expect("the worker answers");
    // A client stuck waiting keeps the idle layout yielding.
    let waiter = worker.waiter();
    waiter.note(true);
    let doc = worker
        .load(&crate::file_url(&docx))
        .expect("the docx loads");
    // The worker's load mark is earlier than this one.
    let loaded = Instant::now();
    busy_past_the_check(&mut worker, &doc, loaded);
    // So this request is past due: it checks.
    let held = doc.pages(&mut worker).expect("pages held").len();
    for _ in 0..3 {
        doc.pages(&mut worker).expect("pages");
    }
    assert!(
        held < full,
        "the wait held the layout at {held} of {full} pages"
    );
    let late = released(&mut worker, &waiter, &doc, full);
    assert_eq!(late, full, "the layout goes on once nothing waits");
    worker.close_doc(doc).expect("closes");
    let (age, _, lok_start) = the_line(&noted(worker, "long.docx"), held);
    assert!(age >= AFTER.as_secs(), "noted {age}s after load");
    // Waiting since the load, idle-priority tasks never ran.
    assert!(lok_start, "the first-run timer fired while held");
}

#[test]
fn a_layout_held_while_paging_and_clicking_is_noted() {
    if skip() {
        return;
    }
    let dir = tempfile::tempdir().expect("a temp dir");
    let install = install().expect("the pinned LOK build");
    let (docx, full) = long_docx(&install, dir.path(), 125);
    let mut worker = Worker::spawn(&install, &dir.path().join("profile")).expect("the worker");
    worker.build_id().expect("the worker answers");
    let waiter = worker.waiter();
    waiter.note(true);
    let doc = worker
        .load(&crate::file_url(&docx))
        .expect("the docx loads");
    let loaded = Instant::now();
    let click = |kind| Mouse {
        kind,
        x: 1440,
        y: 1440,
        count: 1,
        buttons: 1,
        modifiers: 0,
    };
    // Reading moves, never edits: the check still comes due.
    while loaded.elapsed() < AFTER {
        worker.post_key(&doc, 0, 1031).expect("page down");
        worker.post_key(&doc, 0, 1024).expect("arrow down");
        worker.post_mouse(&doc, click(0)).expect("press");
        worker.post_mouse(&doc, click(1)).expect("release");
    }
    worker.post_key(&doc, 0, 1031).expect("page down");
    let held = doc.pages(&mut worker).expect("pages held").len();
    assert!(
        held < full,
        "the wait held the layout at {held} of {full} pages"
    );
    let late = released(&mut worker, &waiter, &doc, full);
    assert_eq!(late, full, "the layout goes on once nothing waits");
    worker.close_doc(doc).expect("closes");
    let (age, _, lok_start) = the_line(&noted(worker, "long.docx"), held);
    assert!(age >= AFTER.as_secs(), "noted {age}s after load");
    // Waiting since the load, idle-priority tasks never ran.
    assert!(lok_start, "the first-run timer fired while held");
}

#[test]
fn a_layout_held_after_it_grew_is_noted_too() {
    if skip() {
        return;
    }
    let dir = tempfile::tempdir().expect("a temp dir");
    let install = install().expect("the pinned LOK build");
    let (docx, full) = long_docx(&install, dir.path(), 4000);
    let mut worker = Worker::spawn(&install, &dir.path().join("profile")).expect("the worker");
    worker.build_id().expect("the worker answers");
    let waiter = worker.waiter();
    waiter.note(true);
    let (doc, loaded, at_load) = held_midway(&mut worker, &waiter, &docx, full);
    busy_past_the_check(&mut worker, &doc, loaded);
    let held = doc.pages(&mut worker).expect("pages held").len();
    assert!(
        at_load < held && held < full,
        "held at {held}, from {at_load} of {full} pages"
    );
    let late = released(&mut worker, &waiter, &doc, full);
    assert_eq!(late, full, "the layout goes on once nothing waits");
    worker.close_doc(doc).expect("closes");
    let (age, sized, _) = the_line(&noted(worker, "long.docx"), held);
    assert!(age >= AFTER.as_secs(), "noted {age}s after load");
    assert!(sized > 0, "no size notification counted");
}

#[test]
fn a_short_document_edited_after_load_is_not_noted() {
    if skip() {
        return;
    }
    let (_dir, mut worker, doc) = open(FODT);
    let loaded = Instant::now();
    let mut seen = Events::default();
    // Typing across the due time, as a user would.
    while loaded.elapsed() < AFTER {
        worker.post_key(&doc, 'x' as u32, 535).expect("an edit");
        seen = worker.poll_events(&doc, seen.seq, 200).expect("polls");
    }
    worker.post_key(&doc, 'y' as u32, 536).expect("an edit");
    // Due, but just edited: this request skips it.
    doc.pages(&mut worker).expect("pages");
    let edited = Instant::now();
    while edited.elapsed() < IDLE {
        seen = worker.poll_events(&doc, seen.seq, 250).expect("polls");
    }
    // Quiet since: this one checks a finished layout.
    doc.pages(&mut worker).expect("pages");
    worker.close_doc(doc).expect("closes");
    assert_eq!(noted(worker, "in.fodt"), Vec::<String>::new());
}
