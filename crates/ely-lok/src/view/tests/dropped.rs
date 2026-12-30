//! Files dropped on the page (#81).

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use gpui::{Entity, ExternalPaths, FileDropEvent, TestAppContext, px};

use super::{live_view_of, until};
use crate::LokView;
use crate::client::tests::{install, layout::png};

/// A window root that shows the view alone.
struct Page(Entity<LokView>);

impl gpui::Render for Page {
    fn render(
        &mut self,
        _: &mut gpui::Window,
        _: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        use gpui::{ParentElement, Styled};
        gpui::div().w(px(900.0)).h(px(700.0)).child(self.0.clone())
    }
}

/// Drops `paths` at `at`: the save, the files passed on.
fn dropped_on(
    name: &str,
    body: &str,
    at: (i32, i32),
    paths: &[PathBuf],
) -> Option<(String, Vec<PathBuf>)> {
    dropped_with(name, body, at, paths, None)
}

/// The same with the brush armed, `brush` then typed.
fn dropped_with(
    name: &str,
    body: &str,
    at: (i32, i32),
    paths: &[PathBuf],
    brush: Option<&str>,
) -> Option<(String, Vec<PathBuf>)> {
    let install = install()?;
    let mut cx = TestAppContext::single();
    cx.executor().allow_parking();
    cx.update(ely_gpui_component::init_for_tests);
    let (view, worker) = cx.update(|app| live_view_of(app, &install, name, body));
    let passed = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&passed);
    cx.update(|app| {
        app.subscribe(&view, move |_, dropped: &crate::Dropped, _| {
            seen.lock().expect("the record").extend(dropped.0.clone())
        })
        .detach()
    });
    if brush.is_some() {
        cx.update(|app| {
            view.update(app, |view, _| {
                view.run("format.paint", &[]).expect("the brush")
            })
        });
        let armed =
            || cx.update(|app| view.read(app).state(".uno:FormatPaintbrush") == Some("true"));
        assert!(until(&cx, armed), "the brush never armed");
    }
    let (_, vcx) = cx.add_window_view(|_, _| Page(view.clone()));
    vcx.run_until_parked();
    let position = vcx.update(|_, app| view.read(app).window_point(at));
    vcx.simulate_event(FileDropEvent::Entered {
        position,
        paths: ExternalPaths(paths.to_vec().into()),
    });
    // The brush's state is old at the drop.
    vcx.update(|_, app| {
        view.update(app, |view, _| {
            for letter in brush.unwrap_or_default().chars() {
                view.send(crate::view::input::Input::Key {
                    char_code: u32::from(letter),
                    key_code: 0,
                });
            }
        })
    });
    vcx.simulate_event(FileDropEvent::Submit { position });
    vcx.run_until_parked();
    assert!(
        until(&cx, || cx.update(|app| view.read(app).settled())),
        "the drop never landed"
    );
    let dir = tempfile::tempdir().expect("a temp dir");
    let flat = dir.path().join("flat");
    let doc = cx.update(|app| view.read(app).read_at());
    let kind = name.rsplit('.').next().expect("an extension");
    doc.save_as(
        &mut worker.lock().expect("the worker lock"),
        &crate::file_url(&flat),
        kind,
    )
    .expect("saves");
    let record = passed.lock().expect("the record").clone();
    Some((std::fs::read_to_string(&flat).expect("reads"), record))
}

fn path_of(url: String) -> PathBuf {
    crate::file_path(&url).expect("a file URL")
}

#[test]
fn pictures_dropped_on_a_page_go_in_where_they_fall_and_other_files_go_on() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let pictures = [
        png(dir.path(), "blue.png", [0, 0, 255, 255]),
        png(dir.path(), "red.PNG", [255, 0, 0, 255]),
    ]
    .map(path_of);
    let other = dir.path().join("notes.docx");
    let paths = [pictures[0].clone(), other.clone(), pictures[1].clone()];
    // Below the text; the cursor began far above.
    let Some((flat, passed)) = dropped_on(
        "three.fodt",
        crate::client::tests::reading::THREE,
        (1500, 6000),
        &paths,
    ) else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    assert_eq!(
        passed,
        [other],
        "only what is no picture goes on to the app"
    );
    assert_eq!(
        flat.matches("<draw:image").count(),
        2,
        "both pictures are in, neither replaced the other"
    );
    let paragraph = |text: &str| {
        flat.split("<text:p")
            .find(|part| part.contains(text))
            .map(|part| part.contains("<draw:frame"))
    };
    assert_eq!(
        (paragraph(">one"), paragraph(">three")),
        (Some(false), Some(true)),
        "they hang on the paragraph they fell by"
    );
}

#[test]
fn a_picture_dropped_on_a_sheet_or_a_slide_goes_in() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let picture = [path_of(png(dir.path(), "blue.png", [0, 0, 255, 255]))];
    let cases = [
        ("book.fods", crate::client::tests::input::FODS),
        ("deck.fodp", crate::client::tests::show::DECK),
    ];
    for (name, body) in cases {
        let Some((flat, passed)) = dropped_on(name, body, (3000, 3000), &picture) else {
            return eprintln!("SKIP: no pinned LOK build");
        };
        assert_eq!(
            (flat.matches("<draw:image").count(), passed.len()),
            (1, 0),
            "{name}"
        );
    }
}

#[test]
fn a_dropped_picture_never_paints_with_the_brush() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let picture = [path_of(png(dir.path(), "blue.png", [0, 0, 255, 255]))];
    // The cursor, and so the brush, starts in the heading.
    let body = crate::client::tests::reading::THREE.replace(
        "<text:p>one</text:p>",
        r#"<text:h text:outline-level="1">one</text:h>"#,
    );
    let Some((flat, _)) = dropped_with("brush.fodt", &body, (1500, 6000), &picture, Some(""))
    else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    assert_eq!(flat.matches("<draw:image").count(), 1);
    assert_eq!(
        flat.matches("<text:h ").count(),
        1,
        "what it fell by is no heading"
    );
}

/// Typing puts the brush down; its report comes later.
#[test]
fn a_picture_dropped_while_a_cell_is_typed_keeps_the_text() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let picture = [path_of(png(dir.path(), "blue.png", [0, 0, 255, 255]))];
    // On another cell, then on the one being typed.
    for at in [(3000, 3000), (100, 100)] {
        let Some((flat, _)) = dropped_with(
            "typed.fods",
            crate::client::tests::input::FODS,
            at,
            &picture,
            Some("kept"),
        ) else {
            return eprintln!("SKIP: no pinned LOK build");
        };
        assert_eq!(flat.matches("<draw:image").count(), 1, "{at:?}");
        assert!(flat.contains("<text:p>kept</text:p>"), "{at:?}: it is lost");
    }
}

/// R31.82: X11 drops, then clicks, with no data ever given.
#[test]
fn a_click_after_a_drop_without_its_data_puts_nothing_in() {
    let Some(install) = install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let mut cx = TestAppContext::single();
    cx.executor().allow_parking();
    cx.update(ely_gpui_component::init_for_tests);
    let body = crate::client::tests::reading::THREE;
    let (view, worker) = cx.update(|app| live_view_of(app, &install, "three.fodt", body));
    let (_, vcx) = cx.add_window_view(|_, _| Page(view.clone()));
    vcx.run_until_parked();
    let position = vcx.update(|_, app| view.read(app).window_point((1500, 6000)));
    let rev = vcx.update(|_, app| view.read(app).read_at().rev);
    vcx.simulate_event(FileDropEvent::Pending { position });
    vcx.simulate_event(FileDropEvent::Submit { position });
    assert!(!vcx.update(|_, app| app.has_active_drag()), "none began");
    vcx.simulate_click(position, Default::default());
    vcx.run_until_parked();
    let clicked = || {
        cx.update(|app| {
            let view = view.read(app);
            view.settled() && view.read_at().rev > rev
        })
    };
    assert!(until(&cx, clicked), "the click never landed");
    let dir = tempfile::tempdir().expect("a temp dir");
    let flat = dir.path().join("flat.fodt");
    let doc = cx.update(|app| view.read(app).read_at());
    let mut worker = worker.lock().expect("the worker lock");
    doc.save_as(&mut worker, &crate::file_url(&flat), "fodt")
        .expect("saves");
    let flat = std::fs::read_to_string(&flat).expect("reads");
    assert_eq!(flat.matches("<draw:image").count(), 0);
}

/// R31.83: each falls on the ones already there.
#[test]
fn pictures_dropped_in_turn_on_one_spot_all_go_in() {
    let Some(install) = install() else {
        return eprintln!("SKIP: no pinned LOK build");
    };
    let mut cx = TestAppContext::single();
    cx.executor().allow_parking();
    cx.update(ely_gpui_component::init_for_tests);
    let body = crate::client::tests::reading::THREE;
    let (view, worker) = cx.update(|app| live_view_of(app, &install, "three.fodt", body));
    let seen = cx.clone();
    let (_, vcx) = cx.add_window_view(|_, _| Page(view.clone()));
    vcx.run_until_parked();
    let position = vcx.update(|_, app| view.read(app).window_point((3000, 4000)));
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut counts = Vec::new();
    for turn in 0..5u8 {
        let picture = path_of(png(
            dir.path(),
            &format!("{turn}.png"),
            [turn * 50, 0, 255, 255],
        ));
        vcx.simulate_event(FileDropEvent::Entered {
            position,
            paths: ExternalPaths(vec![picture].into()),
        });
        vcx.simulate_event(FileDropEvent::Submit { position });
        vcx.run_until_parked();
        assert!(
            until(&seen, || seen.update(|app| view.read(app).settled())),
            "drop {turn} never landed"
        );
        let flat = dir.path().join("flat.fodt");
        let doc = seen.update(|app| view.read(app).read_at());
        doc.save_as(
            &mut worker.lock().expect("the worker lock"),
            &crate::file_url(&flat),
            "fodt",
        )
        .expect("saves");
        let flat = std::fs::read_to_string(&flat).expect("reads");
        counts.push(flat.matches("<draw:image").count());
    }
    assert_eq!(counts, [1, 2, 3, 4, 5]);
}
