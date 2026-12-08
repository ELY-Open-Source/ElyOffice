//! #209: every tab's changes follow the colour choice.

use super::*;

/// Ely's insertion colour.
const BLUE: [u8; 3] = [0x2b, 0x6c, 0xb0];

/// The active tab's view and document.
fn active(cx: &mut TestAppContext, docs: &Entity<Docs>) -> (Entity<LokView>, ely_lok::Doc) {
    cx.update(|app| {
        let tab = docs.read(app).active_tab().expect("a tab");
        (tab.view.clone(), tab.doc.clone())
    })
}

/// A new tab with one tracked insertion.
fn inserted(cx: &mut TestAppContext, docs: &Entity<Docs>) -> ely_lok::Doc {
    blank(cx, docs);
    type_into(cx, docs, "Kept ");
    with_window(cx, docs, |docs, window, cx| {
        docs.on_track(&TrackChanges, window, cx)
    });
    let (view, doc) = active(cx, docs);
    settle(cx, |app| {
        view.read(app).state(".uno:TrackChanges") == Some("true")
    });
    type_into(cx, docs, "INSERTED WORDS");
    doc
}

/// How many pixels of `doc`'s first lines are Ely's blue.
fn blue(app: &gpui::App, docs: &Entity<Docs>, doc: &ely_lok::Doc) -> usize {
    let worker = docs.read(app).core.worker.clone();
    let tile = doc
        .paint_tile(
            &mut worker.lock().expect("the worker lock"),
            (0, 0, 6000, 3000),
            (1200, 600),
        )
        .expect("the tile paints");
    let close = |a: [u8; 3]| a.iter().zip(BLUE).all(|(x, y)| x.abs_diff(y) <= 4);
    tile.pixels
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|px| close([px[0], px[1], px[2]]) || close([px[2], px[1], px[0]]))
        .count()
}

/// Waits until `doc` shows Ely's blue, or none.
#[track_caller]
fn shows(cx: &TestAppContext, docs: &Entity<Docs>, doc: &ely_lok::Doc, want: bool) {
    settle(cx, |app| (blue(app, docs, doc) > 200) == want);
}

#[test]
fn the_colour_choice_reaches_new_tabs_an_engine_left_otherwise_and_the_original() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(docs) = docs(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    cx.update(ely_gpui_component::init_for_tests);
    let first = inserted(&mut cx, &docs);
    let review = panel(&mut cx, &docs);
    settle(&cx, |app| review.read(app).changes.len() == 1);
    assert_eq!(
        cx.update(|app| blue(app, &docs, &first)),
        0,
        "by reviser at first"
    );
    cx.update(|app| review.update(app, |review, cx| review.colour_by_kind(true, cx)));
    shows(&cx, &docs, &first, true);
    assert!(
        cx.update(|app| ely_ui::settings::switches::on(ely_ui::settings::switches::BY_KIND, app)),
        "the choice is kept"
    );
    // A later tab follows; so does one whose engine forgot.
    let second = inserted(&mut cx, &docs);
    shows(&cx, &docs, &second, true);
    cx.update(|app| {
        let worker = docs.read(app).core.worker.clone();
        worker
            .lock()
            .expect("the worker lock")
            .run(&second, "track.colours", &["", ""])
            .expect("the engine forgets");
    });
    shows(&cx, &docs, &first, false);
    let third = inserted(&mut cx, &docs);
    shows(&cx, &docs, &third, true);
    shows(&cx, &docs, &first, true);
    // The Original copy comes and goes; the choice stays.
    cx.update(|app| review.update(app, |review, cx| review.show_as("original", cx)));
    settle(&cx, |app| review.read(app).original.is_some());
    cx.update(|app| review.update(app, |review, cx| review.show_as("markup", cx)));
    settle(&cx, |app| review.read(app).original.is_none());
    shows(&cx, &docs, &third, true);
    cx.update(|app| review.update(app, |review, cx| review.colour_by_kind(false, cx)));
    shows(&cx, &docs, &third, false);
}

#[test]
fn a_colour_queued_before_the_choice_never_wins() {
    // Each seed orders the two tabs' work differently.
    for seed in 0..6 {
        let dir = tempfile::tempdir().expect("a temp dir");
        let mut cx = TestAppContext::build(gpui::TestDispatcher::new(seed), None);
        let Some(docs) = docs(&mut cx, dir.path()) else {
            eprintln!("SKIP: no LOK build");
            return;
        };
        cx.update(ely_gpui_component::init_for_tests);
        inserted(&mut cx, &docs);
        let stale = cx.update(|app| docs.read(app).active_tab().expect("a tab").id);
        let shown = inserted(&mut cx, &docs);
        let review = panel(&mut cx, &docs);
        cx.update(|app| docs.update(app, |docs, cx| docs.follow_colours(stale, cx)));
        cx.update(|app| review.update(app, |review, cx| review.colour_by_kind(true, cx)));
        settle(&cx, |app| {
            docs.read(app)
                .core
                .tabs
                .iter()
                .all(|tab| tab.view.read(app).settled())
        });
        shows(&cx, &docs, &shown, true);
    }
}
