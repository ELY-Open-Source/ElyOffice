use std::{
    future::Future,
    sync::{Arc, Mutex, mpsc},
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
    let (entered, entering) = mpsc::channel();
    let (ended, ending) = mpsc::channel();
    // The view's watch: only the test's batch ends it.
    let watch = {
        let (feed, doc) = (feed.clone(), doc.clone());
        std::thread::spawn(move || {
            let waker = Waker::from(Arc::new(Unpark(std::thread::current())));
            let mut cx = Context::from_waker(&waker);
            let mut next = std::pin::pin!(feed.next(&doc, u64::MAX - 1));
            let mut told = false;
            loop {
                match next.as_mut().poll(&mut cx) {
                    Poll::Ready(batch) => break ended.send(batch).expect("the test waits"),
                    Poll::Pending if !told => {
                        told = true;
                        entered.send(()).expect("the test waits");
                    }
                    Poll::Pending => {}
                }
                std::thread::park();
            }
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
        matches!(ending.try_recv(), Err(mpsc::TryRecvError::Empty)),
        "the watch ended before the test let it go"
    );
    feed.push(
        doc.id,
        Events {
            seq: u64::MAX,
            ..Events::default()
        },
    );
    let batch = ending
        .recv_timeout(HANG)
        .expect("the watch ends when let go")
        .expect("the watch's batch");
    assert_eq!(batch.seq, u64::MAX, "the test's batch ended the watch");
    watch.join().expect("the watch");
}
