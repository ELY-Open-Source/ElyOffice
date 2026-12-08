//! One change reaches every slide or master, and stays.

use super::slides::in_window;
use super::*;
use crate::master::{Corner, Mark};

/// Slide or master `part`'s picture, once the deck rests.
fn picture(cx: &mut TestAppContext, deck: &Entity<Deck>, part: usize) -> Vec<u8> {
    quiet(cx, deck);
    cx.update(|app| painted(app, deck, part))
}

fn painted(app: &gpui::App, deck: &Entity<Deck>, part: usize) -> Vec<u8> {
    let deck = deck.read(app);
    let tab = deck.active_tab().expect("a tab");
    let mut worker = deck.core.worker.lock().expect("the worker lock");
    tab.doc
        .paint_part(&mut worker, (part, tab.extra.masters), (320, 180))
        .expect("paints")
}

/// The color left of the middle, where nothing is written.
fn ground(picture: &[u8]) -> [u8; 3] {
    let at = (150 * 320 + 8) * 4;
    [picture[at + 2], picture[at + 1], picture[at]]
}

/// Saves as `path`, closes, and opens it again.
pub(super) fn reopened(cx: &mut TestAppContext, deck: &Entity<Deck>, path: std::path::PathBuf) {
    quiet(cx, deck);
    let id = cx
        .update(|app| deck.read(app).core.active())
        .expect("a tab");
    let saved = path.clone();
    in_window(cx, deck, |deck, window, cx| {
        deck.write_as(id, saved, None, window, cx)
    });
    settle(cx, |app| {
        deck.read(app)
            .active_tab()
            .is_some_and(|tab| !tab.exporting)
    });
    quiet(cx, deck);
    update(cx, deck, |deck, cx| deck.close_tab(id, cx));
    settle(cx, |app| deck.read(app).core.tabs.is_empty());
    update(cx, deck, |deck, cx| {
        deck.open_with(path.clone(), String::new(), cx)
    });
    settle(cx, |app| {
        deck.read(app)
            .active_tab()
            .is_some_and(|tab| tab.extra.objects.is_some())
    });
    quiet(cx, deck);
}

const NAVY: [u8; 3] = [0x14, 0x21, 0x3D];
const GREEN: [u8; 3] = [0x1B, 0x43, 0x32];
const WINE: [u8; 3] = [0x5A, 0x1A, 0x2B];

/// The pixels `is` takes: left, top, right, bottom.
fn bounds(picture: &[u8], is: impl Fn(&[u8]) -> bool) -> Option<[usize; 4]> {
    let found = picture
        .chunks(4)
        .enumerate()
        .filter(|(_, p)| is(p))
        .map(|(at, _)| (at % 320, at / 320));
    found.fold(None, |all, (x, y)| {
        let [l, t, r, b] = all.unwrap_or([x, y, x, y]);
        Some([l.min(x), t.min(y), r.max(x), b.max(y)])
    })
}

/// The logo's orange.
fn orange(p: &[u8]) -> bool {
    p[2] > 230 && (140..180).contains(&p[1]) && p[0] < 40
}

/// Ink under the placeholders, right: the text's corner.
fn corner_text(picture: &[u8]) -> usize {
    let at = |at: usize| (at % 320 > 224 && at / 320 > 155).then_some(at * 4);
    (0..320 * 180)
        .filter_map(at)
        .filter(|&at| picture[at] < 128)
        .count()
}

/// Where the shown page's placeholders sit.
fn placeholders(cx: &mut TestAppContext, deck: &Entity<Deck>) -> Vec<(String, i64, i64, i64, i64)> {
    quiet(cx, deck);
    cx.update(|app| {
        let objects = deck
            .read(app)
            .active_tab()
            .expect("a tab")
            .extra
            .objects
            .clone()
            .expect("objects");
        let kept = objects
            .objects
            .into_iter()
            .filter(|object| !object.placeholder.is_empty());
        kept.map(|o| (o.placeholder, o.rect.0, o.rect.1, o.rect.2, o.rect.3))
            .collect()
    })
}

#[test]
fn a_logo_and_a_text_reach_every_master_and_stay_saved() {
    for format in ["odp", "pptx"] {
        let dir = tempfile::tempdir().expect("a temp dir");
        let mut cx = TestAppContext::single();
        let Some(deck) = branded(&mut cx, dir.path()) else {
            eprintln!("SKIP: no LOK build");
            return;
        };
        assert_eq!(
            corner_text(&picture(&mut cx, &deck, 0)),
            0,
            "the corner starts empty"
        );
        let logo = dir.path().join("logo.png");
        image::RgbaImage::from_pixel(80, 40, image::Rgba([255, 159, 10, 255]))
            .save(&logo)
            .expect("a logo");
        update(&mut cx, &deck, |deck, cx| deck.toggle_masters(cx));
        settle(&cx, |app| counts(app, &deck) == (1, 1));
        update(&mut cx, &deck, |deck, cx| {
            deck.design_command("master.insert", &[], cx)
        });
        settle(&cx, |app| counts(app, &deck).0 == 2);
        let held = placeholders(&mut cx, &deck);
        assert_eq!(held.len(), 2, "a title and a body");
        for mark in [
            Mark::Logo(std::fs::read(&logo).expect("reads"), (80, 40)),
            Mark::Text("Mi iglesia".into()),
        ] {
            let before = [picture(&mut cx, &deck, 0), picture(&mut cx, &deck, 1)];
            let corner = match mark {
                Mark::Logo(..) => Corner::TopRight,
                Mark::Text(_) | Mark::Number => Corner::BottomRight,
            };
            update(&mut cx, &deck, |deck, cx| {
                let id = deck.core.active().expect("a tab");
                deck.stamp_masters(id, mark.clone(), corner, cx)
            });
            for (part, before) in before.iter().enumerate() {
                assert_ne!(
                    &picture(&mut cx, &deck, part),
                    before,
                    "master {part} takes the mark"
                );
            }
            assert_eq!(
                placeholders(&mut cx, &deck),
                held,
                "the master's own boxes stay"
            );
        }
        update(&mut cx, &deck, |deck, cx| deck.toggle_masters(cx));
        settle(&cx, |app| counts(app, &deck) == (2, 2));
        pictures_match(&mut cx, &deck);
        reopened(&mut cx, &deck, dir.path().join(format!("marks.{format}")));
        for part in 0..2 {
            let picture = picture(&mut cx, &deck, part);
            let [left, top, right, bottom] = bounds(&picture, orange).expect("the logo");
            // An eighth wide, in the top right corner.
            assert!(
                left > 260 && right > 305 && (36..=42).contains(&(right - left + 1)),
                "{format} {part}: {left} {right}"
            );
            assert!(top < 12 && bottom < 36, "{format} {part}: {top} {bottom}");
            assert!(
                corner_text(&picture) > 20,
                "{format}: slide {part} keeps the text"
            );
        }
    }
}

/// Adds a slide with `command`; the shown one after.
fn added(cx: &mut TestAppContext, deck: &Entity<Deck>, command: &str, count: usize) -> usize {
    update(cx, deck, |deck, cx| deck.run_active(command, &[], cx));
    settle(cx, |app| counts(app, deck).0 == count);
    quiet(cx, deck);
    cx.update(|app| {
        deck.read(app)
            .active_tab()
            .expect("a tab")
            .extra
            .slides
            .current
    })
}

/// Every slide's ground, sorted.
fn grounds(cx: &mut TestAppContext, deck: &Entity<Deck>, count: usize) -> Vec<[u8; 3]> {
    let mut all: Vec<_> = (0..count)
        .map(|part| ground(&picture(cx, deck, part)))
        .collect();
    all.sort();
    all
}

#[test]
fn one_style_reaches_old_and_new_slides_and_one_can_differ() {
    for format in ["odp", "pptx"] {
        let dir = tempfile::tempdir().expect("a temp dir");
        let mut cx = TestAppContext::single();
        let Some(deck) = branded(&mut cx, dir.path()) else {
            eprintln!("SKIP: no LOK build");
            return;
        };
        // One slide changes alone, before any style.
        let shown = cx.update(|app| {
            deck.read(app)
                .active_tab()
                .expect("a tab")
                .extra
                .slides
                .current
        });
        update(&mut cx, &deck, |deck, cx| deck.fill_slide(0x1B4332, cx));
        assert_eq!(ground(&picture(&mut cx, &deck, shown)), GREEN);
        assert_eq!(ground(&picture(&mut cx, &deck, 1 - shown)), [255; 3]);
        update(&mut cx, &deck, |deck, cx| deck.style_masters(0x14213D, cx));
        settle(&cx, |app| counts(app, &deck) == (2, 2));
        assert_eq!(grounds(&mut cx, &deck, 2), [NAVY, GREEN], "its own stays");
        let masters = cx.update(|app| deck.read(app).active_tab().expect("a tab").extra.masters);
        assert!(!masters, "back among the slides");
        pictures_match(&mut cx, &deck);
        let with_marks = picture(&mut cx, &deck, shown);
        update(&mut cx, &deck, |deck, cx| deck.toggle_master_objects(cx));
        assert_ne!(
            picture(&mut cx, &deck, shown),
            with_marks,
            "its master's marks hide"
        );
        update(&mut cx, &deck, |deck, cx| deck.toggle_master_objects(cx));
        assert_eq!(picture(&mut cx, &deck, shown), with_marks, "and show again");
        let new = added(&mut cx, &deck, "slide.insert", 3);
        assert_eq!(
            ground(&picture(&mut cx, &deck, new)),
            NAVY,
            "a new slide takes the style"
        );
        pictures_match(&mut cx, &deck);
        // Restyling moves every slide but the one apart.
        update(&mut cx, &deck, |deck, cx| deck.style_masters(0x5A1A2B, cx));
        settle(&cx, |app| counts(app, &deck) == (3, 3));
        assert_eq!(grounds(&mut cx, &deck, 3), [GREEN, WINE, WINE]);
        reopened(&mut cx, &deck, dir.path().join(format!("style.{format}")));
        assert_eq!(
            grounds(&mut cx, &deck, 3),
            [GREEN, WINE, WINE],
            "{format}: saved"
        );
        added(&mut cx, &deck, "slide.insert", 4);
        assert_eq!(
            grounds(&mut cx, &deck, 4),
            [GREEN, WINE, WINE, WINE],
            "{format}: and new ones after"
        );
    }
}

#[test]
fn the_master_view_shows_its_style_and_new_masters_stay_plain() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(deck) = branded(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    update(&mut cx, &deck, |deck, cx| deck.toggle_masters(cx));
    settle(&cx, |app| counts(app, &deck) == (1, 1));
    update(&mut cx, &deck, |deck, cx| {
        deck.design_command("master.insert", &[], cx)
    });
    settle(&cx, |app| counts(app, &deck).0 == 2);
    quiet(&cx, &deck);
    update(&mut cx, &deck, |deck, cx| deck.style_masters(0x14213D, cx));
    assert_eq!(grounds(&mut cx, &deck, 2), [NAVY, NAVY], "every master");
    let masters = cx.update(|app| deck.read(app).active_tab().expect("a tab").extra.masters);
    assert!(masters, "still among the masters");
}

#[test]
fn a_slide_goes_back_to_the_style_and_each_slide_change_undoes() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(deck) = branded(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let shown = cx.update(|app| {
        deck.read(app)
            .active_tab()
            .expect("a tab")
            .extra
            .slides
            .current
    });
    let undo = |cx: &mut TestAppContext| {
        update(cx, &deck, |deck, cx| deck.run_active("edit.undo", &[], cx))
    };
    update(&mut cx, &deck, |deck, cx| deck.style_masters(0x14213D, cx));
    settle(&cx, |app| counts(app, &deck) == (2, 2));
    update(&mut cx, &deck, |deck, cx| deck.fill_slide(0x1B4332, cx));
    assert_eq!(ground(&picture(&mut cx, &deck, shown)), GREEN);
    update(&mut cx, &deck, |deck, cx| deck.follow_style(cx));
    assert_eq!(
        ground(&picture(&mut cx, &deck, shown)),
        NAVY,
        "back to the style"
    );
    undo(&mut cx);
    assert_eq!(
        ground(&picture(&mut cx, &deck, shown)),
        GREEN,
        "undone, its own again"
    );
    undo(&mut cx);
    assert_eq!(
        ground(&picture(&mut cx, &deck, shown)),
        NAVY,
        "its own color undoes too"
    );
    let with_marks = picture(&mut cx, &deck, shown);
    update(&mut cx, &deck, |deck, cx| deck.toggle_master_objects(cx));
    assert_ne!(picture(&mut cx, &deck, shown), with_marks, "the marks hide");
    undo(&mut cx);
    assert_eq!(picture(&mut cx, &deck, shown), with_marks, "hiding undoes");
}

#[test]
fn a_style_queued_behind_a_view_change_or_a_new_master_reaches_every_master() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(deck) = branded(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    update(&mut cx, &deck, |deck, cx| deck.toggle_masters(cx));
    settle(&cx, |app| counts(app, &deck) == (1, 1));
    // A master added, and styled before the window reads it.
    update(&mut cx, &deck, |deck, cx| {
        deck.design_command("master.insert", &[], cx);
        deck.style_masters(0x14213D, cx);
    });
    settle(&cx, |app| counts(app, &deck).0 == 2);
    assert_eq!(
        grounds(&mut cx, &deck, 2),
        [NAVY, NAVY],
        "the new master too"
    );
    // The view left, and styled before the window reads it.
    update(&mut cx, &deck, |deck, cx| {
        deck.toggle_masters(cx);
        deck.style_masters(0x5A1A2B, cx);
    });
    settle(&cx, |app| counts(app, &deck) == (2, 2));
    let shown = cx.update(|app| {
        deck.read(app)
            .active_tab()
            .expect("a tab")
            .extra
            .slides
            .current
    });
    update(&mut cx, &deck, |deck, cx| deck.style_masters(0x1B4332, cx));
    quiet(&cx, &deck);
    // Had the slide been painted, it would keep wine.
    assert_eq!(
        ground(&picture(&mut cx, &deck, shown)),
        GREEN,
        "the slide follows its master"
    );
}

/// The window's root, where its toasts live.
pub(super) fn rooted(cx: &mut TestAppContext, deck: &Entity<Deck>) -> Entity<ely_ui::Root> {
    in_window(cx, deck, |deck, window, cx| {
        let this = cx.entity();
        let root = ely_ui::document_root(
            ely_platform::AppId::Show,
            this.into(),
            &ely_ui::commands::FILE,
            Vec::new(),
            window,
            cx,
        );
        deck.core.root = root.downgrade();
        root
    })
}

pub(super) fn said(cx: &mut TestAppContext, root: &Entity<ely_ui::Root>, key: &str) -> usize {
    cx.update(|app| {
        let text = Deck::text(app, key, &[]);
        root.read(app)
            .toasts(app)
            .iter()
            .filter(|(said, _)| said.starts_with(text.as_ref()))
            .count()
    })
}

/// The toasts ever pushed that start with `key`'s words.
fn pushed(app: &gpui::App, root: &Entity<ely_ui::Root>, key: &str) -> usize {
    let text = Deck::text(app, key, &[]);
    let pushed = root.read(app).pushed();
    pushed
        .iter()
        .filter(|said| said.starts_with(text.as_ref()))
        .count()
}

#[test]
fn a_slide_change_queued_behind_the_master_view_changes_nothing_and_says_so() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(deck) = branded(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let root = rooted(&mut cx, &deck);
    update(&mut cx, &deck, |deck, cx| deck.style_masters(0x14213D, cx));
    settle(&cx, |app| counts(app, &deck) == (2, 2));
    let slides = [picture(&mut cx, &deck, 0), picture(&mut cx, &deck, 1)];
    let changes: [fn(&mut Deck, &mut gpui::Context<Deck>); 3] = [
        |deck, cx| deck.fill_slide(0x1B4332, cx),
        Deck::follow_style,
        Deck::toggle_master_objects,
    ];
    let refused = "show.slide.in_masters";
    for (at, change) in changes.into_iter().enumerate() {
        // The panel still shows slide controls when this lands.
        update(&mut cx, &deck, |deck, cx| {
            deck.toggle_masters(cx);
            change(deck, cx);
        });
        settle(&cx, |app| {
            pushed(app, &root, refused) > at && counts(app, &deck) == (1, 1)
        });
        assert_eq!(
            ground(&picture(&mut cx, &deck, 0)),
            NAVY,
            "the master keeps its style"
        );
        update(&mut cx, &deck, |deck, cx| deck.toggle_masters(cx));
        settle(&cx, |app| counts(app, &deck) == (2, 2));
        // The change's write ran before this toggle's.
        assert_eq!(
            cx.update(|app| pushed(app, &root, refused)),
            at + 1,
            "each refusal says so once"
        );
    }
    quiet(&cx, &deck);
    assert_eq!(
        [picture(&mut cx, &deck, 0), picture(&mut cx, &deck, 1)],
        slides,
        "no slide changed"
    );
    // Late refusals too: run every timer due within a minute.
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(60));
    cx.run_until_parked();
    assert_eq!(
        cx.update(|app| pushed(app, &root, refused)),
        3,
        "each refusal says so"
    );
}

/// A master's picture, boxes, size, and size before halving.
type Shrunk = (Vec<u8>, Vec<String>, (i64, i64), (i64, i64));

/// A master halved, text maybe queued right behind.
fn shrunk(stamped: bool) -> Option<Shrunk> {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let deck = branded(&mut cx, dir.path())?;
    update(&mut cx, &deck, |deck, cx| deck.toggle_masters(cx));
    settle(&cx, |app| counts(app, &deck) == (1, 1));
    let (w, h) = cx.update(|app| {
        deck.read(app)
            .active_tab()
            .expect("a tab")
            .extra
            .shown_size()
    });
    // A marked placeholder must not take the text.
    update(&mut cx, &deck, |deck, cx| {
        deck.design_command("object.select", &["0", "false"], cx)
    });
    quiet(&cx, &deck);
    update(&mut cx, &deck, |deck, cx| {
        // Raw, so the window keeps showing the old size.
        deck.design_command(
            "slide.size",
            &[&(w / 2).to_string(), &(h / 2).to_string(), "true"],
            cx,
        );
        if stamped {
            let id = deck.core.active().expect("a tab");
            deck.stamp_masters(id, Mark::Text("Mi iglesia".into()), Corner::BottomRight, cx);
        }
    });
    quiet(&cx, &deck);
    // From the kernel; its lock waits for the queued write.
    let (size, kinds) = cx.update(|app| {
        let deck = deck.read(app);
        let doc = &deck.active_tab().expect("a tab").doc;
        let mut worker = deck.core.worker.lock().expect("the worker lock");
        let size = crate::design::mm100(doc.size(&mut worker).expect("the size"));
        let read =
            ely_lok::show::objects(&worker.values(doc, ely_lok::show::OBJECTS).expect("objects"))
                .expect("parses");
        let kinds = read
            .objects
            .into_iter()
            .filter(|object| !object.placeholder.is_empty())
            .map(|object| object.placeholder);
        (size, kinds.collect())
    });
    Some((picture(&mut cx, &deck, 0), kinds, size, (w, h)))
}

#[test]
fn marks_land_inside_a_page_shrunk_ahead_of_them() {
    let (Some(plain), Some(marked)) = (shrunk(false), shrunk(true)) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let (size, (w, h)) = (marked.2, marked.3);
    assert!(
        (size.0 - w / 2).abs() <= 2 && (size.1 - h / 2).abs() <= 2,
        "the page shrank first: {size:?}"
    );
    // By the old size, it would fall off the page.
    let (ink, inked) = (corner_text(&plain.0), corner_text(&marked.0));
    assert!(
        inked > ink + 20,
        "the text sits in the shrunk page's corner: {inked} against {ink}"
    );
    assert_eq!(marked.1, plain.1, "the boxes stay boxes");
}

#[test]
fn an_unreadable_logo_says_so_and_changes_nothing() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(deck) = branded(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let root = rooted(&mut cx, &deck);
    update(&mut cx, &deck, |deck, cx| deck.toggle_masters(cx));
    settle(&cx, |app| counts(app, &deck) == (1, 1));
    let before = picture(&mut cx, &deck, 0);
    let bad = dir.path().join("logo.png");
    std::fs::write(&bad, "not a picture").expect("writes");
    update(&mut cx, &deck, |deck, cx| {
        deck.pick_logo(Corner::TopRight, cx)
    });
    cx.simulate_path_prompt_response(move |_| Some(vec![bad]));
    settle(&cx, |app| said_now(app, &root));
    assert_eq!(
        picture(&mut cx, &deck, 0),
        before,
        "the master stays as it was"
    );
}

fn said_now(app: &gpui::App, root: &Entity<ely_ui::Root>) -> bool {
    let text = Deck::text(app, "show.master.bad_logo", &[("error", "")]);
    root.read(app)
        .toasts(app)
        .iter()
        .any(|(said, _)| said.starts_with(text.as_ref()))
}

#[test]
fn a_picked_logo_reaches_every_master() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(deck) = branded(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    update(&mut cx, &deck, |deck, cx| deck.toggle_masters(cx));
    settle(&cx, |app| counts(app, &deck) == (1, 1));
    update(&mut cx, &deck, |deck, cx| {
        deck.design_command("master.insert", &[], cx)
    });
    settle(&cx, |app| counts(app, &deck).0 == 2);
    // Not a PNG: the picture is turned into one.
    let logo = dir.path().join("logo.jpg");
    image::RgbImage::from_pixel(80, 40, image::Rgb([255, 159, 10]))
        .save(&logo)
        .expect("a logo");
    update(&mut cx, &deck, |deck, cx| {
        deck.pick_logo(Corner::TopRight, cx)
    });
    cx.simulate_path_prompt_response(move |_| Some(vec![logo]));
    settle(&cx, |app| {
        (0..2).all(|part| bounds(&painted(app, &deck, part), orange).is_some())
    });
}

/// The bottom left corner, where nothing starts.
fn left_corner(picture: &[u8]) -> Vec<u8> {
    let at = |at: usize| (at % 320 < 96 && at / 320 > 155).then_some(at * 4);
    (0..320 * 180)
        .filter_map(at)
        .map(|at| picture[at])
        .collect()
}

#[test]
fn a_slide_number_shows_each_slide_its_own_and_stays_saved() {
    for format in ["odp", "pptx"] {
        let dir = tempfile::tempdir().expect("a temp dir");
        let mut cx = TestAppContext::single();
        let Some(deck) = branded(&mut cx, dir.path()) else {
            eprintln!("SKIP: no LOK build");
            return;
        };
        let inked = |picture: &[u8]| {
            left_corner(picture)
                .iter()
                .filter(|&&blue| blue < 128)
                .count()
        };
        assert_eq!(
            inked(&picture(&mut cx, &deck, 0)),
            0,
            "the corner starts empty"
        );
        update(&mut cx, &deck, |deck, cx| deck.toggle_masters(cx));
        settle(&cx, |app| counts(app, &deck) == (1, 1));
        update(&mut cx, &deck, |deck, cx| {
            let id = deck.core.active().expect("a tab");
            deck.stamp_masters(id, Mark::Number, Corner::BottomLeft, cx)
        });
        update(&mut cx, &deck, |deck, cx| deck.toggle_masters(cx));
        settle(&cx, |app| counts(app, &deck) == (2, 2));
        reopened(&mut cx, &deck, dir.path().join(format!("numbers.{format}")));
        let slides = [picture(&mut cx, &deck, 0), picture(&mut cx, &deck, 1)];
        for (part, slide) in slides.iter().enumerate() {
            assert!(inked(slide) > 0, "{format}: slide {part} shows a number");
        }
        // The slides are copies; only the number differs.
        assert_ne!(
            left_corner(&slides[0]),
            left_corner(&slides[1]),
            "{format}: each its own"
        );
    }
}

#[test]
fn a_mark_queued_behind_a_text_edit_gets_its_own_box() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(deck) = branded(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    update(&mut cx, &deck, |deck, cx| deck.toggle_masters(cx));
    settle(&cx, |app| counts(app, &deck) == (1, 1));
    let held = placeholders(&mut cx, &deck);
    let before = left_corner(&picture(&mut cx, &deck, 0));
    update(&mut cx, &deck, |deck, cx| {
        // The title's text opens just ahead of the number.
        deck.design_command("object.edit", &["0", "false", "true"], cx);
        let id = deck.core.active().expect("a tab");
        deck.stamp_masters(id, Mark::Number, Corner::BottomLeft, cx)
    });
    quiet(&cx, &deck);
    let marked = cx.update(|app| {
        let deck = deck.read(app);
        let doc = &deck.active_tab().expect("a tab").doc;
        let mut worker = deck.core.worker.lock().expect("the worker lock");
        let read = worker.values(doc, ely_lok::show::OBJECTS).expect("objects");
        ely_lok::show::objects(&read)
            .expect("parses")
            .selection
            .expect("the number's box")
    });
    assert!(marked.count == 1 && !marked.editing, "{marked:?}");
    assert_eq!(placeholders(&mut cx, &deck), held, "the title stays put");
    assert_ne!(
        left_corner(&picture(&mut cx, &deck, 0)),
        before,
        "the number sits in the corner"
    );
}
