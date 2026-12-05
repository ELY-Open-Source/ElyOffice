use super::*;

#[test]
fn a_split_scrolls_each_pane_apart_and_a_freeze_ends_it() {
    let Some(install) = crate::client::tests::install() else {
        eprintln!("SKIP: no pinned LOK build");
        return;
    };
    let cx = gpui::TestAppContext::single();
    cx.update(ely_gpui_component::init_for_tests);
    cx.update(|app| {
        let (view, _) = live_view_of(app, &install, "book.fods", crate::client::tests::input::FODS);
        view.update(app, |view, cx| {
            view.geom = Geom { zoom: 1.0, dpi: 1.0 };
            let sizes = r#"{"columns":{"sizes":"1280:999","hidden":"0:999"},"rows":{"sizes":"256:1999","hidden":"0:1999"}}"#;
            view.set_geometry(crate::sheet::geometry(sizes).unwrap(), cx);
            view.viewport = (800.0, 600.0);
            view.cell.cursor = Some((2560, 2560, 1280, 256));
            view.toggle_split(cx);
            let (width, height) = view.split().expect("split at the cursor");
            assert!((width - view.geom.px_of(2560)).abs() < 1.0 && (height - view.geom.px_of(2560)).abs() < 1.0, "{width},{height}");
            let origin = view.origin;
            let wheel = |at: (f32, f32), dy: f32| gpui::ScrollEvent {
                position: origin + point(px(at.0), px(at.1)),
                delta: gpui::ScrollDelta::Pixels(point(px(0.0), px(dy))),
                ..Default::default()
            };
            let near = |a: i32, b: i32| (a - b).abs() < 20;
            let start = view.scroll;
            let extent = view.extent();
            let sheet = view.tile_area_rect(view.seen(), (0, 0, extent.0, extent.1));
            assert!(f32::from(sheet.size.width) >= 800.0 && f32::from(sheet.size.height) >= 600.0, "the sheet's mask covers all four panes");
            assert!(near(start.0, 2560) && near(start.1, 2560), "each pane goes on from what showed: {start:?}");
            let step = view.geom.twips_of(100.0);
            view.wheel_scroll(&wheel((10.0, 10.0), -100.0), cx);
            assert_eq!((view.split.map(|split| split.first), view.scroll), (Some((0, step)), start), "the top pane scrolls alone");
            view.wheel_scroll(&wheel((400.0, 400.0), -100.0), cx);
            assert_eq!((view.split.map(|split| split.first), view.scroll), (Some((0, step)), (start.0, start.1 + step)), "the lower pane scrolls alone");
            assert!(near(view.doc_point(origin + point(px(10.0), px(10.0))).1, step + view.geom.twips_of(10.0)), "a click maps to its pane");
            view.wheel_scroll(&wheel((400.0, 400.0), 10_000.0), cx);
            assert_eq!(view.scroll.1, 0, "the lower pane reaches the top row");
            assert_eq!(view.panes_along(false)[1].0, 0, "its rows start at the first");
            view.wheel_scroll(&wheel((10.0, 10.0), -20_000.0), cx);
            view.wheel_scroll(&wheel((400.0, 400.0), -20_000.0), cx);
            view.show((0, 0, 1280, 256), cx);
            assert!(view.is_visible((0, 0, 1280, 256)), "A1 shows again after both panes left it");
            view.wheel_scroll(&wheel((10.0, 10.0), 40_000.0), cx);
            let a1 = (0, 0);
            view.activate_pane(origin + point(px(10.0), px(10.0)));
            let top = f32::from((view.window_point(a1) - origin).y);
            view.activate_pane(origin + point(px(400.0), px(400.0)));
            let low = f32::from((view.window_point(a1) - origin).y);
            let (_, split_y) = view.split().expect("still split");
            assert!(top < split_y && low >= split_y - 1.0, "a cell in both panes shows in the one clicked: {top}, {low}");
            view.set_frozen((1280, 0), cx);
            assert_eq!(view.split(), None, "a freeze ends the split");
            view.set_frozen((0, 0), cx);
            view.toggle_split(cx);
            view.toggle_split(cx);
            assert_eq!(view.split(), None, "a second toggle ends it");
        });
    });
}

#[test]
fn a_split_moves_only_the_pane_a_target_lacks() {
    let Some(install) = crate::client::tests::install() else {
        eprintln!("SKIP: no pinned LOK build");
        return;
    };
    let cx = gpui::TestAppContext::single();
    cx.update(ely_gpui_component::init_for_tests);
    cx.update(|app| {
        let (view, _) = live_view_of(app, &install, "book.fods", crate::client::tests::input::FODS);
        view.update(app, |view, cx| {
            view.geom = Geom { zoom: 1.0, dpi: 1.0 };
            let sizes = r#"{"columns":{"sizes":"1280:999","hidden":"0:999"},"rows":{"sizes":"256:1999","hidden":"0:1999"}}"#;
            view.set_geometry(crate::sheet::geometry(sizes).unwrap(), cx);
            view.viewport = (800.0, 600.0);
            view.cell.cursor = Some((0, 1024, 1280, 256));
            view.toggle_split(cx);
            let origin = view.origin;
            let (_, line) = view.split().expect("split before row 5");
            let wheel = |at: (f32, f32), dy: f32| gpui::ScrollEvent {
                position: origin + point(px(at.0), px(at.1)),
                delta: gpui::ScrollDelta::Pixels(point(px(0.0), px(dy))),
                ..Default::default()
            };
            // Lower pane far down; top pane at row 1, clicked.
            view.wheel_scroll(&wheel((400.0, 400.0), -2000.0), cx);
            view.wheel_scroll(&wheel((10.0, 10.0), 2000.0), cx);
            view.activate_pane(origin + point(px(10.0), px(10.0)));
            let lower = view.scroll;
            view.show((0, 256, 1280, 256), cx);
            assert_eq!(view.scroll, lower, "A2 shows in the top pane; the lower one stays");
            let row4 = view.screen_rect((0, 768, 1280, 256));
            assert!(f32::from(row4.bottom_right().y - origin.y) <= line + 1.0, "row 4 stays whole in the top pane");
            let pointer = origin + point(px(10.0), px(30.0));
            let before = view.doc_point(pointer);
            view.zoom_at(1.5, Some(pointer), cx);
            let after = view.doc_point(pointer);
            assert!((before.1 - after.1).abs() < 300, "zooming over the top pane keeps its cell: {before:?} {after:?}");
            view.wheel_scroll(&wheel((10.0, 10.0), -200_000.0), cx);
            let first = view.split.map(|split| split.first.1).expect("split");
            assert!(first > view.geom.twips_of(view.viewport.1) * 10, "the top pane scrolls past what the lower one reached: {first}");
        });
    });
}

