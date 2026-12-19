//! #256: a right-to-left sheet mirrors at the screen.

use super::*;

/// Within a pixel's worth of twips.
fn near(a: (i32, i32), b: (i32, i32)) -> bool {
    (a.0 - b.0).abs() <= 20 && (a.1 - b.1).abs() <= 20
}

/// The 800 by 600 room the tests draw in.
fn room() -> Bounds<Pixels> {
    Bounds::new(point(px(35.0), px(20.0)), size(px(800.0), px(600.0)))
}

/// The right-to-left book in a mirrored view.
fn mirrored(app: &mut App, install: &std::path::Path) -> Entity<LokView> {
    let book = crate::client::tests::rtl::book();
    let (view, _) = live_view_of(app, install, "rtl.fods", &book);
    view.update(app, |view, cx| {
        view.geom = Geom { zoom: 1.0, dpi: 1.0 };
        let sizes = r#"{"columns":{"sizes":"1280:999","hidden":"0:999"},"rows":{"sizes":"256:1999","hidden":"0:1999"}}"#;
        view.set_geometry(crate::sheet::geometry(sizes).expect("sizes"), cx);
        (view.origin, view.viewport) = (room().origin, (800.0, 600.0));
        view.set_mirrored(true, cx);
    });
    view
}

#[test]
fn a_mirrored_sheet_maps_both_ways_in_every_pane() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let cx = gpui::TestAppContext::single();
    cx.update(ely_gpui_component::init_for_tests);
    cx.update(|app| {
        let view = mirrored(app, &install);
        view.update(app, |view, cx| {
            let right = room().right();
            let a1 = view.screen_rect((0, 0, 1280, 256));
            assert!(
                (a1.right() - right).abs() < px(1.0),
                "A1 hugs the right: {a1:?}"
            );
            assert!(
                (f32::from(a1.size.width) - view.geom.px_of(1280)).abs() < 1.0,
                "{a1:?}"
            );
            assert_eq!(
                view.place_in(true, 0, 0),
                0.0,
                "headers place from the start edge"
            );
            let round = |view: &LokView, at: (i32, i32)| view.doc_point(view.window_point(at));
            for at in [(100, 100), (1300, 300), (5000, 3000)] {
                assert!(near(round(view, at), at), "{at:?} maps back");
            }
            let origin = view.origin;
            let local = |x: f32| point(px(x), px(10.0)) + origin;
            assert!(
                near(
                    view.doc_point(local(790.0)),
                    (view.geom.twips_of(10.0), view.geom.twips_of(10.0))
                ),
                "a click at the right is in A"
            );
            // Frozen columns stay at the right; the rest scrolls left.
            view.set_frozen((2560, 512), cx);
            view.scroll = (3840, 0);
            let frozen = view.window_point((100, 100));
            assert!(
                frozen.x > right - px(view.geom.px_of(2560)),
                "frozen A shows at the right: {frozen:?}"
            );
            for at in [(100, 100), (8000, 1000), (2000, 3000)] {
                assert!(near(round(view, at), at), "{at:?} maps back frozen");
            }
            view.set_frozen((0, 0), cx);
            view.scroll = (0, 0);
            view.cell.cursor = Some((2560, 2560, 1280, 256));
            view.toggle_split(cx);
            let (width, _) = view.split().expect("split at the cursor");
            assert!(
                (width - view.geom.px_of(2560)).abs() < 1.0,
                "split before C: {width}"
            );
            assert!(
                view.window_point((100, 100)).x > right - px(width),
                "the first pane is at the right"
            );
            for at in [(100, 100), (3000, 3000)] {
                assert!(near(round(view, at), at), "{at:?} maps back split");
            }
            view.toggle_split(cx);
            // The wheel and the bar run with the screen.
            view.scroll = (5000, 0);
            let wheel = gpui::ScrollEvent {
                position: local(400.0),
                delta: gpui::ScrollDelta::Pixels(point(px(-100.0), px(0.0))),
                ..Default::default()
            };
            view.wheel_scroll(&wheel, cx);
            assert_eq!(
                view.scroll.0,
                5000 - view.geom.twips_of(100.0),
                "a left swipe shows more to the left"
            );
            (view.scroll, view.doc_size) = ((0, 0), (100_000, 100_000));
            let bar = view.bar_place(Axis::Horizontal).expect("a bar");
            assert_eq!(bar.passed, 1.0, "the start stands at the right");
        });
    });
}

#[test]
fn a_mirrored_sheet_puts_its_first_tile_at_the_right() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let cx = gpui::TestAppContext::single();
    cx.update(ely_gpui_component::init_for_tests);
    let view = cx.update(|app| mirrored(app, &install));
    reveal::settle(&cx, &view, room());
    cx.update(|app| {
        view.update(app, |view, cx| {
            let tiles = view.prepare(room()).tiles;
            let corner = |rect: &Bounds<Pixels>| (rect.right(), rect.top());
            assert!(
                tiles
                    .iter()
                    .any(|(rect, _, _)| corner(rect) == (room().right(), room().top())),
                "tile (0, 0) ends at the right"
            );
            assert!(
                !tiles
                    .iter()
                    .any(|(rect, _, _)| rect.origin == room().origin),
                "nothing starts at the left"
            );
            // A tile painted the other way never lands.
            view.tiles.remove(&(0, 0));
            let side = view.geom.tile_pixels() as usize;
            let other = crate::Tile {
                generation: view.generation,
                pixels: vec![0; side * side * 4],
                rtl: false,
            };
            view.finish_tile((0, 0), view.geom, Ok(other), cx);
            assert!(
                !view.tiles.contains_key(&(0, 0)),
                "a left-to-right tile is dropped"
            );
            view.set_mirrored(false, cx);
            assert!(view.tiles.is_empty(), "turning back drops every tile");
        });
    });
}
