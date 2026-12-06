//! §20: a turned page shows whole, the next one ready.

use super::*;
use super::super::input::Back;

/// A border's reach follows the scale on screen.
#[test]
fn a_held_screen_keeps_its_border_reach() {
    let install = crate::client::tests::install().expect("the real kernel");
    let mut results = Vec::new();
    for (zoom, offset) in [(0.5, 3.5), (1.5, 5.0)] {
        let cx = gpui::TestAppContext::single();
        let (view, bounds) = long_view(&cx, &install);
        let top = cx.update(|app| view.read(app).scroll.1) + 1500;
        let columns = crate::table::Lines { left: 0, right: 240, offset: 1500, inner: vec![], ends: None };
        let rows = crate::table::Lines { left: 0, right: 3000, offset: top, inner: vec![], ends: None };
        let table = crate::table::Table { columns, rows };
        let position = cx.update(|app| view.update(app, |view, _| {
            view.read_borders(Some(table), u64::MAX);
            view.handle_size = px(6.0);
            view.window_point((1500, top + 1500)) + point(px(offset), px(0.0))
        }));
        let before = cx.update(|app| view.update(app, |view, cx| {
            let hit = view.hold_border(position);
            if hit { assert!(view.drop_border(position, cx)); }
            hit
        }));
        let old = cx.update(|app| view.update(app, |view, _| view.prepare(bounds)));
        cx.update(|app| view.update(app, |view, cx| view.set_zoom(zoom, cx)));
        let waiting = cx.update(|app| view.update(app, |view, _| view.prepare(bounds)));
        assert_eq!(drawn(&old), drawn(&waiting), "the same old screen remains visible");
        landed(&cx, &view);
        let after = cx.update(|app| view.update(app, |view, _| {
            assert_eq!(view.drawn().1.zoom, 1.0, "the old scale still shows");
            assert_eq!(view.seen().1.zoom, zoom, "the target is ready, not yet drawn");
            view.hold_border(position)
        }));
        results.push((zoom, offset, before, after));
    }
    assert!(results.iter().all(|(_, _, before, after)| before == after), "{results:?}");
}

/// Prepares frames until one asks for nothing.
fn settle(cx: &gpui::TestAppContext, view: &Entity<LokView>, bounds: Bounds<Pixels>) {
    let deadline = std::time::Instant::now() + crate::client::tests::HANG;
    while std::time::Instant::now() < deadline {
        cx.update(|app| view.update(app, |view, _| _ = view.prepare(bounds)));
        if cx.update(|app| view.read(app).fetching.is_empty()) {
            return;
        }
        cx.run_until_parked();
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    panic!("the lane never rested");
}

/// A long document laid out at 800 by 600.
pub(super) fn long_view(cx: &gpui::TestAppContext, install: &std::path::Path) -> (Entity<LokView>, Bounds<Pixels>) {
    let view = cx.update(|app| live_view(app, install).0);
    cx.update(|app| {
        view.update(app, |view, cx| {
            {
                let mut worker = view.worker.lock().expect("the worker lock");
                for _ in 0..200 {
                    worker.post_key(&view.doc, 0, 1280).expect("Return posts");
                }
            }
            let measured = super::super::measure(&view.worker, &view.doc);
            view.apply_batch(crate::Events { generation: 1, all: true, ..crate::Events::default() }, Some(measured), cx);
            view.viewport = (800.0, 600.0);
        })
    });
    let bounds = Bounds { origin: point(px(0.0), px(0.0)), size: size(px(800.0), px(600.0)) };
    settle(cx, &view, bounds);
    (view, bounds)
}

/// Waits until every tile of the asked screen is in.
pub(super) fn landed(cx: &gpui::TestAppContext, view: &Entity<LokView>) {
    let deadline = std::time::Instant::now() + crate::client::tests::HANG;
    while std::time::Instant::now() < deadline {
        cx.run_until_parked();
        std::thread::sleep(std::time::Duration::from_millis(5));
        let whole = cx.update(|app| {
            let view = view.read(app);
            view.on_screen.iter().all(|key| view.tiles.get(key).is_some_and(|tile| !tile.stale))
        });
        if whole {
            return;
        }
    }
    panic!("the screen never came whole");
}

/// A real change the kernel counts, unseen by the view.
pub(super) fn counted(cx: &gpui::TestAppContext, view: &Entity<LokView>, what: &str) {
    let (worker, doc, seen) = cx.update(|app| {
        let view = view.read(app);
        (Arc::clone(&view.worker), view.doc.clone(), view.generation)
    });
    let mut worker = worker.lock().expect("the worker lock");
    worker.post_key(&doc, 0, 1280).expect("Return posts");
    let deadline = std::time::Instant::now() + crate::client::tests::HANG;
    // Polls the kernel's count; gpui stays unticked.
    while worker.state(&doc).expect("the state reads").1 <= seen {
        assert!(std::time::Instant::now() < deadline, "{what}: the kernel never counted the change");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

/// Each drawn tile's place and image address.
fn drawn(painted: &super::super::render::Painted) -> Vec<(Bounds<Pixels>, usize)> {
    painted.tiles.iter().map(|(place, image, _)| (*place, Arc::as_ptr(image) as usize)).collect()
}

#[test]
fn a_jump_keeps_the_whole_old_screen_until_the_new_one_is_whole() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let cx = gpui::TestAppContext::single();
    let (view, bounds) = long_view(&cx, &install);
    cx.update(|app| view.update(app, |view, _| view.selection = vec![(1500, view.scroll.1 + 3000, 3000, 300)]));
    let before = cx.update(|app| view.update(app, |view, _| view.prepare(bounds)));
    assert!(!before.tiles.is_empty(), "a whole first screen");
    assert!(!before.selection.is_empty(), "the selection shows on it");
    let spot = point(px(100.0), px(100.0));
    let under = |cx: &gpui::TestAppContext| cx.update(|app| view.read(app).doc_point(spot));
    let old = under(&cx);
    let caret = cx.update(|app| view.read(app).cursor_bounds());
    assert!(caret.is_some(), "the caret shows on the first screen");
    // A selected object and a table on the old screen.
    let top = cx.update(|app| view.read(app).scroll.1) + 1500;
    let frame = (1500, top, 3000, 1500);
    let line = |at: i32| crate::table::Line { position: at, min: 0, max: 6000, hidden: false };
    let span = |offset, inner| crate::table::Lines { left: 0, right: 6000, offset, inner, ends: None };
    let table = crate::table::Table { columns: span(1500, vec![line(3000)]), rows: span(top + 3000, vec![]) };
    cx.update(|app| view.update(app, |view, _| view.read_borders(Some(table), u64::MAX)));
    let corner = cx.update(|app| view.read(app).window_point((4500, top + 1500)));
    let border = cx.update(|app| view.read(app).window_point((4500, top + 4500)));
    cx.update(|app| view.update(app, |view, _| view.scroll.1 = view.extent().1 / 2));
    assert_eq!(under(&cx), old, "read before the next paint, it maps the same");
    let waiting = cx.update(|app| view.update(app, |view, _| view.prepare(bounds)));
    assert_eq!(drawn(&waiting), drawn(&before), "the old screen stays, every tile in place");
    assert_eq!(waiting.pages, before.pages, "its pages stay with it");
    assert_eq!(under(&cx), old, "a click lands on the screen it sees");
    assert_eq!(cx.update(|app| view.read(app).cursor_bounds()), caret, "the caret stays with it");
    assert_eq!(waiting.selection, before.selection, "so does the selection");
    landed(&cx, &view);
    assert_eq!(under(&cx), old, "every tile in, not yet drawn: clicks keep the old screen");
    assert_eq!(cx.update(|app| view.read(app).cursor_bounds()), caret, "so does the caret");
    cx.update(|app| {
        view.update(app, |view, _| {
            // Any kernel batch replaces the graphic.
            (view.graphic, view.handle_size) = (Some(frame), px(6.0));
            assert!(view.grab(corner), "and the handle where it shows");
            view.grip = None;
            assert!(view.hold_border(border), "and the table border");
        })
    });
    let after = cx.update(|app| view.update(app, |view, _| view.prepare(bounds)));
    assert_ne!(drawn(&after), drawn(&before), "the next frame shows the new screen");
    let next = cx.update(|app| view.update(app, |view, _| view.prepare(bounds)));
    assert_eq!((&after.pages, drawn(&after)), (&next.pages, drawn(&next)), "the first new frame is already the new screen");
    let shown = cx.update(|app| view.read(app).on_screen.len());
    assert_eq!(after.tiles.len(), shown, "the new screen comes whole");
    assert_ne!(under(&cx), old, "then clicks land on the new one");
    assert!(after.selection.is_empty(), "the old screen's selection lies off it");
    let old: HashSet<usize> = drawn(&before).into_iter().map(|(_, at)| at).collect();
    assert!(drawn(&after).iter().all(|(_, at)| !old.contains(at)), "and none of the old screen");
}

#[test]
fn a_zoomed_sheet_maps_by_the_screen_it_holds() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let mut cx = gpui::TestAppContext::single();
    let (view, geometry) = super::large::far_down(&mut cx, &install);
    let bounds = Bounds { origin: point(px(0.0), px(0.0)), size: size(px(800.0), px(600.0)) };
    cx.update(|app| view.update(app, |view, cx| view.set_frozen((0, geometry.rows.start(5)), cx)));
    settle(&cx, &view, bounds);
    let mid = point(px(400.0), px(300.0));
    let row = cx.update(|app| geometry.rows.at(view.read(app).doc_point(mid).1));
    let (x, y, w, h) = super::large::cell(&geometry, 1, row);
    let centre = (x + w / 2, y + h / 2);
    // Either side of the frozen rows' edge.
    let edge = cx.update(|app| view.read(app).window_point((x, geometry.rows.start(5))));
    let (above, below) = (edge - point(px(0.0), px(0.5)), edge + point(px(0.0), px(0.5)));
    let shown = |cx: &gpui::TestAppContext| {
        cx.update(|app| {
            let view = view.read(app);
            let rows = |at| geometry.rows.at(view.doc_point(at).1);
            (view.window_point(centre), view.is_visible((x, y, w, h)), rows(mid), (rows(above), rows(below)), view.scrolled_start())
        })
    };
    cx.update(|app| view.update(app, |view, _| view.selection = vec![(x, y, w, h)]));
    let before = cx.update(|app| view.update(app, |view, _| view.prepare(bounds)));
    let seen = shown(&cx);
    assert!(seen.1 && seen.3.0 == 4 && seen.3.1 > 4 && !before.selection.is_empty(), "the selected cell shows below the frozen rows");
    cx.update(|app| view.update(app, |view, cx| view.set_zoom(0.8, cx)));
    assert_eq!(shown(&cx), seen, "headers read before the canvas prepares");
    let waiting = cx.update(|app| view.update(app, |view, _| view.prepare(bounds)));
    assert_eq!(drawn(&waiting), drawn(&before), "the old screen stays");
    assert_eq!(shown(&cx), seen, "cells, clicks, panes and headers map by it");
    assert_eq!(waiting.selection, before.selection, "the selection stays on its cell");
    let scroll = cx.update(|app| {
        view.update(app, |view, _| {
            let scroll = view.scroll().1;
            view.keep_scroll(|_| {});
            (scroll, view.scroll().1)
        })
    });
    assert!(scroll.0.abs_diff(scroll.1) < 100, "a rescale keeps the view's own start: {scroll:?}");
    cx.update(|app| {
        view.update(app, |view, _| {
            for kind in [0, 1] {
                view.mouse(kind, seen.0, 1, 1, &gpui::Modifiers::default());
            }
        })
    });
    let want = format!("B{}", row + 1);
    assert_eq!(super::large::selected(&view, &mut cx, &want), want, "a click picks the cell it shows");
}

#[test]
fn a_move_retries_a_failed_tile_and_holds_for_every_reader() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let cx = gpui::TestAppContext::single();
    let (view, bounds) = long_view(&cx, &install);
    cx.update(|app| view.update(app, |view, _| view.scroll.1 = 12 * TILE_TWIPS));
    settle(&cx, &view, bounds);
    let keys = |cx: &gpui::TestAppContext| cx.update(|app| view.read(app).on_screen.iter().copied().collect::<HashSet<_>>());
    let screen = keys(&cx);
    // A shown tile failed to repaint and stays stale.
    cx.update(|app| {
        view.update(app, |view, _| {
            let key = view.on_screen[0];
            view.tiles.get_mut(&key).expect("a shown tile").stale = true;
            view.failed.insert((key, view.generation));
        })
    });
    let before = cx.update(|app| view.update(app, |view, _| view.prepare(bounds)));
    assert_eq!(before.tiles.len(), screen.len(), "the stale tile still shows");
    let spot = (1500, 12 * TILE_TWIPS + 3000);
    let at = |cx: &gpui::TestAppContext| cx.update(|app| view.read(app).window_point(spot));
    let old = at(&cx);
    cx.update(|app| view.update(app, |view, _| view.scroll.1 += 300));
    assert_eq!(at(&cx), old, "read before the canvas, the move waits for the retry");
    let waiting = cx.update(|app| view.update(app, |view, _| view.prepare(bounds)));
    assert_eq!(cx.update(|app| view.read(app).scroll().1), 12 * TILE_TWIPS + 300, "the view moved");
    assert_eq!(keys(&cx), screen, "the same tiles cover the moved screen");
    assert_eq!(drawn(&waiting), drawn(&before), "the canvas holds the old screen");
    assert_eq!(at(&cx), old, "and maps by it");
}

#[test]
fn the_heading_follows_up_and_down_moves_only() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let cx = gpui::TestAppContext::single();
    let (view, bounds) = long_view(&cx, &install);
    let at = |y: i32, width: f32| {
        cx.update(|app| {
            view.update(app, |view, _| {
                view.scroll.1 = y;
                let bounds = Bounds { size: size(px(width), bounds.size.height), ..bounds };
                _ = view.prepare(bounds);
                view.heading
            })
        })
    };
    at(0, 800.0);
    assert_eq!(at(7680, 800.0), 1, "down");
    assert_eq!(at(3840, 800.0), -1, "up");
    assert_eq!(at(3840, 700.0), -1, "a narrower window keeps the heading");
    assert_eq!(at(9000, 700.0), 1, "down again");
}

#[test]
fn the_next_screen_paints_ahead_and_old_jobs_are_skipped() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let cx = gpui::TestAppContext::single();
    let (view, bounds) = long_view(&cx, &install);
    cx.update(|app| {
        let view = view.read(app);
        let bottom = view.on_screen.iter().map(|key| key.1).max().expect("a screen");
        assert!(view.tiles.contains_key(&(0, bottom + 1)), "the next screen is painted ahead");
    });
    cx.update(|app| view.update(app, |view, _| _ = view.prepare(bounds)));
    assert!(cx.update(|app| view.read(app).fetching.is_empty()), "a whole screen with its next one asks nothing");
    let far = (0, 400);
    cx.update(|app| view.update(app, |view, _| view.request_tile(far)));
    cx.run_until_parked();
    cx.update(|app| {
        let view = view.read(app);
        assert!(!view.tiles.contains_key(&far) && view.fetching.is_empty(), "a job nobody waits for is skipped");
    });
}

#[test]
fn a_hidden_view_drops_its_queued_screen() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let cx = gpui::TestAppContext::single();
    let (view, bounds) = long_view(&cx, &install);
    // One frame asks for the screen; then its tab hides.
    cx.update(|app| {
        view.update(app, |view, cx| {
            view.invalidate(cx);
            _ = view.prepare(bounds);
            assert!(!view.fetching.is_empty(), "the screen is queued");
            view.hide();
        })
    });
    cx.run_until_parked();
    cx.update(|app| {
        let view = view.read(app);
        assert!(view.fetching.is_empty() && view.tiles.values().all(|tile| tile.stale), "nothing paints behind");
    });
    settle(&cx, &view, bounds);
    cx.update(|app| {
        let view = view.read(app);
        let fresh = view.on_screen.iter().all(|key| view.tiles.get(key).is_some_and(|tile| !tile.stale));
        assert!(fresh, "shown again, the screen paints");
    });
}

#[test]
fn an_edit_is_timed_by_the_first_whole_fresh_screen() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let cx = gpui::TestAppContext::single();
    let (view, bounds) = long_view(&cx, &install);
    let frame = |cx: &gpui::TestAppContext| {
        cx.update(|app| {
            view.update(app, |view, _| {
                // As the canvas: a shown generation times edits.
                let shows = view.prepare(bounds).shows;
                view.clock.painted(shows, false);
                if shows.is_some() {
                    view.clock.first_drawn();
                }
                (shows, view.clock.waiting())
            })
        })
    };
    let generation = cx.update(|app| view.read(app).generation);
    assert_eq!(frame(&cx).0, Some(generation), "a settled screen shows its generation");
    cx.update(|app| {
        view.update(app, |view, _| {
            let far = view.tiles.keys().copied().find(|key| !view.on_screen.contains(key)).expect("a tile ahead");
            view.tiles.get_mut(&far).expect("the tile").stale = true;
        })
    });
    assert_eq!(frame(&cx).0, Some(generation), "an off-screen stale tile leaves the screen whole");
    cx.update(|app| {
        view.update(app, |view, _| {
            crate::client::tests::click(&mut view.worker.lock().expect("the worker lock"), &view.doc, 1500, 1500);
            view.commit(None, "7");
        })
    });
    let held = || cx.update(|app| super::super::off::held(&view.read(app).worker));
    // Background work waits for the key's screen (R15.36).
    assert!(held(), "the sent key holds its own worker's background work");
    // The key lands; its screen comes whole, undrawn.
    let mut ready = None;
    let deadline = std::time::Instant::now() + crate::client::tests::HANG;
    while std::time::Instant::now() < deadline {
        cx.run_until_parked();
        std::thread::sleep(std::time::Duration::from_millis(5));
        ready = cx.update(|app| {
            view.update(app, |view, _| {
                _ = view.prepare(bounds);
                let whole = view.on_screen.iter().all(|key| view.tiles.get(key).is_some_and(|tile| !tile.stale));
                view.clock.awaited().first().copied().flatten().filter(|_| whole && view.fetching.is_empty())
            })
        });
        if ready.is_some() {
            break;
        }
    }
    let shows = ready.expect("the key landed and its screen came whole");
    assert!(held(), "the landed, undrawn key still holds");
    // A recovery point's repaint: every tile stale, no notice.
    cx.update(|app| view.update(app, |view, cx| view.invalidate(cx)));
    assert_eq!(frame(&cx), (None, true), "a stale screen times nothing");
    assert!(held(), "a stale screen keeps the hold");
    let mut timed = false;
    let deadline = std::time::Instant::now() + crate::client::tests::HANG;
    while std::time::Instant::now() < deadline {
        cx.run_until_parked();
        std::thread::sleep(std::time::Duration::from_millis(5));
        let (drawn, waiting) = frame(&cx);
        if !waiting {
            assert!(drawn.is_some_and(|drawn| drawn >= shows), "timed by a screen at {shows} or later");
            timed = true;
            break;
        }
    }
    assert!(timed, "the fresh screen times the key");
    assert!(!held(), "the drawn key lets background work go");
}

#[test]
fn a_whole_screen_wider_than_the_page_is_seen() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let cx = gpui::TestAppContext::single();
    let (view, _) = long_view(&cx, &install);
    // The shown area runs past the page.
    let wide = Bounds { origin: point(px(0.0), px(0.0)), size: size(px(2000.0), px(1200.0)) };
    settle(&cx, &view, wide);
    landed(&cx, &view);
    let blind = cx.update(|app| {
        let view = view.read(app);
        assert!(view.geom.twips_of(2000.0) > view.extent().0, "the window is wider than the page");
        let mut worker = view.worker.lock().expect("the worker lock");
        worker.state(&view.doc).expect("the state").2
    });
    assert!(!blind, "a whole screen sees the next edit's invalidations");
}

#[test]
fn page_keys_turn_parts_like_up_and_down() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let cx = gpui::TestAppContext::single();
    cx.update(|app| {
        let (view, _) = live_view(app, &install);
        view.update(app, |view, _| {
            let key = |name: &'static str| gpui::Keystroke::parse(name).expect("a keystroke");
            assert!(!view.turn_key(&key("pagedown")), "a text document keeps its keys");
            view.turn_parts();
            for name in ["pagedown", "pageup", "down", "up"] {
                assert!(view.turn_key(&key(name)), "{name} turns, not the kernel's key");
            }
        });
    });
}

/// No frame or report until the shown tiles land.
#[test]
fn a_kernel_change_repaints_and_reports_once_its_shown_tiles_land() {
    let install = crate::client::tests::install().expect("the real kernel");
    let cx = gpui::TestAppContext::single();
    let (view, _) = long_view(&cx, &install);
    let (notified, reported) = (std::rc::Rc::new(std::cell::Cell::new(0)), std::rc::Rc::new(std::cell::Cell::new(0)));
    let (frames, reports) = (std::rc::Rc::clone(&notified), std::rc::Rc::clone(&reported));
    cx.update(|app| {
        app.observe(&view, move |_, _| frames.set(frames.get() + 1)).detach();
        app.subscribe(&view, move |_, _: &Reported, _| reports.set(reports.get() + 1)).detach();
    });
    // Tiles carry the kernel's count: it must reach the batch's.
    counted(&cx, &view, "a kernel change");
    cx.update(|app| view.update(app, |view, cx| {
        let (kx, ky) = view.on_screen[0];
        let rect = (kx * TILE_TWIPS, ky * TILE_TWIPS, TILE_TWIPS, TILE_TWIPS);
        view.apply_batch(crate::Events { generation: view.generation + 1, rects: vec![rect], ..crate::Events::default() }, None, cx);
        assert!(view.fetching.contains(&(kx, ky)), "the shown tile is asked for at once");
    }));
    assert_eq!((notified.get(), reported.get()), (0, 0), "no frame and no report while the tile is on its way");
    landed(&cx, &view);
    assert!(notified.get() > 0 && reported.get() > 0, "the landed tile repaints and reports: {notified:?} {reported:?}");
}

/// A landed key waits for its batch and tiles.
#[test]
fn an_input_landing_before_its_batch_repaints_and_reports_once_its_tiles_land() {
    let install = crate::client::tests::install().expect("the real kernel");
    let cx = gpui::TestAppContext::single();
    let (view, _) = long_view(&cx, &install);
    let (notified, reported) = (std::rc::Rc::new(std::cell::Cell::new(0)), std::rc::Rc::new(std::cell::Cell::new(0)));
    let (frames, reports) = (std::rc::Rc::clone(&notified), std::rc::Rc::clone(&reported));
    cx.update(|app| {
        app.observe(&view, move |_, _| frames.set(frames.get() + 1)).detach();
        app.subscribe(&view, move |_, _: &Reported, _| reports.set(reports.get() + 1)).detach();
    });
    counted(&cx, &view, "an input before its batch");
    let (generation, rect) = cx.update(|app| view.update(app, |view, cx| {
        let (kx, ky) = view.on_screen[0];
        // The batch lags the input's invalidations.
        let read = Some((view.doc.rev + 1, view.generation + 1, view.heard.0));
        let input = super::super::lane::Landed::Input(view.sent, true, None, (Ok(None), read, Ok(None)));
        view.take_landed(vec![input], cx);
        assert!(view.fetching.is_empty(), "no batch, so no tile asked yet");
        (view.generation + 1, (kx * TILE_TWIPS, ky * TILE_TWIPS, TILE_TWIPS, TILE_TWIPS))
    }));
    assert_eq!((notified.get(), reported.get()), (0, 0), "no frame and no report before the input's batch");
    cx.update(|app| view.update(app, |view, cx| {
        view.apply_batch(crate::Events { generation, rects: vec![rect], ..crate::Events::default() }, None, cx);
    }));
    assert_eq!((notified.get(), reported.get()), (0, 0), "nor while its tile is on its way");
    landed(&cx, &view);
    assert!(notified.get() > 0 && reported.get() > 0, "the landed tile repaints and reports: {notified:?} {reported:?}");
}

/// An old part's tile never ends the switch timer.
#[test]
fn an_old_part_s_tile_does_not_mark_the_switch_landed() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let cx = gpui::TestAppContext::single();
    let (view, bounds) = long_view(&cx, &install);
    settle(&cx, &view, bounds);
    cx.update(|app| view.update(app, |view, cx| {
        use super::super::lane::{Job, Landed};
        let (key, geom, part) = (view.on_screen[0], view.geom, view.part);
        let side = geom.tile_pixels();
        let tile = |generation| crate::Tile { pixels: vec![255u8; (side * side * 4) as usize], generation };
        // The last move already logged its first tile.
        view.landed = true;
        let asked = std::time::Instant::now();
        view.show_part(part);
        // Painted before the switch, landing before its answer.
        view.take_landed(vec![Landed::Tile(Job { key, geom }, Ok(tile(view.generation)))], cx);
        assert!(view.switching.is_some(), "the old part's tile took the switch's timer");
        let answer = super::super::lane::switched(Some(part), &Ok(Some(Back::Sheet(part + 1, part))));
        view.take_landed(vec![Landed::Input(view.sent, false, answer.then_some(asked), (Ok(None), None, Ok(None)))], cx);
        assert!(view.filling.is_some_and(|since| since >= asked) && !view.landed, "the switch arms the timer");
        view.take_landed(vec![Landed::Tile(Job { key, geom }, Ok(tile(view.generation)))], cx);
        assert!(view.landed, "the new part's tile marks landed");
    }));
}

/// Two quick switches: only the last one's answer times.
#[test]
fn a_superseded_switch_s_answer_does_not_time_the_last() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let cx = gpui::TestAppContext::single();
    let (view, bounds) = long_view(&cx, &install);
    settle(&cx, &view, bounds);
    cx.update(|app| view.update(app, |view, cx| {
        use super::super::lane::{Job, Landed};
        let (key, geom, part) = (view.on_screen[0], view.geom, view.part);
        let side = geom.tile_pixels();
        let tile = |generation| crate::Tile { pixels: vec![255u8; (side * side * 4) as usize], generation };
        let answer = |seq| Landed::Input(seq, false, Some(std::time::Instant::now()), (Ok(None), None, Ok(None)));
        (view.filling, view.landed) = (Some(std::time::Instant::now()), false);
        view.show_part(part);
        let first = view.sent;
        let asked = std::time::Instant::now();
        view.show_part(part);
        view.take_landed(vec![answer(first)], cx);
        view.take_landed(vec![Landed::Tile(Job { key, geom }, Ok(tile(view.generation)))], cx);
        assert!(view.landed && view.passed.is_none(), "the middle part's tile times its own switch");
        view.take_landed(vec![answer(view.sent)], cx);
        assert!(view.filling.is_some_and(|since| since >= asked) && !view.landed, "timed from the last ask");
        view.take_landed(vec![Landed::Tile(Job { key, geom }, Ok(tile(view.generation)))], cx);
        assert!(view.landed, "the last part's tile marks landed");
    }));
}

/// A switch the kernel did not make times nothing.
#[test]
fn a_switch_that_did_not_happen_times_nothing() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let cx = gpui::TestAppContext::single();
    let (view, bounds) = long_view(&cx, &install);
    settle(&cx, &view, bounds);
    cx.update(|app| view.update(app, |view, cx| {
        use super::super::lane::{Job, Landed};
        let (key, geom, part) = (view.on_screen[0], view.geom, view.part);
        let side = geom.tile_pixels();
        let tile = |generation| crate::Tile { pixels: vec![255u8; (side * side * 4) as usize], generation };
        (view.filling, view.landed) = (Some(std::time::Instant::now()), false);
        // A gone part: the kernel answers the kept one.
        view.show_part(part + 1);
        let kept = Ok(Some(Back::Sheet(part, part)));
        assert!(!super::super::lane::switched(Some(part + 1), &kept), "the kept part is no switch");
        view.take_landed(vec![Landed::Input(view.sent, false, None, (kept, None, Ok(None)))], cx);
        assert_eq!(view.part, part, "the kept part shows");
        assert!(view.switching.is_none() && view.landed, "no timer for a part not shown");
        // The next frame refills the kept part's stale tiles.
        view.reveal_if_whole();
        view.take_landed(vec![Landed::Tile(Job { key, geom }, Ok(tile(view.generation)))], cx);
        assert!(view.landed, "its tile is no first tile");
    }));
}

/// Asking the shown part again switches nothing.
#[test]
fn asking_the_shown_part_switches_nothing() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let cx = gpui::TestAppContext::single();
    let (view, bounds) = long_view(&cx, &install);
    settle(&cx, &view, bounds);
    cx.update(|app| view.update(app, |view, cx| {
        use super::super::lane::Landed;
        let part = view.part;
        view.landed = true;
        // A right click on the shown sheet's tab.
        view.show_part(part);
        let back = Ok(Some(Back::Sheet(part, part)));
        assert!(!super::super::lane::switched(Some(part), &back), "the same part is no switch");
        let generation = view.generation;
        view.take_landed(vec![Landed::Input(view.sent, false, None, (back, None, Ok(None)))], cx);
        assert_eq!(view.generation, generation, "the shown tiles stay");
        assert!(view.filling.is_none() && view.landed && view.switching.is_none(), "nothing is timed");
    }));
}

/// A same-part ask behind a switch leaves the switch timed.
#[test]
fn a_same_part_ask_behind_a_switch_times_the_switch() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let cx = gpui::TestAppContext::single();
    let (view, bounds) = long_view(&cx, &install);
    settle(&cx, &view, bounds);
    cx.update(|app| view.update(app, |view, cx| {
        use super::super::lane::{Job, Landed};
        let (key, geom, part) = (view.on_screen[0], view.geom, view.part);
        let side = geom.tile_pixels();
        let tile = |generation| crate::Tile { pixels: vec![255u8; (side * side * 4) as usize], generation };
        view.landed = true;
        let asked = std::time::Instant::now();
        view.show_part(part + 1);
        let first = view.sent;
        // Right click on the new tab mid-switch.
        view.show_part(part + 1);
        let switch = Ok(Some(Back::Sheet(part, part + 1)));
        let at = super::super::lane::switched(Some(part + 1), &switch).then_some(asked);
        view.take_landed(vec![Landed::Input(first, false, at, (switch, None, Ok(None)))], cx);
        assert!(view.switching.is_some() && view.filling.is_none(), "the right click is still out");
        let stay = Ok(Some(Back::Sheet(part + 1, part + 1)));
        let none = super::super::lane::switched(Some(part + 1), &stay).then_some(asked);
        view.take_landed(vec![Landed::Input(view.sent, false, none, (stay, None, Ok(None)))], cx);
        assert!(view.filling.is_some_and(|since| since == asked) && !view.landed, "the switch is timed");
        view.take_landed(vec![Landed::Tile(Job { key, geom }, Ok(tile(view.generation)))], cx);
        assert!(view.landed, "its tile marks landed");
    }));
}

/// A same-part ask after a switch landed keeps its timing.
#[test]
fn a_same_part_ask_after_a_switch_keeps_its_timing() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let cx = gpui::TestAppContext::single();
    let (view, bounds) = long_view(&cx, &install);
    settle(&cx, &view, bounds);
    cx.update(|app| view.update(app, |view, cx| {
        use super::super::lane::{Job, Landed};
        let (key, geom, part) = (view.on_screen[0], view.geom, view.part);
        let side = geom.tile_pixels();
        let tile = |generation| crate::Tile { pixels: vec![255u8; (side * side * 4) as usize], generation };
        view.landed = true;
        let asked = std::time::Instant::now();
        view.show_part(part + 1);
        let switch = Ok(Some(Back::Sheet(part, part + 1)));
        let at = super::super::lane::switched(Some(part + 1), &switch).then_some(asked);
        view.take_landed(vec![Landed::Input(view.sent, false, at, (switch, None, Ok(None)))], cx);
        let since = view.filling;
        assert!(since.is_some() && !view.landed, "the switch is timed");
        // Right click on the new tab before its first tile.
        view.show_part(part + 1);
        let stay = Ok(Some(Back::Sheet(part + 1, part + 1)));
        view.take_landed(vec![Landed::Input(view.sent, false, None, (stay, None, Ok(None)))], cx);
        assert!(view.filling == since && !view.landed, "the right click keeps the timing");
        view.take_landed(vec![Landed::Tile(Job { key, geom }, Ok(tile(view.generation)))], cx);
        assert!(view.landed, "its tile marks landed");
        // Again, its first tile ahead of the right click's answer.
        view.landed = true;
        view.show_part(part);
        let back = Ok(Some(Back::Sheet(part + 1, part)));
        let at = super::super::lane::switched(Some(part), &back).then_some(std::time::Instant::now());
        view.take_landed(vec![Landed::Input(view.sent, false, at, (back, None, Ok(None)))], cx);
        assert!(view.filling.is_some() && !view.landed, "the switch back is timed");
        view.show_part(part);
        view.take_landed(vec![Landed::Tile(Job { key, geom }, Ok(tile(view.generation)))], cx);
        assert!(view.landed, "the tile painted before the right click's answer counts");
        let stay = Ok(Some(Back::Sheet(part, part)));
        view.take_landed(vec![Landed::Input(view.sent, false, None, (stay, None, Ok(None)))], cx);
        assert!(view.landed && view.switching.is_none(), "the answer changes nothing");
    }));
}

/// Re-showing at the same place resends visible.
#[test]
fn reshowing_at_the_same_place_resends_visible() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let cx = gpui::TestAppContext::single();
    let (view, bounds) = long_view(&cx, &install);
    settle(&cx, &view, bounds);
    cx.update(|app| view.update(app, |view, _| {
        let before = view.sent;
        view.hide();
        assert!(view.shown.is_none(), "hiding clears the shown area");
        view.prepare(bounds);
        assert!(view.shown.is_some(), "reshowing records the visible area");
        assert_eq!(view.sent, before + 1, "reshowing sends one eager visible area");
    }));
}
