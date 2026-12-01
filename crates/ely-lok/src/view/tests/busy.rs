use super::*;

/// Queued background work lets a view's input go after one.
#[test]
fn input_waits_for_one_background_request_not_all() {
    use std::{sync::atomic::{AtomicUsize, Ordering}, time::Duration};
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let dir = tempfile::tempdir().expect("a temp dir");
    let shared = Arc::new(Mutex::new(crate::Worker::spawn(&install, &dir.path().join("profile")).expect("the worker")));
    let ran = Arc::new(AtomicUsize::new(0));
    let held = shared.lock().expect("the worker lock");
    let queued: Vec<_> = (0..12)
        .map(|_| {
            let (shared, ran) = (Arc::clone(&shared), Arc::clone(&ran));
            std::thread::spawn(move || {
                futures::executor::block_on(crate::behind(&shared, |_| {
                    // Each background read takes this long.
                    std::thread::sleep(Duration::from_millis(20));
                    ran.fetch_add(1, Ordering::SeqCst);
                }))
            })
        })
        .collect();
    // All twelve reads wait behind the lock.
    std::thread::sleep(Duration::from_millis(300));
    // The lane takes the worker as its front, as here.
    let input = {
        let (shared, ran) = (Arc::clone(&shared), Arc::clone(&ran));
        std::thread::spawn(move || {
            let front = crate::view::off::Front::of(&shared);
            let _engine = front.take(|| shared.lock().expect("the worker lock"));
            ran.load(Ordering::SeqCst)
        })
    };
    // The input now waits behind them.
    std::thread::sleep(Duration::from_millis(300));
    drop(held);
    let before = input.join().expect("the input lands");
    queued.into_iter().for_each(|read| read.join().expect("each read lands"));
    assert_eq!(ran.load(Ordering::SeqCst), 12, "every read ran");
    assert!(before <= 2, "the input waited for {before} of 12 background reads");
}

/// Work waiting for its turn holds no thread.
#[test]
fn waiting_for_the_turn_parks_no_thread() {
    use futures::task::LocalSpawnExt as _;
    use std::{sync::mpsc::channel, time::Duration};
    let worker = Arc::new(Mutex::new(()));
    let (held, release) = (channel(), channel::<()>());
    let holder = {
        let worker = Arc::clone(&worker);
        std::thread::spawn(move || {
            futures::executor::block_on(crate::behind(&worker, |_| {
                held.0.send(()).expect("the test waits");
                release.1.recv().expect("the test lets go");
            }))
        })
    };
    held.1.recv().expect("the turn is held");
    let (ran, seen) = channel();
    // One thread: a blocked wait would stop everything on it.
    let pool = std::thread::spawn(move || {
        let mut pool = futures::executor::LocalPool::new();
        let spawner = pool.spawner();
        let waiting: Vec<_> = (0..8)
            .map(|_| {
                let worker = Arc::clone(&worker);
                spawner.spawn_local_with_handle(async move { crate::behind(&worker, |_| ()).await }).expect("spawns")
            })
            .collect();
        spawner.spawn_local(async move { ran.send(()).expect("the test waits") }).expect("spawns");
        pool.run_until(futures::future::join_all(waiting));
    });
    let free = seen.recv_timeout(Duration::from_secs(2)).is_ok();
    release.0.send(()).expect("the holder lets go");
    holder.join().expect("the holder ends");
    pool.join().expect("every waiter ran");
    assert!(free, "a task waited behind work queued for the turn");
}

/// One worker's turn never holds back another's.
#[test]
fn each_worker_has_its_own_turn() {
    use std::{sync::mpsc::channel, time::Duration};
    let (one, other) = (Arc::new(Mutex::new(())), Arc::new(Mutex::new(())));
    let (held, release) = (channel(), channel::<()>());
    let holder = std::thread::spawn(move || {
        futures::executor::block_on(crate::behind(&one, |_| {
            held.0.send(()).expect("the test waits");
            release.1.recv().expect("the test lets go");
        }))
    });
    held.1.recv().expect("the turn is held");
    let (ran, seen) = channel();
    let waiter = std::thread::spawn(move || futures::executor::block_on(crate::behind(&other, |_| ran.send(()).expect("the test waits"))));
    let free = seen.recv_timeout(Duration::from_secs(2)).is_ok();
    release.0.send(()).expect("the holder lets go");
    holder.join().expect("the holder ends");
    waiter.join().expect("the other worker's work ends");
    assert!(free, "a worker waited for another worker's turn");
}

/// A busy engine never stalls the window opening a view.
#[test]
fn a_view_opens_while_the_engine_is_busy() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut worker = crate::Worker::spawn(&install, &dir.path().join("profile")).expect("the worker");
    let source = dir.path().join("note.fodt");
    std::fs::write(&source, crate::client::tests::FODT).expect("the fixture writes");
    let doc = worker.load(&crate::file_url(&source)).expect("the document loads");
    let laid = super::super::layout(&mut worker, &doc).expect("the layout reads");
    let feed = (worker.feed(), worker.waiter());
    let shared = Arc::new(Mutex::new(worker));
    super::ended_with_thread(&shared, dir);
    let (held, release) = (std::sync::mpsc::channel(), std::sync::mpsc::channel::<()>());
    let holder = {
        let shared = Arc::clone(&shared);
        std::thread::spawn(move || {
            let _engine = shared.lock().expect("the worker lock");
            held.0.send(()).expect("the test waits");
            let _ = release.1.recv_timeout(std::time::Duration::from_secs(5));
        })
    };
    held.1.recv().expect("the engine is held");
    let began = std::time::Instant::now();
    let cx = gpui::TestAppContext::single();
    cx.update(|app| drop(LokView::open(Arc::clone(&shared), doc, laid, feed, app)));
    let took = began.elapsed();
    release.0.send(()).expect("the holder lets go");
    holder.join().expect("the holder ends");
    assert!(took < std::time::Duration::from_secs(1), "opening waited {took:?} for the engine");
}

/// Queued keys share one hold of the worker.
#[test]
fn queued_keys_share_one_hold_of_the_worker() {
    use std::sync::atomic::{AtomicBool, Ordering};
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let cx = gpui::TestAppContext::single();
    let (view, _) = cx.update(|app| live_view(app, &install));
    let settle = || {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while !cx.update(|app| view.read(app).settled()) {
            assert!(std::time::Instant::now() < deadline, "the input never landed");
            cx.executor().tick();
        }
    };
    settle();
    let (worker, doc) = cx.update(|app| (Arc::clone(&view.read(app).worker), view.read(app).doc.clone()));
    let rev = || worker.lock().expect("the worker lock").now(&doc).expect("the state").rev;
    let start = rev();
    let stop = Arc::new(AtomicBool::new(false));
    // Background work, always waiting for the worker.
    let others: Vec<_> = (0..4)
        .map(|_| {
            let (worker, doc, stop) = (Arc::clone(&worker), doc.clone(), Arc::clone(&stop));
            std::thread::spawn(move || {
                let mut seen = Vec::new();
                while !stop.load(Ordering::SeqCst) {
                    seen.push(worker.lock().expect("the worker lock").now(&doc).expect("the state").rev);
                }
                seen
            })
        })
        .collect();
    cx.update(|app| view.update(app, |view, _| (0..6).for_each(|_| view.commit(None, "x"))));
    settle();
    stop.store(true, Ordering::SeqCst);
    let end = rev();
    let seen: Vec<u64> = others.into_iter().flat_map(|other| other.join().expect("the reader ends")).collect();
    assert!(end > start, "the keys edited");
    let between: Vec<_> = seen.iter().filter(|at| **at > start && **at < end).collect();
    assert!(between.is_empty(), "other work ran between queued keys at {between:?}, from {start} to {end}");
}

/// Background work waits while an edit is off screen.
#[test]
fn background_work_waits_for_an_undrawn_edit() {
    use std::{sync::mpsc::channel, time::Duration};
    let worker = Arc::new(Mutex::new(()));
    let mut clock = crate::view::clock::EditClock::ahead_of(crate::view::off::Ahead::of(&worker));
    clock.showing();
    let run = |worker: &Arc<Mutex<()>>| {
        let (ran, seen) = channel();
        let worker = Arc::clone(worker);
        std::thread::spawn(move || futures::executor::block_on(crate::behind(&worker, |_| ran.send(()).expect("the test waits"))));
        seen
    };
    // The first screen holds background work too.
    let seen = run(&worker);
    assert!(seen.recv_timeout(Duration::from_millis(300)).is_err(), "background work ran before the first screen");
    clock.first_drawn();
    seen.recv_timeout(Duration::from_millis(300)).expect("the first screen lets background work go");
    clock.sent(1, "text");
    let seen = run(&worker);
    assert!(seen.recv_timeout(Duration::from_millis(300)).is_err(), "background work ran before the edit was drawn");
    clock.landed(1, Ok(Some(7)));
    assert!(seen.recv_timeout(Duration::from_millis(300)).is_err(), "background work ran before the edit was drawn");
    clock.painted(Some(7), false);
    seen.recv_timeout(Duration::from_millis(300)).expect("the drawn edit lets background work go");
    // An edit that changes no tile holds nothing back.
    clock.sent(2, "text");
    clock.landed(2, Ok(None));
    run(&worker).recv_timeout(Duration::from_millis(300)).expect("an unseen edit holds nothing back");
    // A hidden view's edits never draw.
    clock.sent(3, "text");
    clock.hidden();
    run(&worker).recv_timeout(Duration::from_millis(300)).expect("a hidden view holds nothing back");
}

/// An edit that never draws holds background work one second.
#[test]
fn an_edit_holds_background_work_one_second_at_most() {
    use std::time::{Duration, Instant};
    let worker = Arc::new(Mutex::new(()));
    let mut clock = crate::view::clock::EditClock::ahead_of(crate::view::off::Ahead::of(&worker));
    clock.showing();
    clock.sent(1, "text");
    let began = Instant::now();
    futures::executor::block_on(crate::behind(&worker, |_| ()));
    let waited = began.elapsed();
    assert!(waited >= Duration::from_millis(900) && waited < Duration::from_secs(3), "waited {waited:?}");
}

/// A stuck edit costs later requests one second in all.
#[test]
fn a_stuck_edit_holds_later_requests_one_second_in_all() {
    use std::time::{Duration, Instant};
    let worker = Arc::new(Mutex::new(()));
    let mut clock = crate::view::clock::EditClock::ahead_of(crate::view::off::Ahead::of(&worker));
    clock.showing();
    clock.sent(1, "text");
    clock.landed(1, Ok(Some(7)));
    // A failed frame keeps the edit undrawn.
    clock.painted(Some(7), true);
    let began = Instant::now();
    for _ in 0..3 {
        futures::executor::block_on(crate::behind(&worker, |_| ()));
    }
    let waited = began.elapsed();
    assert!(waited >= Duration::from_millis(900) && waited < Duration::from_millis(1800), "three requests waited {waited:?}");
}

/// A measurement more than a proof: timing varies by machine.
#[test]
fn a_shown_tab_s_tile_stops_another_tab_s_snapshot() {
    use std::{io::ErrorKind, sync::mpsc::channel, time::Instant};
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let cx = gpui::TestAppContext::single();
    cx.executor().allow_parking();
    let (view, worker) = cx.update(|app| live_view(app, &install));
    let dir = tempfile::tempdir().expect("a temp dir");
    let point = crate::file_url(&dir.path().join("point.pptx"));
    // The other tab: a deck slow to snapshot.
    let (deck, whole) = crate::client::tests::snapshot::slow_deck(&mut worker.lock().expect("the worker lock"), dir.path(), &point);
    let (taken, held) = channel();
    let snapshot = {
        let (worker, point) = (Arc::clone(&worker), point.clone());
        std::thread::spawn(move || {
            let mut worker = worker.lock().expect("the worker lock");
            taken.send(()).expect("the test waits");
            deck.snapshot(&mut worker, &point, "pptx")
        })
    };
    held.recv().expect("the snapshot holds the worker");
    // A quarter in: the snapshot is under way.
    std::thread::sleep(whole / 4);
    let began = Instant::now();
    cx.update(|app| {
        view.update(app, |view, _| {
            *crate::view::reveal::wanted(&view.wanted) = (view.geom, [(0, 0)].into());
            view.request_tile((0, 0));
        })
    });
    assert!(until(&cx, || cx.update(|app| view.read(app).tiles.contains_key(&(0, 0)))), "the tile never landed");
    let waited = began.elapsed();
    let stopped = snapshot.join().expect("the snapshot thread");
    eprintln!("a tile {:?} into a {whole:?} snapshot waited {waited:?}", whole / 4);
    // Unstopped, it would wait three quarters of `whole`.
    assert!(waited < whole / 2, "the tile waited {waited:?} behind a {whole:?} snapshot");
    assert_eq!(stopped.expect_err("the tile stopped the snapshot").kind(), ErrorKind::Interrupted);
}

/// Background work waits while a front waits.
#[test]
fn background_work_waits_while_a_front_waits() {
    use std::{sync::mpsc::channel, time::Duration};
    let worker = Arc::new(Mutex::new(()));
    let (waits, waiting) = channel();
    let (release, released) = channel::<()>();
    let front = {
        let worker = Arc::clone(&worker);
        std::thread::spawn(move || {
            crate::view::off::Front::of(&worker).take(|| {
                waits.send(()).expect("the test waits");
                released.recv().expect("the test lets go");
            })
        })
    };
    waiting.recv().expect("the front waits");
    let (ran, seen) = channel();
    let background = {
        let worker = Arc::clone(&worker);
        std::thread::spawn(move || futures::executor::block_on(crate::behind(&worker, |_| ran.send(()).expect("the test waits"))))
    };
    assert!(seen.recv_timeout(Duration::from_millis(300)).is_err(), "background work ran past a waiting front");
    release.send(()).expect("the front goes");
    seen.recv_timeout(Duration::from_secs(2)).expect("background work goes after the front");
    front.join().expect("the front lands");
    background.join().expect("the background lands");
}

/// Scroll-only visible updates defer; zoom and re-show stay urgent.
#[test]
fn scrolling_inside_a_sheet_defers_visible_while_zoom_and_hide_stay_eager() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let sheet = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
 xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0"
 xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.spreadsheet">
 <office:body><office:spreadsheet><table:table table:name="S">
 <table:table-row><table:table-cell><text:p>top</text:p></table:table-cell></table:table-row>
 <table:table-row table:number-rows-repeated="500"><table:table-cell/></table:table-row>
 <table:table-row><table:table-cell><text:p>bottom</text:p></table:table-cell></table:table-row>
 </table:table></office:spreadsheet></office:body>
</office:document>"#;
    let cx = gpui::TestAppContext::single();
    cx.update(|app| {
        let (view, _) = live_view_of(app, &install, "scroll.fods", sheet);
        view.update(app, |view, cx| {
            let bounds = Bounds { origin: point(px(0.0), px(0.0)), size: size(px(400.0), px(200.0)) };
            view.prepare(bounds);
            let after_first = view.sent();
            assert_eq!(after_first, 1, "the first visible area goes urgently");
            for _ in 0..5 {
                view.scroll_by(0.0, -40.0, cx);
                view.prepare(bounds);
            }
            assert_eq!(view.sent(), after_first, "scrolling inside doc_size defers visible");
            view.hide();
            assert!(view.shown.is_none(), "hiding clears unsent deferred visible");
            view.prepare(bounds);
            assert_eq!(view.sent(), after_first + 1, "showing again syncs urgently");
            view.set_zoom(1.25, cx);
            view.prepare(bounds);
            assert_eq!(view.sent(), after_first + 2, "zooming syncs urgently");
        });
    });
}
