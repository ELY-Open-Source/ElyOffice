//! Countdowns over a running show.

use std::time::Duration;

use ely_office::prelude::*;
use gpui::TestAppContext;

use super::master::reopened;
use super::objects::blank;
use super::play::{three_slides, typed};
use super::{quiet, settle, update};
use crate::slideshow::{
    scoreboard::Source,
    timer::{Alarm, Phase, Spot},
};

#[test]
fn all_slides_share_a_countdown_and_one_slide_may_have_its_own() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(deck) = blank(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    three_slides(&mut cx, &deck);
    update(&mut cx, &deck, |deck, cx| {
        let tab = deck.core.active().expect("a tab");
        let all: Vec<u64> = deck.tab(tab).expect("the tab").extra.slide_ids.to_vec();
        let last = all[2];
        deck.set_timer(
            tab,
            all,
            Some(Duration::from_secs(60)),
            (Spot::Top, None, Alarm::QUIET),
            cx,
        );
        deck.set_timer(
            tab,
            vec![last],
            Some(Duration::from_secs(5)),
            (Spot::Corner, None, Alarm::QUIET),
            cx,
        );
        deck.start_show(false, cx);
    });
    settle(&cx, |app| deck.read(app).show.is_some());
    let show = cx.update(|app| deck.read(app).show.clone().expect("playing"));
    cx.update(|app| show.update(app, |show, cx| show.jump(1, cx)));
    let reads = |cx: &TestAppContext, part: usize| {
        cx.update(|app| {
            let face = show.read(app).countdown(part, app).expect("a countdown");
            (face.text, face.phase)
        })
    };
    assert_eq!(
        reads(&cx, 0),
        ("1:00".into(), Phase::Ready),
        "waits to be started"
    );
    typed(&mut cx, &show, "t");
    cx.executor().advance_clock(Duration::from_secs(10));
    assert_eq!(reads(&cx, 0), ("0:50".into(), Phase::Running));
    assert_eq!(reads(&cx, 1), reads(&cx, 0), "one clock for both");
    assert_eq!(
        reads(&cx, 2),
        ("0:05".into(), Phase::Ready),
        "its own clock"
    );
    typed(&mut cx, &show, "t");
    cx.executor().advance_clock(Duration::from_secs(10));
    assert_eq!(reads(&cx, 0), ("0:50".into(), Phase::Paused));
    typed(&mut cx, &show, "r");
    assert_eq!(reads(&cx, 0), ("1:00".into(), Phase::Ready));
    cx.update(|app| show.update(app, |show, cx| show.jump(3, cx)));
    typed(&mut cx, &show, "t");
    cx.executor().advance_clock(Duration::from_secs(6));
    assert_eq!(reads(&cx, 2), ("0:00".into(), Phase::Over));
    typed(&mut cx, &show, "t");
    assert_eq!(
        reads(&cx, 2),
        ("0:05".into(), Phase::Running),
        "a done one starts over"
    );
    typed(&mut cx, &show, "escape");
    settle(&cx, |app| deck.read(app).show.is_none());
    // The editor shares the clock; it runs on.
    let (timer, clocks) = cx.update(|app| {
        let deck = deck.read(app);
        let extra = &deck
            .tab(deck.core.active().expect("a tab"))
            .expect("the tab")
            .extra;
        let name = &extra.slide_ids[2];
        (extra.timers[name], extra.clocks.clone().expect("clocks"))
    });
    let shown = |cx: &TestAppContext| {
        cx.update(|app| {
            clocks
                .read(app)
                .face(&timer, app.background_executor().now())
        })
    };
    assert_eq!(shown(&cx).phase, Phase::Running);
    cx.executor().advance_clock(Duration::from_secs(2));
    assert_eq!(shown(&cx).text, "0:03");
    update(&mut cx, &deck, |deck, cx| {
        let tab = deck.core.active().expect("a tab");
        let name = deck.tab(tab).expect("the tab").extra.slide_ids[2];
        deck.drag_timer(tab, name, (0.25, 0.75), cx);
    });
    let moved = cx.update(|app| {
        let deck = deck.read(app);
        let extra = &deck
            .tab(deck.core.active().expect("a tab"))
            .expect("the tab")
            .extra;
        extra.timers[&extra.slide_ids[2]]
    });
    assert_eq!((moved.id, moved.at), (timer.id, Some((0.25, 0.75))));
    assert_eq!(shown(&cx).text, "0:03", "moving keeps the clock");
    // A replaced or removed countdown's clock ends; nothing redraws.
    let redraws = std::rc::Rc::new(std::cell::Cell::new(0));
    let counted = redraws.clone();
    let _watch = cx.update(|app| app.observe(&clocks, move |_, _| counted.set(counted.get() + 1)));
    let set = |cx: &mut TestAppContext, length: Option<u64>| {
        cx.update(|app| {
            deck.update(app, |deck, cx| {
                let tab = deck.core.active().expect("a tab");
                let name = deck.tab(tab).expect("the tab").extra.slide_ids[2];
                deck.set_timer(
                    tab,
                    vec![name],
                    length.map(Duration::from_secs),
                    (Spot::Corner, None, Alarm::QUIET),
                    cx,
                );
                deck.tab(tab)
                    .expect("the tab")
                    .extra
                    .timers
                    .get(&name)
                    .copied()
            })
        })
    };
    let edited = set(&mut cx, Some(30)).expect("a new countdown");
    redraws.set(0);
    cx.executor().advance_clock(Duration::from_secs(5));
    assert_eq!(redraws.get(), 0, "the edited one's old clock ended");
    cx.update(|app| clocks.update(app, |clocks, cx| clocks.toggle(edited, cx)));
    cx.executor().advance_clock(Duration::from_secs(2));
    assert!(redraws.get() >= 2, "a running one redraws each second");
    assert_eq!(set(&mut cx, None), None, "removed");
    redraws.set(0);
    // A slide list read back late changes no countdown.
    update(&mut cx, &deck, |deck, cx| {
        let tab = deck.core.active().expect("a tab");
        deck.follow_read(tab, cx);
    });
    cx.executor().advance_clock(Duration::from_secs(5));
    assert_eq!(redraws.get(), 0, "a removed running one stops redrawing");
}

/// A stand-in ElyTable with one score.
fn table(_: &[&str]) -> std::io::Result<String> {
    Ok(r#"[["Lions","3"]]"#.into())
}

#[test]
fn the_focus_swaps_in_the_editor_for_good_and_in_a_show_for_itself() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(deck) = blank(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    settle(&cx, |app| {
        deck.read(app)
            .active_tab()
            .is_some_and(|tab| !tab.extra.slides.list.is_empty())
    });
    let kept = |cx: &TestAppContext| {
        cx.update(|app| {
            let tab = deck.read(app).active_tab().expect("a tab");
            tab.extra.timers[&tab.extra.slide_ids[0]].ahead
        })
    };
    update(&mut cx, &deck, |deck, cx| {
        let tab = deck.core.active().expect("a tab");
        let name = deck.tab(tab).expect("the tab").extra.slide_ids[0];
        let minute = Some(Duration::from_secs(60));
        deck.set_timer(tab, vec![name], minute, (Spot::Top, None, Alarm::QUIET), cx);
        deck.swap_focus(tab, name, cx);
        // Editing the countdown keeps its focus.
        deck.set_timer(
            tab,
            vec![name],
            minute,
            (Spot::Corner, None, Alarm::QUIET),
            cx,
        );
        deck.start_show(false, cx);
    });
    assert!(kept(&cx));
    settle(&cx, |app| deck.read(app).show.is_some());
    let show = cx.update(|app| deck.read(app).show.clone().expect("playing"));
    let shown = |cx: &TestAppContext| {
        cx.update(|app| show.read(app).countdown(0, app).expect("a countdown").ahead)
    };
    typed(&mut cx, &show, "f");
    assert!(shown(&cx), "alone, there is nothing to swap with");
    let score = Source {
        book: "7:0".into(),
        path: None,
        name: "Game".into(),
        sheet: "A".into(),
    };
    cx.update(|app| {
        show.update(app, |show, cx| {
            show.follow_scores(vec![Some(score)], table, cx)
        })
    });
    typed(&mut cx, &show, "f");
    assert!(!shown(&cx), "the scores take the focus");
    typed(&mut cx, &show, "f");
    assert!(shown(&cx));
    typed(&mut cx, &show, "f");
    typed(&mut cx, &show, "escape");
    settle(&cx, |app| deck.read(app).show.is_none());
    assert!(kept(&cx), "the show's swaps end with it");
}

/// Which slides, in order, hold a countdown.
fn timed(cx: &TestAppContext, deck: &gpui::Entity<crate::deck::Deck>) -> Vec<bool> {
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
fn a_countdown_follows_its_slide_through_a_move_and_a_save() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(deck) = blank(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    three_slides(&mut cx, &deck);
    let third = cx.update(|app| deck.read(app).active_tab().expect("a tab").extra.slide_ids[2]);
    update(&mut cx, &deck, |deck, cx| {
        let tab = deck.core.active().expect("a tab");
        deck.set_timer(
            tab,
            vec![third],
            Some(Duration::from_secs(60)),
            (Spot::Top, None, Alarm::QUIET),
            cx,
        );
        // The third slide shows; it goes first.
        deck.run_active("slide.first", &[], cx);
    });
    quiet(&cx, &deck);
    settle(&cx, |app| {
        deck.read(app)
            .active_tab()
            .is_some_and(|tab| tab.extra.slide_ids.first() == Some(&third))
    });
    assert_eq!(
        timed(&cx, &deck),
        [true, false, false],
        "the countdown went first with its slide"
    );
    // A new slide goes ahead of it, then away.
    let count = |app: &gpui::App| {
        deck.read(app)
            .active_tab()
            .map_or(0, |tab| tab.extra.slides.list.len())
    };
    update(&mut cx, &deck, |deck, cx| {
        deck.run_active("slide.insert", &[], cx);
        deck.run_active("slide.first", &[], cx);
    });
    quiet(&cx, &deck);
    settle(&cx, |app| count(app) == 4);
    assert_eq!(
        timed(&cx, &deck),
        [false, true, false, false],
        "it stayed with its slide, now second"
    );
    update(&mut cx, &deck, |deck, cx| {
        deck.run_active("slide.delete", &[], cx)
    });
    quiet(&cx, &deck);
    settle(&cx, |app| count(app) == 3);
    assert_eq!(
        timed(&cx, &deck),
        [true, false, false],
        "first again once the new one went"
    );
    // Saved by place; reopened, the first slide keeps it.
    reopened(&mut cx, &deck, dir.path().join("moved.odp"));
    settle(&cx, |app| {
        deck.read(app)
            .active_tab()
            .is_some_and(|tab| tab.extra.slides.list.len() == 3)
    });
    // Drawing places kept data; tests draw nothing.
    assert_eq!(
        timed(&cx, &deck),
        [true, false, false],
        "reopened, the first slide has it"
    );
}
