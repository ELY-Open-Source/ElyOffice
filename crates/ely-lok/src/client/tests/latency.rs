use std::{
    future::Future,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    task::{Context, Poll, Wake, Waker},
    thread::Thread,
};

use super::input::FODS;
use super::*;
use crate::events::Events;

mod beside;

/// Wakes the thread that awaits a watch.
struct Unpark(Thread);

impl Wake for Unpark {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

/// The view's event watch; only the test's flag ends it.
struct Watch<'a> {
    feed: &'a crate::Feed,
    doc: &'a Doc,
    released: &'a AtomicBool,
    known: u64,
}

impl Watch<'_> {
    /// Takes every batch; ends only once released.
    fn step(&mut self, cx: &mut Context<'_>) -> Poll<()> {
        loop {
            let next = std::pin::pin!(self.feed.next(self.doc, self.known));
            match next.poll(cx) {
                Poll::Ready(batch) => self.known = batch.expect("the watch's batch").seq,
                // Checked once waiting: a later release wakes it.
                Poll::Pending if self.released.load(Ordering::SeqCst) => return Poll::Ready(()),
                Poll::Pending => return Poll::Pending,
            }
        }
    }
}

/// Sets the flag, then wakes the watch.
fn release(feed: &crate::Feed, doc: &Doc, released: &AtomicBool) {
    released.store(true, Ordering::SeqCst);
    feed.push(doc.id, Events::default());
}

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
    let released = Arc::new(AtomicBool::new(false));
    let (entered, entering) = mpsc::channel();
    let (ended, ending) = mpsc::channel();
    let watch = {
        let (feed, doc, released) = (feed.clone(), doc.clone(), Arc::clone(&released));
        std::thread::spawn(move || {
            let waker = Waker::from(Arc::new(Unpark(std::thread::current())));
            let mut cx = Context::from_waker(&waker);
            let mut watch = Watch {
                feed: &feed,
                doc: &doc,
                released: &released,
                known: 0,
            };
            let mut told = false;
            while watch.step(&mut cx).is_pending() {
                if !told {
                    told = true;
                    entered.send(()).expect("the test waits");
                }
                std::thread::park();
            }
            ended.send(()).expect("the test waits");
        })
    };
    entering.recv().expect("the watch is entered");
    let (typed, typing) = mpsc::channel();
    let keys = {
        let (shared, doc) = (Arc::clone(&shared), doc.clone());
        std::thread::spawn(move || {
            for c in "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyz".chars() {
                let mut worker = shared.try_lock().expect("a key finds the worker lock free");
                worker.post_key(&doc, c as u32, 0).expect("a key");
            }
            typed.send(()).expect("the test waits");
        })
    };
    // Only a hang guard: a queued key never ends.
    typing
        .recv_timeout(HANG)
        .expect("every key ended while the watch was out");
    keys.join().expect("the keys");
    assert!(
        !released.load(Ordering::SeqCst),
        "the keys ended before the release"
    );
    assert!(
        !watch.is_finished(),
        "the watch ended before the test let it go"
    );
    release(&feed, &doc, &released);
    // Only a hang guard: a lost wake never ends.
    ending
        .recv_timeout(HANG)
        .expect("the watch ends when let go");
    watch.join().expect("the watch thread");
}

/// A watch on document 1 of a bare feed.
fn bare() -> (crate::Feed, Doc, AtomicBool) {
    let feed = crate::Feed::default();
    feed.opened(1);
    let doc = Doc {
        worker: 0,
        id: 1,
        rev: 0,
        page: None,
        kind: 0,
        barred: false,
    };
    (feed, doc, AtomicBool::new(false))
}

/// A real batch numbered `seq`.
fn real(seq: u64) -> Events {
    Events {
        seq,
        ..Events::default()
    }
}

#[test]
fn a_real_batch_then_the_release_ends_the_watch() {
    let (feed, doc, released) = bare();
    let mut cx = Context::from_waker(Waker::noop());
    let mut watch = Watch {
        feed: &feed,
        doc: &doc,
        released: &released,
        known: 0,
    };
    assert!(watch.step(&mut cx).is_pending(), "the watch waits");
    feed.push(doc.id, real(5));
    assert!(
        watch.step(&mut cx).is_pending(),
        "a real batch ends nothing"
    );
    feed.push(doc.id, real(6));
    release(&feed, &doc, &released);
    assert!(watch.step(&mut cx).is_ready(), "the release ends it");
}

#[test]
fn a_late_real_batch_after_the_release_still_ends_the_watch() {
    let (feed, doc, released) = bare();
    let mut cx = Context::from_waker(Waker::noop());
    let mut watch = Watch {
        feed: &feed,
        doc: &doc,
        released: &released,
        known: 0,
    };
    assert!(watch.step(&mut cx).is_pending(), "the watch waits");
    release(&feed, &doc, &released);
    // Before the watch runs again, a real batch lands.
    feed.push(doc.id, real(7));
    assert!(watch.step(&mut cx).is_ready(), "the release ends it");
}
