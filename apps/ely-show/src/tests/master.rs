//! One change reaches every slide or master, and stays.

use super::*;
use super::slides::in_window;
use crate::master::{Corner, Mark};

/// Slide or master `part`'s picture, once the deck rests.
fn picture(cx: &mut TestAppContext, deck: &Entity<Deck>, part: usize) -> Vec<u8> {
    quiet(cx, deck);
    cx.update(|app| {
        let deck = deck.read(app);
        let tab = deck.active_tab().expect("a tab");
        let mut worker = deck.core.worker.lock().expect("the worker lock");
        tab.doc.paint_part(&mut worker, (part, tab.extra.masters), (320, 180)).expect("paints")
    })
}

/// The color left of the middle, where nothing is written.
fn ground(picture: &[u8]) -> [u8; 3] {
    let at = (150 * 320 + 8) * 4;
    [picture[at + 2], picture[at + 1], picture[at]]
}

/// Saves as `path`, closes, and opens it again.
fn reopened(cx: &mut TestAppContext, deck: &Entity<Deck>, path: std::path::PathBuf) {
    quiet(cx, deck);
    let id = cx.update(|app| deck.read(app).core.active()).expect("a tab");
    let saved = path.clone();
    in_window(cx, deck, |deck, window, cx| deck.write_as(id, saved, None, window, cx));
    settle(cx, |app| deck.read(app).active_tab().is_some_and(|tab| !tab.exporting));
    quiet(cx, deck);
    update(cx, deck, |deck, cx| deck.close_tab(id, cx));
    settle(cx, |app| deck.read(app).core.tabs.is_empty());
    update(cx, deck, |deck, cx| deck.open_with(path.clone(), String::new(), cx));
    settle(cx, |app| deck.read(app).active_tab().is_some_and(|tab| tab.extra.objects.is_some()));
    quiet(cx, deck);
}

const NAVY: [u8; 3] = [0x14, 0x21, 0x3D];
const GREEN: [u8; 3] = [0x1B, 0x43, 0x32];

/// The pixels `is` takes: left, top, right, bottom.
fn bounds(picture: &[u8], is: impl Fn(&[u8]) -> bool) -> Option<[usize; 4]> {
    let found = picture.chunks(4).enumerate().filter(|(_, p)| is(p)).map(|(at, _)| (at % 320, at / 320));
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
    (0..320 * 180).filter_map(at).filter(|&at| picture[at] < 128).count()
}

/// Where the shown page's placeholders sit.
fn placeholders(cx: &mut TestAppContext, deck: &Entity<Deck>) -> Vec<(String, i64, i64, i64, i64)> {
    quiet(cx, deck);
    cx.update(|app| {
        let objects = deck.read(app).active_tab().expect("a tab").extra.objects.clone().expect("objects");
        let kept = objects.objects.into_iter().filter(|object| !object.placeholder.is_empty());
        kept.map(|o| (o.placeholder, o.rect.0, o.rect.1, o.rect.2, o.rect.3)).collect()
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
        assert_eq!(corner_text(&picture(&mut cx, &deck, 0)), 0, "the corner starts empty");
        let logo = dir.path().join("logo.png");
        image::RgbaImage::from_pixel(80, 40, image::Rgba([255, 159, 10, 255])).save(&logo).expect("a logo");
        update(&mut cx, &deck, |deck, cx| deck.masters(true, cx));
        settle(&cx, |app| counts(app, &deck) == (1, 1));
        update(&mut cx, &deck, |deck, cx| deck.design_command("master.insert", &[], cx));
        settle(&cx, |app| counts(app, &deck).0 == 2);
        let held = placeholders(&mut cx, &deck);
        assert_eq!(held.len(), 2, "a title and a body");
        for mark in [Mark::Logo(ely_lok::file_url(&logo), (80, 40)), Mark::Text("Mi iglesia".into())] {
            let before = [picture(&mut cx, &deck, 0), picture(&mut cx, &deck, 1)];
            let corner = match mark {
                Mark::Logo(..) => Corner::TopRight,
                Mark::Text(_) => Corner::BottomRight,
            };
            update(&mut cx, &deck, |deck, cx| deck.stamp_masters(mark.clone(), corner, cx));
            for (part, before) in before.iter().enumerate() {
                assert_ne!(&picture(&mut cx, &deck, part), before, "master {part} takes the mark");
            }
            assert_eq!(placeholders(&mut cx, &deck), held, "the master's own boxes stay");
        }
        update(&mut cx, &deck, |deck, cx| deck.masters(false, cx));
        settle(&cx, |app| counts(app, &deck) == (2, 2));
        pictures_match(&mut cx, &deck);
        reopened(&mut cx, &deck, dir.path().join(format!("marks.{format}")));
        for part in 0..2 {
            let picture = picture(&mut cx, &deck, part);
            let [left, top, right, bottom] = bounds(&picture, orange).expect("the logo");
            // An eighth wide, in the top right corner.
            assert!(left > 260 && right > 305 && (36..=42).contains(&(right - left + 1)), "{format} {part}: {left} {right}");
            assert!(top < 12 && bottom < 36, "{format} {part}: {top} {bottom}");
            assert!(corner_text(&picture) > 20, "{format}: slide {part} keeps the text");
        }
    }
}

#[test]
fn one_style_reaches_every_slide_and_one_slide_can_differ() {
    for format in ["odp", "pptx"] {
        let dir = tempfile::tempdir().expect("a temp dir");
        let mut cx = TestAppContext::single();
        let Some(deck) = branded(&mut cx, dir.path()) else {
            eprintln!("SKIP: no LOK build");
            return;
        };
        update(&mut cx, &deck, |deck, cx| deck.style_slides(0x14213D, cx));
        for part in 0..2 {
            assert_eq!(ground(&picture(&mut cx, &deck, part)), NAVY, "slide {part} is styled");
        }
        pictures_match(&mut cx, &deck);
        // One slide changes alone; the other keeps the style.
        let shown = cx.update(|app| deck.read(app).active_tab().expect("a tab").extra.slides.current);
        let other = 1 - shown;
        let kept = picture(&mut cx, &deck, other);
        update(&mut cx, &deck, |deck, cx| deck.fill_slide(0x1B4332, cx));
        assert_eq!(ground(&picture(&mut cx, &deck, shown)), GREEN);
        assert_eq!(picture(&mut cx, &deck, other), kept);
        let with_marks = picture(&mut cx, &deck, shown);
        update(&mut cx, &deck, |deck, cx| deck.toggle_master_objects(cx));
        assert_ne!(picture(&mut cx, &deck, shown), with_marks, "its master's marks hide");
        assert_eq!(picture(&mut cx, &deck, other), kept);
        update(&mut cx, &deck, |deck, cx| deck.toggle_master_objects(cx));
        assert_eq!(picture(&mut cx, &deck, shown), with_marks, "and show again");
        pictures_match(&mut cx, &deck);
        // A copy takes its style; a new slide does not.
        update(&mut cx, &deck, |deck, cx| deck.run_active("slide.duplicate", &[], cx));
        settle(&cx, |app| counts(app, &deck).0 == 3);
        let added = cx.update(|app| deck.read(app).active_tab().expect("a tab").extra.slides.current);
        assert_eq!(ground(&picture(&mut cx, &deck, added)), GREEN, "the copy");
        reopened(&mut cx, &deck, dir.path().join(format!("style.{format}")));
        let mut grounds: Vec<_> = (0..3).map(|part| ground(&picture(&mut cx, &deck, part))).collect();
        grounds.sort();
        assert_eq!(grounds, [NAVY, GREEN, GREEN], "{format}: saved");
    }
}
