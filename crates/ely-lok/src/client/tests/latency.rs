use std::{
    sync::{Arc, Mutex, atomic::AtomicBool, atomic::Ordering, mpsc},
    time::Instant,
};

use super::input::FODS;
use super::*;

mod beside;

/// The feed's longest watch, in milliseconds.
const WATCH: u64 = 1000;

/// Keys never queue behind a view's event watch.
#[test]
fn keys_never_wait_behind_the_event_watch() {
    let Some(install) = install() else {
        eprintln!("SKIP: no pinned LOK build");
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let mut worker = Worker::spawn(&install, &dir.path().join("profile")).unwrap();
    let source = dir.path().join("in.fods");
    write(&source, FODS);
    let doc = worker.load(&crate::file_url(&source)).unwrap();
    let feed = worker.feed();
    let shared = Arc::new(Mutex::new(worker));
    let stop = Arc::new(AtomicBool::new(false));
    let (armed, arming) = mpsc::channel();
    let poller = {
        let (feed, doc, stop) = (feed.clone(), doc.clone(), stop.clone());
        std::thread::spawn(move || {
            armed.send(()).expect("the keys wait");
            let mut watches = Vec::new();
            while !stop.load(Ordering::Relaxed) {
                let began = Instant::now();
                // No batch is after u64::MAX: each watch runs out.
                feed.wait(&doc, u64::MAX, WATCH).unwrap();
                watches.push((began, Instant::now()));
            }
            watches
        })
    };
    arming.recv().expect("the watch starts");
    let mut keys = Vec::new();
    for c in "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyz".chars() {
        let start = Instant::now();
        let mut worker = shared.try_lock().expect("a key finds the worker lock free");
        worker.post_key(&doc, c as u32, 0).unwrap();
        drop(worker);
        keys.push((start, Instant::now()));
        // A typist's pace between keys.
        std::thread::sleep(std::time::Duration::from_millis(30));
    }
    stop.store(true, Ordering::Relaxed);
    let watches = poller.join().unwrap();
    let mut calls: Vec<f64> = keys
        .iter()
        .map(|(start, end)| (*end - *start).as_secs_f64() * 1000.0)
        .collect();
    calls.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let called = (
        calls[calls.len() / 2],
        calls[calls.len() * 95 / 100],
        calls[calls.len() - 1],
    );
    // Queued behind a watch, a key ends after it.
    let inside = keys
        .iter()
        .filter(|(start, end)| {
            watches
                .iter()
                .any(|(began, ended)| began <= start && end <= ended)
        })
        .count();
    log::info!(
        "keys: call {called:?} ms, {inside} of {} inside one of {} watches",
        keys.len(),
        watches.len()
    );
    assert!(
        inside * 2 > keys.len(),
        "{inside} of {} keys ran inside one watch; calls {called:?} ms",
        keys.len()
    );
}
