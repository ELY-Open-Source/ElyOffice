//! Countdowns keep to their slide as slides move and go.

use std::time::Duration;

use ely_office::prelude::*;
use gpui::{Entity, TestAppContext};

use super::objects::blank;
use super::play::three_slides;
use super::slides::in_window;
use super::{quiet, settle, update};
use crate::deck::Deck;
use crate::slideshow::timer::{Alarm, Phase, Spot};

/// Three slides, the third shown with a minute's countdown.
pub(super) fn timed_third(
    cx: &mut TestAppContext,
    dir: &std::path::Path,
) -> Option<(Entity<Deck>, u64)> {
    let deck = blank(cx, dir)?;
    three_slides(cx, &deck);
    let third = cx.update(|app| deck.read(app).active_tab().expect("a tab").extra.slide_ids[2]);
    update(cx, &deck, |deck, cx| {
        let tab = deck.core.active().expect("a tab");
        deck.set_timer(
            tab,
            vec![third],
            Some(Duration::from_secs(60)),
            (Spot::Top, None, Alarm::QUIET),
            cx,
        );
    });
    Some((deck, third))
}

/// Which slides, in order, hold a countdown.
pub(super) fn timed(cx: &TestAppContext, deck: &Entity<Deck>) -> Vec<bool> {
    cx.update(|app| {
        let tab = deck.read(app).active_tab().expect("a tab");
        tab.extra
            .slide_ids
            .iter()
            .map(|slide| tab.extra.timers.contains_key(slide))
            .collect()
    })
}

#[test]
fn a_save_right_after_a_move_keeps_the_countdown_on_its_slide() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((deck, _)) = timed_third(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let id = cx
        .update(|app| deck.read(app).core.active())
        .expect("a tab");
    let path = dir.path().join("moved.odp");
    let saved = path.clone();
    // Saved before the slide list is read again.
    in_window(&mut cx, &deck, |deck, window, cx| {
        deck.run_active("slide.first", &[], cx);
        deck.write_as(id, saved, None, window, cx);
    });
    settle(&cx, |app| {
        deck.read(app)
            .active_tab()
            .is_some_and(|tab| tab.name == "moved.odp" && !tab.exporting)
    });
    quiet(&cx, &deck);
    update(&mut cx, &deck, |deck, cx| deck.close_tab(id, cx));
    settle(&cx, |app| deck.read(app).core.tabs.is_empty());
    update(&mut cx, &deck, |deck, cx| {
        deck.open_with(path.clone(), String::new(), cx)
    });
    settle(&cx, |app| {
        deck.read(app)
            .active_tab()
            .is_some_and(|tab| tab.extra.slide_ids.len() == 3)
    });
    quiet(&cx, &deck);
    assert_eq!(
        timed(&cx, &deck),
        [true, false, false],
        "the file keeps it on the moved slide"
    );
}

#[test]
fn a_show_started_right_after_a_move_times_the_moved_slide() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((deck, _)) = timed_third(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    update(&mut cx, &deck, |deck, cx| {
        deck.run_active("slide.first", &[], cx);
        deck.start_show(false, cx);
    });
    settle(&cx, |app| deck.read(app).show.is_some());
    let show = cx.update(|app| deck.read(app).show.clone().expect("playing"));
    let shown: Vec<bool> = cx.update(|app| {
        (0..3)
            .map(|part| show.read(app).countdown(part, app).is_some())
            .collect()
    });
    assert_eq!(
        shown,
        [true, false, false],
        "the copy and its countdowns share one order"
    );
}

#[test]
fn a_show_started_from_the_masters_keeps_the_countdowns() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((deck, _)) = timed_third(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    update(&mut cx, &deck, |deck, cx| deck.toggle_masters(cx));
    quiet(&cx, &deck);
    settle(&cx, |app| {
        deck.read(app)
            .active_tab()
            .is_some_and(|tab| tab.extra.masters)
    });
    update(&mut cx, &deck, |deck, cx| deck.start_show(false, cx));
    settle(&cx, |app| deck.read(app).show.is_some());
    let show = cx.update(|app| deck.read(app).show.clone().expect("playing"));
    let shown: Vec<bool> = cx.update(|app| {
        (0..3)
            .map(|part| show.read(app).countdown(part, app).is_some())
            .collect()
    });
    assert_eq!(shown, [false, false, true], "the normal slides keep theirs");
}

#[test]
fn deleting_a_timed_slide_holds_its_countdown() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((deck, third)) = timed_third(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let (timer, clocks) = cx.update(|app| {
        let extra = &deck.read(app).active_tab().expect("a tab").extra;
        (extra.timers[&third], extra.clocks.clone().expect("clocks"))
    });
    let phase = |cx: &TestAppContext| {
        cx.update(|app| {
            clocks
                .read(app)
                .face(&timer, app.background_executor().now())
                .phase
        })
    };
    cx.update(|app| clocks.update(app, |clocks, cx| clocks.toggle(timer, cx)));
    assert_eq!(phase(&cx), Phase::Running, "started");
    // The third slide shows; it goes.
    update(&mut cx, &deck, |deck, cx| {
        deck.run_active("slide.delete", &[], cx)
    });
    quiet(&cx, &deck);
    settle(&cx, |app| {
        deck.read(app)
            .active_tab()
            .is_some_and(|tab| tab.extra.slide_ids.len() == 2)
    });
    assert!(
        cx.update(|app| deck
            .read(app)
            .active_tab()
            .expect("a tab")
            .extra
            .timers
            .contains_key(&third)),
        "kept for undo"
    );
    assert_eq!(phase(&cx), Phase::Paused, "its clock waits");
}
