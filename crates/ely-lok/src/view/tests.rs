use super::*;

mod autoscroll;
mod bars;
mod borders;
mod busy;
mod clip;
mod commands;
mod dropped;
mod edge;
mod fit;
mod formula;
mod found;
mod glide;
mod heard;
mod hold;
mod input;
mod large;
mod math;
mod mirror;
mod reask;
mod reveal;
mod show_borders;
mod split;
mod text;
mod theme;
mod timing;
mod zoom;
use gpui::{App, Axis, Bounds, Entity, Pixels, point, size};

pub(super) fn live_view(
    app: &mut App,
    install: &std::path::Path,
) -> (Entity<LokView>, Arc<Mutex<crate::Worker>>) {
    live_view_of(app, install, "note.fodt", crate::client::tests::FODT)
}

/// A view on a worker with the dev probes on.
pub(super) fn live_dev_view(
    app: &mut App,
    install: &std::path::Path,
) -> (Entity<LokView>, Arc<Mutex<crate::Worker>>) {
    opened(app, install, "note.fodt", crate::client::tests::FODT, true)
}

/// A view on `body` saved as `name`.
pub(super) fn live_view_of(
    app: &mut App,
    install: &std::path::Path,
    name: &str,
    body: &str,
) -> (Entity<LokView>, Arc<Mutex<crate::Worker>>) {
    opened(app, install, name, body, false)
}

fn opened(
    app: &mut App,
    install: &std::path::Path,
    name: &str,
    body: &str,
    dev: bool,
) -> (Entity<LokView>, Arc<Mutex<crate::Worker>>) {
    let dir = tempfile::tempdir().expect("a temp dir");
    let profile = dir.path().join("profile");
    let mut worker = match dev {
        true => crate::Worker::spawn_dev(install, &profile),
        false => crate::Worker::spawn(install, &profile),
    }
    .expect("the worker");
    let source = dir.path().join(name);
    std::fs::write(&source, body).expect("the fixture writes");
    let doc = worker
        .load(&crate::file_url(&source))
        .expect("the document loads");
    let feed = (worker.feed(), worker.waiter());
    let shared = Arc::new(Mutex::new(worker));
    ended_with_thread(&shared, dir);
    let laid = super::layout(&mut shared.lock().expect("the worker lock"), &doc)
        .expect("the layout reads");
    let view = LokView::open(Arc::clone(&shared), doc, laid, feed, app);
    (view, shared)
}

/// A view's worker outlives its test: the app never drops.
pub(super) fn ended_with_thread(worker: &Arc<Mutex<crate::Worker>>, dir: tempfile::TempDir) {
    let ending = Arc::downgrade(worker);
    ely_ui::at_thread_end(move || {
        if let Some(worker) = ending.upgrade() {
            let mut worker = worker.lock().unwrap_or_else(|poisoned| {
                log::warn!("lok: a test panicked holding the worker");
                poisoned.into_inner()
            });
            if let Err(error) = worker.shutdown() {
                log::warn!("lok: test worker shutdown failed: {error}");
            }
        }
        drop(dir);
    });
}

/// Runs the app until `done` or the hang limit.
pub(super) fn until(cx: &gpui::TestAppContext, mut done: impl FnMut() -> bool) -> bool {
    let deadline = std::time::Instant::now() + crate::client::tests::HANG;
    while std::time::Instant::now() < deadline && !done() {
        for _ in 0..20 {
            cx.executor().tick();
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    done()
}

#[test]
fn edits_grow_the_view_size() {
    let Some(install) = crate::client::tests::install() else {
        eprintln!("SKIP: no pinned LOK build");
        return;
    };
    let cx = gpui::TestAppContext::single();
    cx.update(|app| {
        let (view, _) = live_view(app, &install);
        view.update(app, |view, cx| {
            let before = view.doc_size;
            {
                let mut worker = view.worker.lock().expect("the worker lock");
                for _ in 0..80 {
                    worker.post_key(&view.doc, 0, 1280).expect("Return posts");
                }
            }
            let measured = super::measure(&view.worker, &view.doc);
            view.apply_batch(
                crate::Events {
                    generation: 1,
                    all: true,
                    rects: Vec::new(),
                    ..crate::Events::default()
                },
                Some(measured),
                cx,
            );
            assert!(
                view.doc_size.1 > before.1,
                "the view size follows the document: {before:?} to {:?}",
                view.doc_size
            );
        });
    });
}

#[test]
fn releasing_the_view_stops_the_watch() {
    let Some(install) = crate::client::tests::install() else {
        eprintln!("SKIP: no pinned LOK build");
        return;
    };
    let cx = gpui::TestAppContext::single();
    let (view, shared) = cx.update(|app| live_view(app, &install));
    for _ in 0..5 {
        cx.executor().tick();
    }
    let weak = Arc::downgrade(&shared);
    drop(shared);
    cx.update(|_| drop(view));
    let mut released = false;
    let deadline = std::time::Instant::now() + crate::client::tests::HANG;
    while !released && std::time::Instant::now() < deadline {
        cx.executor().tick();
        released = weak.upgrade().is_none();
    }
    assert!(released, "the idle watch releases the worker");
}

#[test]
fn tiles_paint_in_logical_pixels_at_2x() {
    let Some(install) = crate::client::tests::install() else {
        eprintln!("SKIP: no pinned LOK build");
        return;
    };
    let cx = gpui::TestAppContext::single();
    cx.update(|app| {
        let (view, _) = live_view(app, &install);
        view.update(app, |view, cx| {
            view.geom.dpi = 2.0;
            let side = view.geom.tile_pixels() as usize;
            assert_eq!(side, 512, "a 2x tile texture is 512 px");
            for key in [(0, 0), (1, 0)] {
                let tile = crate::Tile {
                    generation: 0,
                    pixels: vec![255u8; side * side * 4],
                    rtl: false,
                };
                view.finish_tile(key, view.geom, Ok(tile), cx);
            }
            // Two tiles fill this screen, so it shows.
            let bounds = Bounds {
                origin: point(px(10.0), px(20.0)),
                size: size(px(511.0), px(255.0)),
            };
            let ready = view.prepare(bounds).tiles;
            let rects: Vec<_> = ready.iter().map(|(rect, ..)| *rect).collect();
            assert!(rects.len() >= 2, "both cached tiles paint: {rects:?}");
            assert_eq!(rects[0].size.width, px(256.0), "one tile is 256 logical px");
            assert_eq!(rects[0].origin, point(px(10.0), px(20.0)));
            assert_eq!(rects[1].origin.x, px(266.0), "the next tile sits 256 px on");
            assert_eq!(view.doc_point(point(px(266.0), px(20.0))), (TILE_TWIPS, 0));
        });
    });
}

#[test]
fn a_red_tile_stays_red_in_the_render_image() {
    let Some(install) = crate::client::tests::install() else {
        eprintln!("SKIP: no pinned LOK build");
        return;
    };
    let cx = gpui::TestAppContext::single();
    cx.update(|app| {
        let (view, _) = live_view(app, &install);
        view.update(app, |view, cx| {
            let side = view.geom.tile_pixels() as usize;
            let red_bgra = [0u8, 0, 255, 255];
            let tile = crate::Tile {
                generation: 0,
                pixels: red_bgra.repeat(side * side),
                rtl: false,
            };
            view.finish_tile((0, 0), view.geom, Ok(tile), cx);
            let image = &view.tiles[&(0, 0)].image;
            let bytes = image.as_bytes(0).expect("one frame");
            assert_eq!(&bytes[..4], &red_bgra, "GPUI gets the BGRA bytes as is");
        });
    });
}

#[test]
fn the_view_clamps_scroll_and_guards_generations() {
    let Some(install) = crate::client::tests::install() else {
        eprintln!("SKIP: no pinned LOK build");
        return;
    };
    let cx = gpui::TestAppContext::single();
    cx.update(|app| {
        let (view, _) = live_view(app, &install);
        view.update(app, |view, cx| {
            view.viewport = (800.0, 600.0);
            view.scroll_by(0.0, -100_000.0, cx);
            let max_y = (view.doc_size.1 - view.geom.twips_of(600.0)).max(0);
            assert_eq!(view.scroll.1, max_y, "scroll clamps at the bottom");
            view.scroll_by(0.0, 1_000_000.0, cx);
            assert_eq!(view.scroll.1, 0, "scroll clamps at the top");
            assert!(view.doc_size.0 > 0 && view.doc_size.1 > 0, "the size loads");

            let geom = view.geom;
            let side = geom.tile_pixels() as usize;
            let painted = |generation: u64| {
                Ok(crate::Tile {
                    generation,
                    pixels: vec![0u8; side * side * 4],
                    rtl: false,
                })
            };
            view.finish_tile((0, 0), geom, painted(0), cx);
            assert_eq!(view.tile_count(), 1, "a current tile lands");
            view.apply_batch(
                crate::Events {
                    generation: 5,
                    all: true,
                    rects: Vec::new(),
                    ..crate::Events::default()
                },
                None,
                cx,
            );
            assert_eq!(view.tile_count(), 0, "an all batch outdates the grid");
            assert_eq!(view.tiles.len(), 1, "the old image shows until its repaint");
            view.finish_tile((0, 0), geom, painted(4), cx);
            assert_eq!(view.tile_count(), 0, "a stale tile never lands");
            view.finish_tile((0, 0), geom, painted(5), cx);
            assert_eq!(view.tile_count(), 1, "a fresh tile lands again");
            view.apply_batch(
                crate::Events {
                    generation: 6,
                    all: false,
                    rects: vec![(100, 100, 50, 50)],
                    ..crate::Events::default()
                },
                None,
                cx,
            );
            assert_eq!(
                view.tile_count(),
                0,
                "a rect batch outdates intersecting tiles"
            );
            view.finish_tile((0, 0), geom, painted(6), cx);
            let bounds = Bounds {
                origin: point(px(0.0), px(0.0)),
                size: size(px(255.0), px(255.0)),
            };
            let whole = view.prepare(bounds).tiles.len();
            assert_eq!(whole, 1, "one tile fills this screen");
            view.finish_tile((3, 3), geom, painted(6), cx);
            view.apply_batch(
                crate::Events {
                    generation: 7,
                    all: false,
                    rects: vec![(284, 1418, 3715, 551)],
                    ..crate::Events::default()
                },
                None,
                cx,
            );
            assert!(!view.tiles[&(3, 3)].stale, "a distant tile stays current");
            assert!(
                view.tiles[&(0, 0)].stale,
                "the dirty tile waits for its repaint"
            );
            let painted = view.prepare(bounds);
            assert_eq!(painted.tiles.len(), whole, "the stale screen still paints");
            assert!(
                view.fetching.contains(&(0, 0)),
                "and their repaint is asked"
            );
        });
    });
}

#[test]
fn scroll_stays_inside_after_shrink_zoom_and_resize() {
    let Some(install) = crate::client::tests::install() else {
        eprintln!("SKIP: no pinned LOK build");
        return;
    };
    let cx = gpui::TestAppContext::single();
    cx.update(|app| {
        let (view, _) = live_view(app, &install);
        view.update(app, |view, cx| {
            let bottom =
                |view: &LokView| (view.doc_size.1 - view.geom.twips_of(view.viewport.1)).max(0);
            view.viewport = (800.0, 600.0);
            {
                let mut worker = view.worker.lock().expect("the worker lock");
                for _ in 0..80 {
                    worker.post_key(&view.doc, 0, 1280).expect("Return posts");
                }
            }
            let batch = |generation| crate::Events {
                generation,
                all: true,
                ..crate::Events::default()
            };
            let opened = view.doc_size;
            let measured = super::measure(&view.worker, &view.doc);
            view.apply_batch(batch(1), Some(measured), cx);
            let grown = view.doc_size;
            assert!(
                grown.1 > opened.1,
                "the document grew: {opened:?} to {grown:?}"
            );
            view.scroll_by(0.0, -1_000_000.0, cx);
            assert_eq!(view.scroll.1, bottom(view), "scrolled to the grown bottom");
            {
                let mut worker = view.worker.lock().expect("the worker lock");
                worker
                    .run(&view.doc, "edit.select_all", &[])
                    .expect("select all");
                worker.cut(&view.doc).expect("the cut runs");
            }
            let measured = super::measure(&view.worker, &view.doc);
            view.apply_batch(batch(2), Some(measured), cx);
            assert!(
                view.doc_size.1 < grown.1,
                "the document shrank: {:?}",
                view.doc_size
            );
            assert!(view.scroll.1 > 0, "the shrink leaves room to scroll");
            assert_eq!(
                view.scroll.1,
                bottom(view),
                "a shrink pulls the scroll back"
            );

            view.set_zoom(2.0, cx);
            view.scroll_by(0.0, -1_000_000.0, cx);
            view.set_zoom(0.25, cx);
            assert_eq!(
                view.scroll.1,
                bottom(view),
                "a smaller zoom pulls the scroll back"
            );

            view.set_zoom(2.0, cx);
            view.viewport = (800.0, 300.0);
            view.scroll_by(0.0, -1_000_000.0, cx);
            let bounds = Bounds {
                origin: point(px(0.0), px(0.0)),
                size: size(px(800.0), px(1200.0)),
            };
            view.prepare(bounds);
            assert_eq!(
                view.scroll.1,
                bottom(view),
                "a taller viewport pulls the scroll back"
            );
        });
    });
}

#[test]
fn a_moved_cursor_scrolls_into_view_and_a_still_one_does_not() {
    let Some(install) = crate::client::tests::install() else {
        eprintln!("SKIP: no pinned LOK build");
        return;
    };
    let cx = gpui::TestAppContext::single();
    cx.update(|app| {
        let (view, _) = live_view(app, &install);
        view.update(app, |view, cx| {
            view.viewport = (800.0, 200.0);
            let far = Some((1418, view.doc_size.1 - 600, 1, 276));
            let batch = || crate::Events {
                cursor: far,
                ..crate::Events::default()
            };
            view.apply_batch(batch(), None, cx);
            assert!(view.scroll.1 > 0, "the view follows the cursor");
            view.scroll_by(0.0, 1_000_000.0, cx);
            view.apply_batch(batch(), None, cx);
            assert_eq!(view.scroll.1, 0, "a still cursor leaves the scroll alone");
        });
    });
}

#[test]
fn a_closing_view_hands_over_every_image() {
    let Some(install) = crate::client::tests::install() else {
        eprintln!("SKIP: no pinned LOK build");
        return;
    };
    let cx = gpui::TestAppContext::single();
    cx.update(|app| {
        let (view, _) = live_view(app, &install);
        view.update(app, |view, cx| {
            let side = view.geom.tile_pixels() as usize;
            let tile = |generation| {
                Ok(crate::Tile {
                    generation,
                    pixels: vec![0; side * side * 4],
                    rtl: false,
                })
            };
            let (geom, generation) = (view.geom, view.generation);
            view.finish_tile((0, 0), geom, tile(generation), cx);
            view.finish_tile((0, 0), geom, tile(generation), cx);
            assert_eq!(view.tiles.len(), 1);
            let images = view.retire_all();
            assert!(!images.is_empty(), "the shown and the replaced tile go");
            assert!(
                view.tiles.is_empty() && view.retired.is_empty(),
                "the view keeps none"
            );
        });
    });
}

#[test]
fn zooming_keeps_the_pointed_spot_and_walks_the_steps() {
    let Some(install) = crate::client::tests::install() else {
        eprintln!("SKIP: no pinned LOK build");
        return;
    };
    let cx = gpui::TestAppContext::single();
    cx.update(|app| {
        let (view, _) = live_view(app, &install);
        view.update(app, |view, cx| {
            view.viewport = (800.0, 600.0);
            view.origin = gpui::point(gpui::px(0.0), gpui::px(0.0));
            view.doc_size = (60_000, 80_000);
            view.scroll = (3_000, 9_000);
            view.fit = true;
            let at = gpui::point(gpui::px(300.0), gpui::px(200.0));
            let spot = |view: &LokView| {
                (
                    view.scroll.0 + view.geom.twips_of(300.0),
                    view.scroll.1 + view.geom.twips_of(200.0),
                )
            };
            let before = spot(view);
            view.zoom_at(2.0, Some(at), cx);
            let after = spot(view);
            assert!(
                (before.0 - after.0).abs() <= 1 && (before.1 - after.1).abs() <= 1,
                "{before:?} {after:?}"
            );
            assert!(!view.fitting(), "a chosen zoom ends fitting");
            let middle = |view: &LokView| view.scroll.1 + view.geom.twips_of(300.0);
            let before = middle(view);
            view.set_zoom(1.0, cx);
            assert!(
                (middle(view) - before).abs() <= 1,
                "a page keeps its middle"
            );
            view.zoom_step(true, cx);
            assert_eq!(view.zoom(), 1.25);
            view.zoom_step(false, cx);
            view.zoom_step(false, cx);
            assert_eq!(view.zoom(), 0.8);
            view.set_zoom(9.0, cx);
            assert_eq!(view.zoom(), 4.0, "the most is 400 %");
            view.zoom_step(true, cx);
            assert_eq!(view.zoom(), 4.0);
            view.fit_page(cx);
            assert!(view.fitting());
        });
    });
}

#[test]
fn ctrl_and_a_notch_zoom_one_step_about_the_pointer() {
    let Some(install) = crate::client::tests::install() else {
        eprintln!("SKIP: no pinned LOK build");
        return;
    };
    let cx = gpui::TestAppContext::single();
    cx.update(|app| {
        let (view, _) = live_view(app, &install);
        view.update(app, |view, cx| {
            view.viewport = (800.0, 600.0);
            view.origin = gpui::point(gpui::px(0.0), gpui::px(0.0));
            view.doc_size = (60_000, 80_000);
            view.scroll = (3_000, 9_000);
            view.set_zoom(1.0, cx);
            let at = gpui::point(gpui::px(300.0), gpui::px(200.0));
            let wheel = |modifiers, y| gpui::ScrollEvent {
                position: at,
                delta: gpui::ScrollDelta::Lines(gpui::point(0.0, y)),
                modifiers,
                ..Default::default()
            };
            let other = match cfg!(target_os = "macos") {
                true => gpui::Modifiers {
                    control: true,
                    ..Default::default()
                },
                false => gpui::Modifiers {
                    platform: true,
                    ..Default::default()
                },
            };
            assert!(
                !view.wheel_zoom(&wheel(other, 3.0), cx),
                "only Ctrl, or Cmd on macOS"
            );
            assert_eq!(view.zoom(), 1.0);
            let spot = |view: &LokView| view.scroll.1 + view.geom.twips_of(200.0);
            let before = spot(view);
            assert!(view.wheel_zoom(&wheel(gpui::Modifiers::secondary_key(cx), 3.0), cx));
            assert_eq!(view.zoom(), 1.25, "a three-line notch is one step");
            assert!((spot(view) - before).abs() <= 1, "the pointed spot stays");
            view.wheel_zoom(&wheel(gpui::Modifiers::secondary_key(cx), -1.0), cx);
            view.wheel_zoom(&wheel(gpui::Modifiers::secondary_key(cx), -1.0), cx);
            assert_eq!(view.zoom(), 0.8);
        });
    });
}
