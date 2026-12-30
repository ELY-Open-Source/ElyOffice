//! The object group, clicked: ratio, turns, flips, style (GitHub #282).

use ely_gpui_component::{data_display::PropertyGrid, secondary};
use ely_office::panel::Panel as _;
use ely_office::prelude::*;
use gpui::{
    Entity, IntoElement, ParentElement as _, Render, Styled as _, TestAppContext,
    VisualTestContext, Window,
};

use super::bar_tests::{click, typed};
use super::sheet::size_of;
use super::tests::{panel, run};
use super::{Props, bar_tests::frames};
use crate::docs::Docs;
use crate::tests::{settle, settled, text_of, with_window, written};

/// A window root that shows the object group alone.
struct Shown(Entity<Props>);

impl Render for Shown {
    fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let group = self.0.update(cx, |props, cx| props.object_group(cx));
        gpui::div()
            .size_full()
            .child(PropertyGrid::new("object-group").group(group))
    }
}

fn state(app: &gpui::App, props: &Entity<Props>, uno: &str) -> Option<String> {
    props
        .read(app)
        .state(uno, app)
        .map(|state| state.to_string())
}

/// Types `value` over the field at `selector`.
fn fill(shown: &mut VisualTestContext, selector: &'static str, value: &str) {
    click(shown, selector);
    shown.simulate_keystrokes(secondary!("a"));
    shown.simulate_input(value);
    shown.simulate_keystrokes("enter");
}

/// The document saved as DOCX, read back as ODF.
fn reopened(cx: &mut TestAppContext, docs: &Entity<Docs>, path: std::path::PathBuf) -> String {
    let id = cx.update(|app| docs.read(app).active_tab().expect("a tab").id);
    with_window(cx, docs, |docs, window, cx| {
        docs.write_as(id, path.clone(), None, window, cx)
    });
    written(cx, &path, None);
    text_of(cx, docs, &path)
}

#[test]
fn a_picture_turns_flips_goes_behind_and_frees_its_ratio() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((docs, _)) = typed(&mut cx, dir.path(), "Picture") else {
        return eprintln!("SKIP: no LOK build");
    };
    let props = panel(&mut cx, &docs);
    let image = dir.path().join("blue.png");
    image::RgbaImage::from_pixel(300, 200, image::Rgba([0, 0, 255, 255]))
        .save(&image)
        .expect("the png writes");
    run(
        &mut cx,
        &props,
        "image.insert",
        &[&ely_lok::file_url(&image)],
    );
    let is =
        |app: &gpui::App, uno: &str, want: &str| state(app, &props, uno).as_deref() == Some(want);
    settle(&cx, |app| is(app, ".uno:RotateReset", "disabled"));
    run(&mut cx, &props, "image.anchor_paragraph", &[]);
    settled(&cx, &docs);
    let (_, shown) = cx.add_window_view(|_, _| Shown(props.clone()));
    shown.update(|window, _| window.activate_window());

    let sized = |app: &gpui::App, (w, h): (i32, i32)| {
        let size = state(app, &props, ".uno:Size");
        size.as_deref()
            .and_then(size_of)
            .is_some_and(|(x, y)| (x - w).abs() <= 4 && (y - h).abs() <= 4)
    };
    fill(shown, "doc-props-extent-false", "3");
    settle(shown, |app| sized(app, (3000, 2000)));
    click(shown, "doc-props-lock-ratio");
    fill(shown, "doc-props-extent-true", "4");
    settle(shown, |app| sized(app, (3000, 4000)));

    for (button, uno, want) in [
        ("image.flip_h", ".uno:FlipHorizontal", "true"),
        ("image.flip_v", ".uno:FlipVertical", "true"),
        ("image.flip_v", ".uno:FlipVertical", "false"),
        ("image.rotate_right", ".uno:RotateReset", "enabled"),
        ("image.rotate_reset", ".uno:RotateReset", "disabled"),
        ("image.wrap_behind", ".uno:WrapThroughTransparent", "true"),
    ] {
        click(shown, button);
        settle(shown, |app| is(app, uno, want));
        settled(shown, &docs);
    }
    let flat = reopened(&mut cx, &docs, dir.path().join("picture.docx"));
    for mark in [
        "style:run-through=\"background\"",
        "style:mirror=\"horizontal\"",
    ] {
        assert!(flat.contains(mark), "{mark}");
    }
    assert!(!cx.update(|app| props.read(app).lock_ratio));
    cx.update(|app| props.update(app, |props, cx| props.show(None, cx)));
    assert!(
        cx.update(|app| props.read(app).lock_ratio),
        "another document locks"
    );
}

#[test]
fn a_shape_flips_and_takes_a_width_and_transparency_but_no_turn() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((docs, mut page)) = typed(&mut cx, dir.path(), "Shape") else {
        return eprintln!("SKIP: no LOK build");
    };
    let props = panel(&mut cx, &docs);
    run(&mut cx, &props, "draw.shape", &["right-triangle", "true"]);
    settle(&cx, |app| {
        let line = state(app, &props, ".uno:XLineColor");
        line.is_some_and(|color| color.parse::<u32>().is_ok())
    });
    settled(&cx, &docs);
    let (_, shown) = cx.add_window_view(|_, _| Shown(props.clone()));
    shown.update(|window, _| window.activate_window());
    frames(shown);
    assert!(shown.debug_bounds("image.rotate_left").is_none(), "no turn");
    click(shown, "image.flip_h");
    settled(shown, &docs);
    fill(shown, "doc-props-transparency", "40");
    settle(shown, |app| {
        state(app, &props, ".uno:FillTransparence").as_deref() == Some("40")
    });
    fill(shown, "doc-props-line-width", "5");
    settle(shown, |app| {
        state(app, &props, ".uno:LineWidth").as_deref() == Some("176")
    });
    click(shown, "doc-props-lock-ratio");
    assert!(!shown.update(|_, app| props.read(app).lock_ratio));
    page.update(|window, _| window.activate_window());
    page.simulate_keystrokes("escape");
    settle(&page, |app| !props.read(app).on_object(app));
    settle(&page, |app| props.read(app).lock_ratio);

    let flat = reopened(&mut cx, &docs, dir.path().join("shape.docx"));
    assert!(flat.contains("draw:mirror-horizontal=\"true\""), "it flips");
    assert!(flat.contains("draw:opacity=\"60%\""), "it shows through");
    assert!(
        flat.contains("svg:stroke-width=\"0.069"),
        "five points wide"
    );
}

/// A formula reports no line color either.
#[test]
fn only_a_picture_offers_turns() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((docs, mut page)) = typed(&mut cx, dir.path(), "Kinds") else {
        return eprintln!("SKIP: no LOK build");
    };
    let props = panel(&mut cx, &docs);
    let image = dir.path().join("blue.png");
    image::RgbaImage::from_pixel(30, 20, image::Rgba([0, 0, 255, 255]))
        .save(&image)
        .expect("the png writes");
    let url = ely_lok::file_url(&image);
    let (_, shown) = cx.add_window_view(|_, _| Shown(props.clone()));
    for (id, value, turns) in [
        ("formula.insert", "a over b", false),
        ("image.insert", &url, true),
        ("formula.insert", "c over d", false),
    ] {
        page.update(|window, _| window.activate_window());
        page.simulate_keystrokes("escape");
        settle(&page, |app| !props.read(app).on_object(app));
        run(shown, &props, id, &[value]);
        settle(shown, |app| {
            let offered = state(app, &props, ".uno:RotateLeft");
            props.read(app).on_object(app) && (offered.as_deref() == Some("enabled")) == turns
        });
        settled(shown, &docs);
        frames(shown);
        let shows = shown.debug_bounds("image.rotate_left").is_some();
        assert_eq!(shows, turns, "{id} {value}");
        assert!(shown.debug_bounds("image.flip_h").is_some());
    }
}
