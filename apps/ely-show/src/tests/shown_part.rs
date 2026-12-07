//! R27.29: a left slide's object number selects and edits nothing.

use super::link::kernel;
use super::objects::blank;
use super::*;

#[test]
fn an_object_number_from_the_slide_just_left_selects_nothing() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(deck) = blank(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    update(&mut cx, &deck, |deck, cx| {
        deck.run_active("slide.insert", &[], cx)
    });
    settle(&cx, |app| counts(app, &deck).0 == 2);
    quiet(&cx, &deck);
    // Read on slide two; slide one shows before the reread.
    let view = cx.update(|app| deck.read(app).active_tab().expect("a tab").view.clone());
    cx.update(|app| view.update(app, |view, _| view.show_part(0)));
    let edits = cx.update(|app| view.read(app).edited());
    update(&mut cx, &deck, |deck, cx| {
        deck.object_command("object.select", &["0", "false"], cx)
    });
    quiet(&cx, &deck);
    assert_eq!(
        cx.update(|app| view.read(app).edited()),
        edits,
        "a refused number edits nothing"
    );
    let mut shown = None;
    kernel(&mut cx, &deck, |worker, doc| {
        let objects =
            ely_lok::show::objects(&worker.values(doc, ely_lok::show::OBJECTS).expect("reads"))
                .expect("parses");
        shown = Some((doc.sheets(worker).expect("the slides").current, objects));
    });
    let (part, objects) = shown.expect("read");
    assert_eq!(part, 0, "slide one shows");
    assert!(!objects.objects.is_empty(), "slide one has an object 0");
    assert!(
        objects.selection.is_none(),
        "slide two's number selected nothing here"
    );
}
