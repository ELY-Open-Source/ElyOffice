use super::*;

#[test]
fn a_fitted_slide_fills_the_viewport_centred() {
    let Some(install) = crate::client::tests::install() else {
        eprintln!("SKIP: no pinned LOK build");
        return;
    };
    let cx = gpui::TestAppContext::single();
    cx.update(|app| {
        let deck = crate::client::tests::show::DECK;
        let (view, _) = live_view_of(app, &install, "deck.fodp", deck);
        view.update(app, |view, cx| {
            view.fit_page(cx);
            let bounds = Bounds {
                origin: point(px(10.0), px(20.0)),
                size: size(px(800.0), px(600.0)),
            };
            view.prepare(bounds);
            let (w, h) = view.doc_size;
            let want = (800.0 * 15.0 / w as f32).min(600.0 * 15.0 / h as f32) * 0.94;
            assert!(
                (view.geom.zoom - want).abs() < 0.001,
                "{} vs {want}",
                view.geom.zoom
            );
            assert!(
                view.spare.0 > 0.0 && view.spare.1 > 0.0,
                "centred: {:?}",
                view.spare
            );
            let corner = view.window_point((0, 0));
            assert_eq!(view.doc_point(corner), (0, 0), "points map both ways");
            // A cursor far out must not move a fitted page.
            view.reach = (w * 3, h * 3);
            view.prepare(bounds);
            assert_eq!(view.window_point((0, 0)), corner, "the page stays put");
            let far = view.window_point((w, h));
            assert!(
                f32::from(far.y) < 620.0 && f32::from(far.x) < 810.0,
                "the page fits"
            );
        });
    });
}

#[test]
fn a_resized_slide_reaches_the_view_and_still_fits() {
    let Some(install) = crate::client::tests::install() else {
        eprintln!("SKIP: no pinned LOK build");
        return;
    };
    let cx = gpui::TestAppContext::single();
    let view = cx.update(|app| {
        let deck = crate::client::tests::show::DECK;
        live_view_of(app, &install, "deck.fodp", deck).0
    });
    cx.update(|app| {
        view.update(app, |view, cx| {
            view.fit_page(cx);
            view.run("slide.size", &["300000", "300000", "true"])
                .expect("sent");
        })
    });
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while cx.update(|app| view.read(app).doc_size.0 < 100_000) {
        assert!(
            std::time::Instant::now() < deadline,
            "the view never read the new size"
        );
        if !cx.executor().tick() {
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    }
    cx.update(|app| {
        view.update(app, |view, _| {
            let bounds = Bounds {
                origin: point(px(0.0), px(0.0)),
                size: size(px(800.0), px(600.0)),
            };
            view.prepare(bounds);
            let (w, h) = view.doc_size;
            let far = view.window_point((w, h));
            assert!(
                f32::from(far.x) <= 800.0 && f32::from(far.y) <= 600.0,
                "a 3 m page fits: {far:?}"
            );
        })
    });
}

#[test]
fn a_page_stays_centred_when_the_cursor_moves() {
    let Some(install) = crate::client::tests::install() else {
        eprintln!("SKIP: no pinned LOK build");
        return;
    };
    let cx = gpui::TestAppContext::single();
    cx.update(|app| {
        let (view, _) = live_view(app, &install);
        view.update(app, |view, cx| {
            let wide = Bounds {
                origin: point(px(0.0), px(0.0)),
                size: size(px(2400.0), px(900.0)),
            };
            view.prepare(wide);
            let centred = view.spare.0;
            assert!(centred > 0.0, "a page narrower than the view sits centred");
            view.show((1440, 1440, 20, 300), cx);
            view.prepare(wide);
            assert_eq!(view.spare.0, centred, "moving the cursor keeps it centred");
            let narrow = Bounds {
                origin: point(px(0.0), px(0.0)),
                size: size(px(800.0), px(900.0)),
            };
            view.prepare(narrow);
            view.set_zoom(2.0, cx);
            view.prepare(narrow);
            let right = view.scroll.0 + view.geom.twips_of(view.viewport.0);
            assert!(
                right <= view.doc_size.0,
                "no grey past the page: {right} > {}",
                view.doc_size.0
            );
        })
    });
}

#[test]
fn zooming_keeps_the_left_page_edge_or_the_pointed_spot() {
    let Some(install) = crate::client::tests::install() else {
        eprintln!("SKIP: no pinned LOK build");
        return;
    };
    let cx = gpui::TestAppContext::single();
    cx.update(|app| {
        let (view, _) = live_view(app, &install);
        view.update(app, |view, cx| {
            let room = Bounds {
                origin: point(px(0.0), px(0.0)),
                size: size(px(1200.0), px(900.0)),
            };
            view.prepare(room);
            let page = *view.pages.first().expect("a laid out page");
            // Unclamped, so a cut edge reads below zero.
            let left = |view: &LokView| {
                view.spare.0
                    + view
                        .geom
                        .px_of(view.tile_of((page.0, page.1)).0 - view.scroll.0)
            };
            for _ in 0..3 {
                view.zoom_step(true, cx);
                view.prepare(room);
                assert!(
                    left(view) >= 0.0,
                    "at {}% the left edge is at {}",
                    view.zoom() * 100.0,
                    left(view)
                );
            }
            view.set_zoom(1.0, cx);
            view.prepare(room);
            view.set_zoom(2.0, cx);
            view.prepare(room);
            assert!(
                left(view) >= 0.0,
                "a set zoom keeps the left edge: {}",
                left(view)
            );
            view.set_zoom(1.0, cx);
            view.prepare(room);
            let at = point(px(600.0), px(400.0));
            let before = view.doc_point(at);
            view.zoom_at(1.5, Some(at), cx);
            view.prepare(room);
            let after = view.doc_point(at);
            assert!(
                (after.0 - before.0).abs() < 30 && (after.1 - before.1).abs() < 30,
                "{before:?} moved to {after:?}"
            );
            // Wheel steps that land within one frame.
            view.set_zoom(1.0, cx);
            view.prepare(room);
            let before = view.doc_point(at);
            for zoom in [1.25, 1.5, 2.0] {
                view.zoom_at(zoom, Some(at), cx);
            }
            view.prepare(room);
            let after = view.doc_point(at);
            assert!(
                (after.0 - before.0).abs() < 30 && (after.1 - before.1).abs() < 30,
                "bunched: {before:?} moved to {after:?}"
            );
        })
    });
}

const MIXED: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
 xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0"
 xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0"
 xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0"
 office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text">
 <office:automatic-styles>
  <style:page-layout style:name="A"><style:page-layout-properties fo:page-width="21cm" fo:page-height="29.7cm"/></style:page-layout>
  <style:page-layout style:name="B"><style:page-layout-properties fo:page-width="29.7cm" fo:page-height="21cm" style:print-orientation="landscape"/></style:page-layout>
  <style:style style:name="P2" style:family="paragraph" style:master-page-name="Wide"/>
 </office:automatic-styles>
 <office:master-styles>
  <style:master-page style:name="Standard" style:page-layout-name="A"/>
  <style:master-page style:name="Wide" style:page-layout-name="B"/>
 </office:master-styles>
 <office:body><office:text><text:p>Portrait</text:p><text:p text:style-name="P2">Landscape</text:p></office:text></office:body>
</office:document>"#;

#[test]
fn mixed_pages_centre_their_tiles_and_hit_tests_independently() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let cx = gpui::TestAppContext::single();
    let view = cx.update(|app| live_view_of(app, &install, "mixed.fodt", MIXED).0);
    for (width, left) in [(1380.0, 0), (880.0, 0), (800.0, 0)] {
        let room = Bounds::new(point(px(35.0), px(20.0)), size(px(width), px(600.0)));
        // Let the initial cursor settle before scrolling.
        reveal::settle(&cx, &view, room);
        cx.update(|app| {
            view.update(app, |view, _| {
                assert_eq!(view.pages.len(), 2);
                assert!(view.pages[0].2 < view.pages[1].2);
                view.scroll = (left, view.pages[1].1 - 4500);
            })
        });
        reveal::settle(&cx, &view, room);
        cx.update(|app| {
            view.update(app, |view, _| {
                let (x, y, w, h) = view.pages[0];
                let caret = (x + 1200, y + h - 1800, 15, 300);
                view.cursor = Some(caret);
                view.cursor_visible = true;
                view.selection = vec![caret];
                let painted = view.prepare(room);
                let (portrait, dx) = painted.pages[0];
                let (landscape, wide_dx) = painted.pages[1];
                let middle = room.left() + room.size.width / 2.0;
                assert_eq!(wide_dx, px(0.0));
                if width > 1200.0 {
                    assert!((portrait.center().x - middle).abs() < px(0.1));
                    assert!((landscape.center().x - middle).abs() < px(0.1));
                    assert!((dx - px(view.geom.px_of(view.pages[1].2 - w) / 2.0)).abs() < px(0.1));
                } else {
                    // Scrolling sideways, pages keep Writer's left edge.
                    assert_eq!(dx, px(0.0));
                    assert_eq!(portrait.left(), landscape.left());
                }
                let expected = portrait.left() + px(view.geom.px_of(1200));
                let cursor = painted.caret.expect("visible caret");
                assert!((cursor.left() - expected).abs() < px(0.1));
                assert_eq!(painted.selection, vec![cursor]);
                assert_eq!(view.tile_point(cursor.origin), (caret.0, caret.1));
                assert_eq!(view.window_point((caret.0, caret.1)), cursor.origin);
                let below = (view.pages[1].0 + 6000, view.pages[1].1 + 1200);
                assert_eq!(view.doc_point(view.window_point(below)), below);
                assert!(view.on_screen.contains(&(0, caret.1 / TILE_TWIPS)));
            })
        });
    }
}

/// #247: the first-page picture sits where its tiles would.
#[test]
fn a_first_page_picture_lies_under_its_centred_page() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let cx = gpui::TestAppContext::single();
    let view = cx.update(|app| live_view_of(app, &install, "mixed.fodt", MIXED).0);
    let room = Bounds::new(point(px(35.0), px(20.0)), size(px(1380.0), px(600.0)));
    reveal::settle(&cx, &view, room);
    cx.update(|app| {
        view.update(app, |view, cx| {
            let tiles = view.prepare(room);
            let corner = |painted: &super::super::render::Painted| {
                let first = painted.tiles.iter().map(|tile| tile.0.origin);
                first.min_by(|a, b| (a.y, a.x).partial_cmp(&(b.y, b.x)).expect("finite"))
            };
            let side = view.geom.tile_pixels();
            let tile = crate::Tile {
                generation: view.generation,
                pixels: vec![255; (side * side * 4) as usize],
                rtl: false,
            };
            view.land_first((0, 0, TILE_TWIPS, TILE_TWIPS), tile, cx);
            // Its tiles gone, the picture shows alone.
            view.tiles.clear();
            let picture = view.prepare(room);
            assert_eq!(picture.tiles.len(), 1);
            assert_eq!(corner(&picture), corner(&tiles));
            assert_eq!(picture.pages, tiles.pages, "on the same centred paper");
        })
    });
}

#[test]
fn a_held_handle_and_a_stale_screen_keep_their_page_shift() {
    let Some(install) = crate::client::tests::install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let cx = gpui::TestAppContext::single();
    let view = cx.update(|app| live_view_of(app, &install, "mixed.fodt", MIXED).0);
    let room = Bounds::new(point(px(35.0), px(20.0)), size(px(1380.0), px(600.0)));
    reveal::settle(&cx, &view, room);
    cx.update(|app| view.update(app, |view, _| view.scroll = (0, view.pages[1].1 - 4500)));
    reveal::settle(&cx, &view, room);
    cx.update(|app| {
        view.update(app, |view, _| {
            let (x, y, _, h) = view.pages[0];
            let from = (x + 1200, y + h - 600);
            // Straight down into the landscape page keeps the x.
            let start = view.window_point(from);
            let down = start + point(px(0.0), px(view.geom.px_of(1800)));
            assert_ne!(
                view.doc_point(down).0,
                from.0,
                "a free pointer takes its page's shift"
            );
            view.grip = Some(super::super::handles::Grip {
                at: 7,
                from,
                to: from,
            });
            let to = view.doc_point(down);
            assert_eq!(to.0, from.0);
            // Its handle draws under the pointer; other overlays keep theirs.
            let handle = view.window_point_on(to, from.1);
            assert!((handle.x - down.x).abs() < px(0.1) && (handle.y - down.y).abs() < px(0.1));
            let wide = view.pages[1].1 + 600;
            assert_eq!(view.shift_at(view.drawn(), wide), 0);
            view.grip = None;
            // Dragged up off the wide page, it keeps that page.
            view.graphic = Some((view.pages[1].0 + 3000, wide, 2000, 1500));
            let corner = (view.pages[1].0 + 3000, wide);
            let up = view.window_point(corner) - point(px(0.0), px(view.geom.px_of(2400)));
            view.grip = Some(super::super::handles::Grip {
                at: 0,
                from: corner,
                to: corner,
            });
            let to = view.doc_point(up);
            view.grip = view
                .grip
                .map(|grip| super::super::handles::Grip { to, ..grip });
            let painted = view.prepare(room);
            let (frame, squares, _) = painted.frame.expect("a dragged frame");
            assert!((frame.left() - up.x).abs() < px(0.1), "{frame:?} {up:?}");
            let half = view.handle_size / 2.0;
            assert!((squares[0].origin.x + half - up.x).abs() < px(0.1));
            view.grip = None;
            view.graphic = None;
            // Before new tiles land, the old screen still maps.
            let drawn = view.drawn();
            let before = view.shift_at(drawn, from.1);
            assert_ne!(before, 0);
            view.pages[0].2 = view.pages[1].2;
            assert_eq!(view.shift_at(view.drawn(), from.1), before);
            assert_eq!(view.doc_point(start), from);
        })
    });
}
