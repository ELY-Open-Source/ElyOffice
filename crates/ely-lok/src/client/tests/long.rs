//! #111: a long Writer document loads before its layout ends.

use std::time::{Duration, Instant};

use super::*;

/// Enough pages and no resize this long: laid out.
const SETTLED: Duration = Duration::from_secs(2);

/// A waiting request interrupts the idle layout: asked this seldom.
const ASK: Duration = Duration::from_secs(1);

/// A loaded machine may take many seconds for one page.
const STUCK: Duration = Duration::from_secs(3 * HANG.as_secs());

/// Whether Writer still owes `doc` idle work, spelling too (0234).
fn pending(worker: &mut Worker, doc: &Doc) -> bool {
    let json = worker
        .values(doc, crate::commands::IDLE_LAYOUT)
        .expect("the layout state reads");
    let state: serde_json::Value = serde_json::from_str(&json).expect("the state is JSON");
    state["pending"].as_bool().expect("the state has pending")
}

/// Flowing text over hundreds of pages, no page breaks.
fn long_fodt() -> String {
    let line = "Ely lays out the first page now, the rest while idle. ".repeat(8);
    let body: String = (0..4000)
        .map(|n| format!("<text:p>{n} {line}</text:p>"))
        .collect();
    FODT.replace("<text:p>Hello 世界</text:p>", &body)
}

#[test]
fn a_long_document_loads_before_its_layout_ends() {
    let Some(install) = install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let dir = tempfile::tempdir().expect("a temp dir");
    let path = dir.path().join("long.fodt");
    write(&path, &long_fodt());
    let mut worker = Worker::spawn(&install, &dir.path().join("profile")).expect("the worker");
    let doc = worker
        .load(&crate::file_url(&path))
        .expect("the document loads");
    let early = doc.pages(&mut worker).expect("pages at load").len();
    let wanted = 100.max(early * 10);
    let (mut seen, mut laid, mut most) = (Events::default(), early, early);
    let (mut changed, mut grown) = (Instant::now(), Instant::now());
    let (mut resized, mut owed) = (0, true);
    let mut asked: Option<Instant> = None;
    loop {
        if asked.is_none_or(|at| at.elapsed() >= ASK) {
            // Asked before the count: once ended, the count is final.
            owed = pending(&mut worker, &doc);
            let pages = doc.pages(&mut worker).expect("pages while idle").len();
            let waited = grown.elapsed();
            assert!(
                waited < STUCK,
                "{pages} pages, most {most}, owed {owed}: {waited:?}"
            );
            if pages != laid {
                (laid, changed) = (pages, Instant::now());
            }
            if laid > most {
                (most, grown) = (laid, Instant::now());
            }
            asked = Some(Instant::now());
        }
        seen = worker
            .poll_events(&doc, seen.seq, 250)
            .expect("the poll returns");
        // Two resizes between counts may leave them the same.
        if seen.resized != resized {
            (resized, changed) = (seen.resized, Instant::now());
        }
        if !owed || (laid > wanted && changed.elapsed() >= SETTLED) {
            break;
        }
    }
    // The last count may predate an unseen resize.
    let laid = doc.pages(&mut worker).expect("pages at the end").len();
    assert!(
        laid > wanted,
        "the idle layout ended at {laid} pages, {early} at load"
    );
}
