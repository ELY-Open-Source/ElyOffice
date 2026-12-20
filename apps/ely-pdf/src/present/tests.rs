//! Presenting a PDF: keys, screens and pages (#242).

use gpui::{Keystroke, VisualTestContext};

use ely_office::Closing as _;

use super::{Present, turned};
use crate::tests::{file, frames, settle, shown, windowed};

fn key(text: &'static str) -> Keystroke {
    Keystroke::parse(text).expect("a keystroke")
}

#[test]
fn a_turned_page_swaps_its_sides() {
    assert_eq!(turned((612.0, 792.0), 90), (792.0, 612.0));
    assert_eq!(turned((612.0, 792.0), -90), (792.0, 612.0));
    assert_eq!(turned((612.0, 792.0), 180), (612.0, 792.0));
}

fn playing(
    cx: &mut VisualTestContext,
    viewer: &gpui::Entity<crate::viewer::Viewer>,
) -> gpui::Entity<Present> {
    cx.update(|_, app| viewer.read(app).present.clone().expect("a show"))
}

fn press(cx: &mut VisualTestContext, present: &gpui::Entity<Present>, text: &'static str) {
    cx.update(|_, app| present.update(app, |present, cx| present.key(&key(text), cx)));
}

#[test]
fn a_show_turns_jumps_and_ends_and_an_edit_ends_it() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = crate::tests::Quitting::single();
    let pages: [(f32, f32, &[&str]); 3] = [
        (612.0, 792.0, &["one"]),
        (792.0, 612.0, &["two"]),
        (612.0, 792.0, &["three"]),
    ];
    let (viewer, cx) = windowed(
        &mut cx,
        dir.path(),
        &[file(dir.path(), "three.pdf", &pages)],
        true,
    );
    let view = shown(cx, &viewer);
    let before = cx.update(|_, app| app.windows().len());
    cx.update(|_, app| view.update(app, |view, _| view.current = 1));
    cx.update(|window, app| viewer.update(app, |viewer, cx| viewer.present(true, window, cx)));
    let present = playing(cx, &viewer);
    settle(cx, |app| {
        let present = present.read(app);
        present.windows.len() == 1 && present.picture(1).is_some() && present.picture(2).is_some()
    });
    let (page, size) = cx.update(|_, app| {
        let present = present.read(app);
        (present.page, present.picture(1).expect("page two").size(0))
    });
    assert_eq!(page, 1, "Shift+F5 starts at the page read");
    let (w, h) = (size.width.0 as f32, size.height.0 as f32);
    assert!(
        (w / h - 792.0 / 612.0).abs() < 0.01,
        "a landscape picture: {w} by {h}"
    );
    assert_eq!(
        cx.update(|_, app| app.windows().len()),
        before + 1,
        "one show window"
    );
    cx.update(|window, app| viewer.update(app, |viewer, cx| viewer.present(false, window, cx)));
    let same = cx.update(|_, app| viewer.read(app).present.as_ref() == Some(&present));
    assert!(same, "a second start while playing is refused");

    press(cx, &present, "right");
    assert_eq!(cx.update(|_, app| present.read(app).page), 2);
    press(cx, &present, "1");
    press(cx, &present, "enter");
    assert_eq!(
        cx.update(|_, app| present.read(app).page),
        0,
        "digits and Enter jump"
    );
    press(cx, &present, "9");
    press(cx, &present, "enter");
    assert_eq!(
        cx.update(|_, app| present.read(app).page),
        0,
        "no page 9: it stays"
    );
    press(cx, &present, "b");
    assert!(cx.update(|_, app| present.read(app).black));
    press(cx, &present, "end");
    assert_eq!(cx.update(|_, app| present.read(app).page), 2);
    press(cx, &present, "escape");
    settle(cx, |app| {
        viewer.read(app).present.is_none() && app.windows().len() == before
    });

    cx.update(|window, app| viewer.update(app, |viewer, cx| viewer.present(false, window, cx)));
    let again = playing(cx, &viewer);
    settle(cx, |app| again.read(app).windows.len() == 1);
    assert_eq!(
        cx.update(|_, app| again.read(app).page),
        0,
        "F5 starts at page one"
    );
    cx.update(|_, app| {
        view.update(app, |view, cx| {
            view.version += 1;
            cx.notify();
        })
    });
    settle(cx, |app| {
        viewer.read(app).present.is_none() && app.windows().len() == before
    });

    cx.update(|window, app| viewer.update(app, |viewer, cx| viewer.present(false, window, cx)));
    let third = playing(cx, &viewer);
    settle(cx, |app| third.read(app).windows.len() == 1);
    let screen = cx.update(|window, app| window.display(app).expect("a screen").id());
    cx.update(|_, app| third.update(app, |present, cx| present.unplugged(screen, cx)));
    settle(cx, |app| {
        viewer.read(app).present.is_none() && app.windows().len() == before
    });
}

#[test]
fn a_guessed_size_is_read_and_one_screen_frees_its_own_images() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = crate::tests::Quitting::single();
    let mut pages: Vec<(f32, f32, &[&str])> = vec![(612.0, 792.0, &["page"]); 4];
    pages.push((792.0, 612.0, &["wide"]));
    let (viewer, cx) = windowed(
        &mut cx,
        dir.path(),
        &[file(dir.path(), "five.pdf", &pages)],
        true,
    );
    let view = shown(cx, &viewer);
    // As an unmeasured page: the first page's size.
    cx.update(|_, app| view.update(app, |view, _| view.sizes[4] = view.sizes[0]));
    cx.update(|window, app| viewer.update(app, |viewer, cx| viewer.present(false, window, cx)));
    let present = playing(cx, &viewer);
    settle(cx, |app| present.read(app).picture(0).is_some());
    for text in ["right", "right", "right", "left", "end"] {
        press(cx, &present, text);
        frames(cx);
    }
    settle(cx, |app| present.read(app).picture(4).is_some());
    let (size, read, spare) = cx.update(|_, app| {
        let present = present.read(app);
        let image = present.picture(4).expect("the last page").size(0);
        (image, present.size(4, app), present.retired[1].is_empty())
    });
    let (w, h) = (size.width.0 as f32, size.height.0 as f32);
    assert!(w > h, "the wide page is drawn wide, not cut: {w} by {h}");
    assert_eq!(read, (792.0, 612.0), "its true size replaces the guess");
    assert!(spare, "with no presenter window, nothing waits for one");
}

#[test]
fn the_laser_dot_follows_the_page_and_goes_off_it() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = crate::tests::Quitting::single();
    let pages: [(f32, f32, &[&str]); 1] = [(612.0, 792.0, &["one"])];
    let (viewer, cx) = windowed(
        &mut cx,
        dir.path(),
        &[file(dir.path(), "one.pdf", &pages)],
        true,
    );
    cx.update(|window, app| viewer.update(app, |viewer, cx| viewer.present(false, window, cx)));
    let present = playing(cx, &viewer);
    settle(cx, |app| {
        present.read(app).windows.len() == 1 && present.read(app).picture(0).is_some()
    });
    press(cx, &present, "l");
    let handle = cx.update(|_, app| present.read(app).windows[0]);
    let mut show = VisualTestContext::from_window(handle, &cx.cx);
    frames(&mut show);
    let room = show.update(|window, _| window.viewport_size());
    let middle = gpui::point(room.width / 2.0, room.height / 2.0);
    show.simulate_mouse_move(middle, None, gpui::Modifiers::none());
    frames(&mut show);
    let (x, y) = cx
        .update(|_, app| present.read(app).pointer)
        .expect("the dot on the page");
    assert!(
        (x - 0.5).abs() < 0.01 && (y - 0.5).abs() < 0.01,
        "the page's middle: {x}, {y}"
    );
    show.simulate_mouse_move(
        gpui::point(gpui::px(2.0), room.height / 2.0),
        None,
        gpui::Modifiers::none(),
    );
    frames(&mut show);
    assert_eq!(
        cx.update(|_, app| present.read(app).pointer),
        None,
        "off the page, no dot"
    );
}

#[test]
fn closing_the_tab_ends_the_show() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = crate::tests::Quitting::single();
    let pages: [(f32, f32, &[&str]); 2] = [(612.0, 792.0, &["one"]), (612.0, 792.0, &["two"])];
    let (viewer, cx) = windowed(
        &mut cx,
        dir.path(),
        &[file(dir.path(), "two.pdf", &pages)],
        true,
    );
    let before = cx.update(|_, app| app.windows().len());
    cx.update(|window, app| viewer.update(app, |viewer, cx| viewer.present(false, window, cx)));
    let present = playing(cx, &viewer);
    settle(cx, |app| present.read(app).windows.len() == 1);
    let id = cx.update(|_, app| viewer.read(app).core.active().expect("a tab"));
    cx.update(|_, app| viewer.update(app, |viewer, cx| viewer.close_tab(id, cx)));
    settle(cx, |app| {
        viewer.read(app).present.is_none() && app.windows().len() == before
    });
}

#[test]
fn turning_onto_a_page_that_failed_ends_the_show() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = crate::tests::Quitting::single();
    let pages: [(f32, f32, &[&str]); 2] = [(612.0, 792.0, &["one"]), (612.0, 792.0, &["two"])];
    let (viewer, cx) = windowed(
        &mut cx,
        dir.path(),
        &[file(dir.path(), "two.pdf", &pages)],
        true,
    );
    let before = cx.update(|_, app| app.windows().len());
    cx.update(|window, app| viewer.update(app, |viewer, cx| viewer.present(false, window, cx)));
    let present = playing(cx, &viewer);
    settle(cx, |app| present.read(app).windows.len() == 1);
    cx.update(|_, app| {
        present.update(app, |present, _| {
            let error = std::io::Error::other("a page that does not draw");
            present.failed.insert(1, error);
            present.pictures.remove(&1);
        })
    });
    press(cx, &present, "right");
    settle(cx, |app| {
        viewer.read(app).present.is_none() && app.windows().len() == before
    });
}

#[test]
fn a_stale_page_ends_the_show_instead_of_asking_again() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = crate::tests::Quitting::single();
    let pages: [(f32, f32, &[&str]); 2] = [(612.0, 792.0, &["one"]), (612.0, 792.0, &["two"])];
    let (viewer, cx) = windowed(
        &mut cx,
        dir.path(),
        &[file(dir.path(), "two.pdf", &pages)],
        true,
    );
    let before = cx.update(|_, app| app.windows().len());
    cx.update(|window, app| viewer.update(app, |viewer, cx| viewer.present(false, window, cx)));
    let present = playing(cx, &viewer);
    settle(cx, |app| present.read(app).windows.len() == 1);
    cx.update(|_, app| present.update(app, |present, cx| present.landed(1, None, cx)));
    let asking = cx.update(|_, app| present.read(app).asking);
    assert_eq!(asking, None, "no second ask after a stale reply");
    settle(cx, |app| {
        viewer.read(app).present.is_none() && app.windows().len() == before
    });
}

/// A two-page PDF of wide pages, made by `creator`.
fn wide(dir: &std::path::Path, creator: Option<&str>) -> std::path::PathBuf {
    let pages: [(f32, f32, &[&str]); 2] = [(1024.0, 384.0, &["one"]), (1024.0, 384.0, &["two"])];
    let extras = ely_pdf_engine::sample::Extras {
        creator,
        ..Default::default()
    };
    let path = dir.join("wide.pdf");
    std::fs::write(
        &path,
        ely_pdf_engine::sample::pdf_with(&pages, &[], &extras),
    )
    .expect("writes");
    path
}

#[test]
fn beamer_notes_on_the_right_show_only_the_slide_half() {
    for (creator, split) in [
        (Some("LaTeX with Beamer class version 3.71"), true),
        (Some("LaTeX with hyperref"), false),
        (None, false),
    ] {
        let dir = tempfile::tempdir().expect("a temp dir");
        let mut cx = crate::tests::Quitting::single();
        let (viewer, cx) = windowed(&mut cx, dir.path(), &[wide(dir.path(), creator)], true);
        cx.update(|window, app| viewer.update(app, |viewer, cx| viewer.present(false, window, cx)));
        let present = playing(cx, &viewer);
        settle(cx, |app| {
            present.read(app).windows.len() == 1 && present.read(app).picture(0).is_some()
        });
        let (read, seen, picture) = cx.update(|_, app| {
            let present = present.read(app);
            let size = present.picture(0).expect("page one").size(0);
            (present.split(0, app), present.seen(0, app), size)
        });
        assert_eq!(read, split, "{creator:?}");
        let half = if split {
            (512.0, 384.0)
        } else {
            (1024.0, 384.0)
        };
        assert_eq!(seen, half, "{creator:?}");
        let (w, h) = (picture.width.0 as f32, picture.height.0 as f32);
        assert!(
            (w / h - 1024.0 / 384.0).abs() < 0.02,
            "the whole page is drawn: {w} by {h}"
        );
        // Near the top lies only on a half page.
        press(cx, &present, "l");
        let handle = cx.update(|_, app| present.read(app).windows[0]);
        let mut show = VisualTestContext::from_window(handle, &cx.cx);
        frames(&mut show);
        let room = show.update(|window, _| window.viewport_size());
        let high = gpui::point(room.width / 2.0, room.height * 0.05);
        show.simulate_mouse_move(high, None, gpui::Modifiers::none());
        frames(&mut show);
        let pointer = cx.update(|_, app| present.read(app).pointer);
        assert_eq!(
            pointer.is_some(),
            split,
            "{creator:?} in {room:?}: {pointer:?}"
        );
    }
}
