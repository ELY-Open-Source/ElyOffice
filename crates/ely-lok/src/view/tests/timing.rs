//! §20: a change reports once its shown tiles land.

use super::super::input::Back;
use super::reveal::{counted, landed, long_view, settle};
use super::*;

/// No frame or report until the shown tiles land.
#[test]
fn a_kernel_change_repaints_and_reports_once_its_shown_tiles_land() {
    let install = crate::client::tests::install().expect("the real kernel");
    let cx = gpui::TestAppContext::single();
    let (view, _) = long_view(&cx, &install);
    let (notified, reported) = (
        std::rc::Rc::new(std::cell::Cell::new(0)),
        std::rc::Rc::new(std::cell::Cell::new(0)),
    );
    let (frames, reports) = (std::rc::Rc::clone(&notified), std::rc::Rc::clone(&reported));
    cx.update(|app| {
        app.observe(&view, move |_, _| frames.set(frames.get() + 1))
            .detach();
        app.subscribe(&view, move |_, _: &Reported, _| {
            reports.set(reports.get() + 1)
        })
        .detach();
    });
    // Tiles carry the kernel's count: it must reach the batch's.
    counted(&cx, &view, "a kernel change");
    cx.update(|app| {
        view.update(app, |view, cx| {
            let (kx, ky) = view.on_screen[0];
            let rect = (kx * TILE_TWIPS, ky * TILE_TWIPS, TILE_TWIPS, TILE_TWIPS);
            view.apply_batch(
                crate::Events {
                    generation: view.generation + 1,
                    rects: vec![rect],
                    ..crate::Events::default()
                },
                None,
                cx,
            );
            assert!(
                view.fetching.contains(&(kx, ky)),
                "the shown tile is asked for at once"
            );
        })
    });
    assert_eq!(
        (notified.get(), reported.get()),
        (0, 0),
        "no frame and no report while the tile is on its way"
    );
    landed(&cx, &view);
    assert!(
        notified.get() > 0 && reported.get() > 0,
        "the landed tile repaints and reports: {notified:?} {reported:?}"
    );
}

/// A landed key waits for its batch and tiles.
#[test]
fn an_input_landing_before_its_batch_repaints_and_reports_once_its_tiles_land() {
    let install = crate::client::tests::install().expect("the real kernel");
    let cx = gpui::TestAppContext::single();
    let (view, _) = long_view(&cx, &install);
    let (notified, reported) = (
        std::rc::Rc::new(std::cell::Cell::new(0)),
        std::rc::Rc::new(std::cell::Cell::new(0)),
    );
    let (frames, reports) = (std::rc::Rc::clone(&notified), std::rc::Rc::clone(&reported));
    cx.update(|app| {
        app.observe(&view, move |_, _| frames.set(frames.get() + 1))
            .detach();
        app.subscribe(&view, move |_, _: &Reported, _| {
            reports.set(reports.get() + 1)
        })
        .detach();
    });
    counted(&cx, &view, "an input before its batch");
    let (generation, rect) = cx.update(|app| {
        view.update(app, |view, cx| {
            let (kx, ky) = view.on_screen[0];
            // The batch lags the input's invalidations.
            let read = Some((view.doc.rev + 1, view.generation + 1, view.heard.0));
            let input = super::super::lane::Landed::Input(
                view.sent,
                true,
                None,
                (Ok(None), read, Ok(None)),
            );
            view.take_landed(vec![input], cx);
            assert!(view.fetching.is_empty(), "no batch, so no tile asked yet");
            (
                view.generation + 1,
                (kx * TILE_TWIPS, ky * TILE_TWIPS, TILE_TWIPS, TILE_TWIPS),
            )
        })
    });
    assert_eq!(
        (notified.get(), reported.get()),
        (0, 0),
        "no frame and no report before the input's batch"
    );
    cx.update(|app| {
        view.update(app, |view, cx| {
            view.apply_batch(
                crate::Events {
                    generation,
                    rects: vec![rect],
                    ..crate::Events::default()
                },
                None,
                cx,
            );
        })
    });
    assert_eq!(
        (notified.get(), reported.get()),
        (0, 0),
        "nor while its tile is on its way"
    );
    landed(&cx, &view);
    assert!(
        notified.get() > 0 && reported.get() > 0,
        "the landed tile repaints and reports: {notified:?} {reported:?}"
    );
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
    cx.update(|app| {
        view.update(app, |view, cx| {
            use super::super::lane::{Job, Landed};
            let (key, geom, part) = (view.on_screen[0], view.geom, view.part);
            let side = geom.tile_pixels();
            let tile = |generation| crate::Tile {
                pixels: vec![255u8; (side * side * 4) as usize],
                rtl: false,
                generation,
            };
            // The last move already logged its first tile.
            view.landed = true;
            let asked = std::time::Instant::now();
            view.show_part(part);
            // Painted before the switch, landing before its answer.
            view.take_landed(
                vec![Landed::Tile(Job { key, geom }, Ok(tile(view.generation)))],
                cx,
            );
            assert!(
                view.switching.is_some(),
                "the old part's tile took the switch's timer"
            );
            let answer =
                super::super::lane::switched(Some(part), &Ok(Some(Back::Sheet(part + 1, part))));
            view.take_landed(
                vec![Landed::Input(
                    view.sent,
                    false,
                    answer.then_some(asked),
                    (Ok(None), None, Ok(None)),
                )],
                cx,
            );
            assert!(
                view.filling.is_some_and(|since| since >= asked) && !view.landed,
                "the switch arms the timer"
            );
            view.take_landed(
                vec![Landed::Tile(Job { key, geom }, Ok(tile(view.generation)))],
                cx,
            );
            assert!(view.landed, "the new part's tile marks landed");
        })
    });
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
    cx.update(|app| {
        view.update(app, |view, cx| {
            use super::super::lane::{Job, Landed};
            let (key, geom, part) = (view.on_screen[0], view.geom, view.part);
            let side = geom.tile_pixels();
            let tile = |generation| crate::Tile {
                pixels: vec![255u8; (side * side * 4) as usize],
                rtl: false,
                generation,
            };
            let answer = |seq| {
                Landed::Input(
                    seq,
                    false,
                    Some(std::time::Instant::now()),
                    (Ok(None), None, Ok(None)),
                )
            };
            (view.filling, view.landed) = (Some(std::time::Instant::now()), false);
            view.show_part(part);
            let first = view.sent;
            let asked = std::time::Instant::now();
            view.show_part(part);
            view.take_landed(vec![answer(first)], cx);
            view.take_landed(
                vec![Landed::Tile(Job { key, geom }, Ok(tile(view.generation)))],
                cx,
            );
            assert!(
                view.landed && view.passed.is_none(),
                "the middle part's tile times its own switch"
            );
            view.take_landed(vec![answer(view.sent)], cx);
            assert!(
                view.filling.is_some_and(|since| since >= asked) && !view.landed,
                "timed from the last ask"
            );
            view.take_landed(
                vec![Landed::Tile(Job { key, geom }, Ok(tile(view.generation)))],
                cx,
            );
            assert!(view.landed, "the last part's tile marks landed");
        })
    });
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
    cx.update(|app| {
        view.update(app, |view, cx| {
            use super::super::lane::{Job, Landed};
            let (key, geom, part) = (view.on_screen[0], view.geom, view.part);
            let side = geom.tile_pixels();
            let tile = |generation| crate::Tile {
                pixels: vec![255u8; (side * side * 4) as usize],
                rtl: false,
                generation,
            };
            (view.filling, view.landed) = (Some(std::time::Instant::now()), false);
            // A gone part: the kernel answers the kept one.
            view.show_part(part + 1);
            let kept = Ok(Some(Back::Sheet(part, part)));
            assert!(
                !super::super::lane::switched(Some(part + 1), &kept),
                "the kept part is no switch"
            );
            view.take_landed(
                vec![Landed::Input(
                    view.sent,
                    false,
                    None,
                    (kept, None, Ok(None)),
                )],
                cx,
            );
            assert_eq!(view.part, part, "the kept part shows");
            assert!(
                view.switching.is_none() && view.landed,
                "no timer for a part not shown"
            );
            // The next frame refills the kept part's stale tiles.
            view.reveal_if_whole();
            view.take_landed(
                vec![Landed::Tile(Job { key, geom }, Ok(tile(view.generation)))],
                cx,
            );
            assert!(view.landed, "its tile is no first tile");
        })
    });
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
    cx.update(|app| {
        view.update(app, |view, cx| {
            use super::super::lane::Landed;
            let part = view.part;
            view.landed = true;
            // A right click on the shown sheet's tab.
            view.show_part(part);
            let back = Ok(Some(Back::Sheet(part, part)));
            assert!(
                !super::super::lane::switched(Some(part), &back),
                "the same part is no switch"
            );
            let generation = view.generation;
            view.take_landed(
                vec![Landed::Input(
                    view.sent,
                    false,
                    None,
                    (back, None, Ok(None)),
                )],
                cx,
            );
            assert_eq!(view.generation, generation, "the shown tiles stay");
            assert!(
                view.filling.is_none() && view.landed && view.switching.is_none(),
                "nothing is timed"
            );
        })
    });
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
    cx.update(|app| {
        view.update(app, |view, cx| {
            use super::super::lane::{Job, Landed};
            let (key, geom, part) = (view.on_screen[0], view.geom, view.part);
            let side = geom.tile_pixels();
            let tile = |generation| crate::Tile {
                pixels: vec![255u8; (side * side * 4) as usize],
                rtl: false,
                generation,
            };
            view.landed = true;
            let asked = std::time::Instant::now();
            view.show_part(part + 1);
            let first = view.sent;
            // Right click on the new tab mid-switch.
            view.show_part(part + 1);
            let switch = Ok(Some(Back::Sheet(part, part + 1)));
            let at = super::super::lane::switched(Some(part + 1), &switch).then_some(asked);
            view.take_landed(
                vec![Landed::Input(first, false, at, (switch, None, Ok(None)))],
                cx,
            );
            assert!(
                view.switching.is_some() && view.filling.is_none(),
                "the right click is still out"
            );
            let stay = Ok(Some(Back::Sheet(part + 1, part + 1)));
            let none = super::super::lane::switched(Some(part + 1), &stay).then_some(asked);
            view.take_landed(
                vec![Landed::Input(
                    view.sent,
                    false,
                    none,
                    (stay, None, Ok(None)),
                )],
                cx,
            );
            assert!(
                view.filling.is_some_and(|since| since == asked) && !view.landed,
                "the switch is timed"
            );
            view.take_landed(
                vec![Landed::Tile(Job { key, geom }, Ok(tile(view.generation)))],
                cx,
            );
            assert!(view.landed, "its tile marks landed");
        })
    });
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
    cx.update(|app| {
        view.update(app, |view, cx| {
            use super::super::lane::{Job, Landed};
            let (key, geom, part) = (view.on_screen[0], view.geom, view.part);
            let side = geom.tile_pixels();
            let tile = |generation| crate::Tile {
                pixels: vec![255u8; (side * side * 4) as usize],
                rtl: false,
                generation,
            };
            view.landed = true;
            let asked = std::time::Instant::now();
            view.show_part(part + 1);
            let switch = Ok(Some(Back::Sheet(part, part + 1)));
            let at = super::super::lane::switched(Some(part + 1), &switch).then_some(asked);
            view.take_landed(
                vec![Landed::Input(
                    view.sent,
                    false,
                    at,
                    (switch, None, Ok(None)),
                )],
                cx,
            );
            let since = view.filling;
            assert!(since.is_some() && !view.landed, "the switch is timed");
            // Right click on the new tab before its first tile.
            view.show_part(part + 1);
            let stay = Ok(Some(Back::Sheet(part + 1, part + 1)));
            view.take_landed(
                vec![Landed::Input(
                    view.sent,
                    false,
                    None,
                    (stay, None, Ok(None)),
                )],
                cx,
            );
            assert!(
                view.filling == since && !view.landed,
                "the right click keeps the timing"
            );
            view.take_landed(
                vec![Landed::Tile(Job { key, geom }, Ok(tile(view.generation)))],
                cx,
            );
            assert!(view.landed, "its tile marks landed");
            // Again, its first tile ahead of the right click's answer.
            view.landed = true;
            view.show_part(part);
            let back = Ok(Some(Back::Sheet(part + 1, part)));
            let at = super::super::lane::switched(Some(part), &back)
                .then_some(std::time::Instant::now());
            view.take_landed(
                vec![Landed::Input(view.sent, false, at, (back, None, Ok(None)))],
                cx,
            );
            assert!(
                view.filling.is_some() && !view.landed,
                "the switch back is timed"
            );
            view.show_part(part);
            view.take_landed(
                vec![Landed::Tile(Job { key, geom }, Ok(tile(view.generation)))],
                cx,
            );
            assert!(
                view.landed,
                "the tile painted before the right click's answer counts"
            );
            let stay = Ok(Some(Back::Sheet(part, part)));
            view.take_landed(
                vec![Landed::Input(
                    view.sent,
                    false,
                    None,
                    (stay, None, Ok(None)),
                )],
                cx,
            );
            assert!(
                view.landed && view.switching.is_none(),
                "the answer changes nothing"
            );
        })
    });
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
    cx.update(|app| {
        view.update(app, |view, _| {
            let before = view.sent;
            view.hide();
            assert!(view.shown.is_none(), "hiding clears the shown area");
            view.prepare(bounds);
            assert!(view.shown.is_some(), "reshowing records the visible area");
            assert_eq!(
                view.sent,
                before + 1,
                "reshowing sends one eager visible area"
            );
        })
    });
}
