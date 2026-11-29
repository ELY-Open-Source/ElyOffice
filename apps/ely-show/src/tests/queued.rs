//! Work queued ahead decides where a change lands.

use ely_lok::show::{GuideKind, Objects};

use super::master::{rooted, said};
use super::objects::blank;
use super::*;

/// The shown page's size and objects, from the kernel.
fn kernel(cx: &mut TestAppContext, deck: &Entity<Deck>) -> ((i64, i64), Objects) {
    quiet(cx, deck);
    // The lock waits for queued writes.
    cx.update(|app| {
        let deck = deck.read(app);
        let doc = &deck.active_tab().expect("a tab").doc;
        let mut worker = deck.core.worker.lock().expect("the worker lock");
        let size = crate::design::mm100(doc.size(&mut worker).expect("the size"));
        let read = worker.values(doc, ely_lok::show::OBJECTS).expect("objects");
        (size, ely_lok::show::objects(&read).expect("parses"))
    })
}

#[test]
fn a_guide_and_a_video_queued_behind_a_resize_fit_the_new_size() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(deck) = blank(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let ((w, h), _) = kernel(&mut cx, &deck);
    let clip = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/media/clip.mp4");
    update(&mut cx, &deck, |deck, cx| {
        // Raw, so the window keeps showing the old size.
        deck.design_command("slide.size", &[&(w / 2).to_string(), &(h / 2).to_string(), "true"], cx);
        deck.add_guide(true, cx);
        let tab = deck.core.active().expect("a tab");
        deck.insert_media((tab, &clip), Some((1920, 1080)), cx);
    });
    let ((w, h), objects) = kernel(&mut cx, &deck);
    assert_eq!(objects.guides.len(), 1, "one guide");
    let guide = &objects.guides[0];
    assert_eq!(guide.kind, GuideKind::Vertical);
    assert!((guide.at.0 - w / 2).abs() <= 2, "through the middle of {w}: {:?}", guide.at);
    let video = objects.objects.iter().find(|object| object.kind == "media").expect("the video");
    let (_, _, vw, vh) = video.rect;
    assert!(vw <= w * 8 / 10 + 2 && vh <= h * 8 / 10 + 2, "{vw} x {vh} within {w} x {h}");
}

#[test]
fn slide_commands_queued_behind_the_master_view_change_nothing_and_say_so() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(deck) = branded(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let root = rooted(&mut cx, &deck);
    let commands = ["slide.new", "slide.delete", "slide.hide"];
    // The strip still shows slides when these land.
    update(&mut cx, &deck, |deck, cx| {
        deck.toggle_masters(cx);
        for command in commands {
            deck.slide_command(command, cx);
        }
    });
    settle(&cx, |app| counts(app, &deck) == (1, 1));
    quiet(&cx, &deck);
    assert_eq!(said(&mut cx, &root, "show.slide.in_masters"), 3, "each refusal says so");
    assert_eq!(cx.update(|app| counts(app, &deck)), (1, 1), "the master stays alone");
    update(&mut cx, &deck, |deck, cx| deck.toggle_masters(cx));
    settle(&cx, |app| counts(app, &deck) == (2, 2));
    let hidden = cx.update(|app| {
        let slides = &deck.read(app).active_tab().expect("a tab").extra.slides.list;
        slides.iter().filter(|slide| !slide.visible).count()
    });
    assert_eq!(hidden, 0, "no slide hid");
}
