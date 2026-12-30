//! What a pre-filled find takes, and what a miss leaves.

use ely_office::{FindNext, prelude::*};
use gpui::{Entity, Focusable as _, TestAppContext};

use super::{finder, total};
use crate::docs::Docs;
use crate::props::bar_tests::{frames, typed};
use crate::tests::{blank, settle, settled, type_into};

#[test]
fn a_closed_finds_words_never_steer_the_next_one() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((docs, mut shown)) = typed(&mut cx, dir.path(), "alpha") else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let view = cx.update(|app| docs.read(app).active_tab().expect("a tab").view.clone());
    cx.update(|app| docs.update(app, |docs, cx| docs.run_active("edit.select_all", &[], cx)));
    settle(&cx, |app| !view.read(app).selection().is_empty());
    // Both ask before either answer comes.
    shown.update(|window, app| {
        docs.update(app, |docs, cx| {
            docs.open_find(false, window, cx);
            docs.close_find(window, cx);
            docs.open_find(true, window, cx);
        })
    });
    settle(&cx, |app| {
        let finder = docs.read(app).core.finder.as_ref();
        finder.is_some_and(|finder| finder.query.read(app).text() == "alpha")
    });
    settled(&cx, &docs);
    shown.update(|window, app| {
        let finder = docs.read(app).core.finder.as_ref().expect("open");
        let field = finder.replace.as_ref().expect("a Replace field");
        assert!(
            field.focus_handle(app).is_focused(window),
            "the second one's own answer moves on to Replace"
        );
    });
}

#[test]
fn a_find_over_the_original_takes_its_words() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((docs, mut shown)) = typed(&mut cx, dir.path(), "alpha") else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let review = crate::review::tests::panel(&mut cx, &docs);
    cx.update(|app| review.update(app, |review, cx| review.show_as("original", cx)));
    settle(&cx, |app| review.read(app).original_view().is_some());
    frames(&mut shown);
    let original = cx.update(|app| review.read(app).original_view().expect("it shows"));
    settle(&cx, |app| !original.read(app).pages().is_empty());
    cx.update(|app| {
        original.update(app, |view, _| {
            view.run("edit.select_all", &[]).expect("selects");
        })
    });
    settle(&cx, |app| !original.read(app).selection().is_empty());
    cx.update(|app| {
        let tab = docs.read(app).active_tab().expect("a tab");
        assert!(tab.view.read(app).selection().is_empty(), "none behind it");
    });
    shown.update(|window, app| docs.update(app, |docs, cx| docs.open_find(false, window, cx)));
    settle(&cx, |app| {
        let finder = docs.read(app).core.finder.as_ref();
        finder.is_some_and(|finder| finder.query.read(app).text() == "alpha")
    });
}

/// Tracked words: the original has one alpha, the markup two.
#[test]
fn a_find_counts_and_steps_in_the_original_while_it_shows() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((docs, mut shown)) = typed(&mut cx, dir.path(), "alpha") else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let review = crate::review::tests::panel(&mut cx, &docs);
    cx.update(|app| docs.update(app, |docs, cx| docs.run_active("track.toggle", &[], cx)));
    settled(&cx, &docs);
    type_into(&mut cx, &docs, " alpha");
    settled(&cx, &docs);
    shown.update(|window, app| docs.update(app, |docs, cx| docs.open_find(false, window, cx)));
    let query = finder(&cx, &docs, |finder| finder.query.clone());
    cx.update(|app| query.update(app, |query, cx| query.set_text("alpha", cx)));
    settle(&cx, |app| total(app, &docs) == Some(2));

    let show = |cx: &mut TestAppContext, how: &str| {
        cx.update(|app| review.update(app, |review, cx| review.show_as(how, cx)))
    };
    show(&mut cx, "original");
    settle(&cx, |app| review.read(app).original_view().is_some());
    settle(&cx, |app| total(app, &docs) == Some(1));
    let original = cx.update(|app| review.read(app).original_view().expect("it shows"));
    let own = cx.update(|app| docs.read(app).active_tab().expect("a tab").view.clone());
    let before = cx.update(|app| own.read(app).selection().to_vec());
    cx.update(|app| docs.update(app, |docs, cx| docs.step(true, cx)));
    settle(&cx, |app| original.read(app).selects_found());
    settle(&cx, |app| finder_at(app, &docs) == Some(0));
    assert_eq!(
        cx.update(|app| own.read(app).selection().to_vec()),
        before,
        "the document behind stays"
    );

    let left = |cx: &TestAppContext| cx.update(|app| docs.read(app).back.len());
    assert_eq!(left(&cx), 0, "Back has no place in the original");

    show(&mut cx, "markup");
    settle(&cx, |app| total(app, &docs) == Some(2));
    assert!(cx.update(|app| review.read(app).original_view().is_none()));
    for at in [0, 1] {
        let before = finder(&cx, &docs, |finder| finder.current);
        cx.update(|app| docs.update(app, |docs, cx| docs.step(true, cx)));
        settle(&cx, |app| {
            let now = finder_at(app, &docs);
            now.is_some() && now != before
        });
        assert_eq!(left(&cx), 1, "step {at} in the document");
    }
}

#[test]
fn another_tabs_original_hears_no_search() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((docs, mut shown)) = typed(&mut cx, dir.path(), "alpha") else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let first = cx.update(|app| docs.read(app).core.active());
    shown.update(|window, app| docs.update(app, |docs, cx| docs.open_find(false, window, cx)));
    let query = finder(&cx, &docs, |finder| finder.query.clone());
    cx.update(|app| query.update(app, |query, cx| query.set_text("alpha", cx)));
    settle(&cx, |app| total(app, &docs) == Some(1));

    let second = blank(&mut cx, &docs);
    type_into(&mut cx, &docs, "alpha alpha");
    let review = crate::review::tests::panel(&mut cx, &docs);
    cx.update(|app| review.update(app, |review, cx| review.show_as("original", cx)));
    settle(&cx, |app| review.read(app).original_view().is_some());
    let original = cx.update(|app| review.read(app).original_view().expect("it shows"));
    settle(&cx, |app| !original.read(app).pages().is_empty());
    let asked = cx.update(|app| original.read(app).search().0);

    for tab in [first, Some(second), first] {
        cx.update(|app| {
            docs.update(app, |docs, cx| {
                docs.core.set_active(tab);
                cx.notify();
            })
        });
        settled(&cx, &docs);
    }
    settle(&cx, |app| finder_settled(app, &docs));
    assert_eq!(cx.update(|app| original.read(app).search().0), asked);
    assert_eq!(cx.update(|app| total(app, &docs)), Some(1));
    cx.update(|app| docs.update(app, |docs, cx| docs.step(true, cx)));
    settle(&cx, |app| finder_at(app, &docs) == Some(0));
}

fn finder_settled(app: &gpui::App, docs: &Entity<Docs>) -> bool {
    let finder = docs.read(app).core.finder.as_ref();
    finder.is_some_and(|finder| finder.pending.is_empty() && finder.queued.is_empty())
}

fn finder_at(app: &gpui::App, docs: &Entity<Docs>) -> Option<usize> {
    let finder = docs.read(app).core.finder.as_ref();
    finder.and_then(|finder| finder.current)
}

#[test]
fn a_miss_leaves_back_alone_and_a_hit_marks_it_once() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((docs, mut shown)) = typed(&mut cx, dir.path(), "alpha beta") else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let mut steps = |cx: &mut TestAppContext, words: &str| {
        shown.update(|window, app| docs.update(app, |docs, cx| docs.open_find(false, window, cx)));
        let query = super::finder(cx, &docs, |finder| finder.query.clone());
        cx.update(|app| query.update(app, |field, cx| field.set_text(words, cx)));
        for _ in 0..2 {
            shown.update(|window, app| {
                docs.update(app, |docs, cx| docs.on_find_next(&FindNext, window, cx))
            });
            settle(cx, |app| {
                let finder = docs.read(app).core.finder.as_ref().expect("open");
                finder.pending.is_empty() && finder.queued.is_empty()
            });
            settled(cx, &docs);
        }
        cx.update(|app| docs.read(app).back.len())
    };
    assert_eq!(steps(&mut cx, "nowhere"), 0, "nothing was left");
    assert_eq!(steps(&mut cx, "beta"), 1, "two steps leave one place");
}

#[test]
fn a_search_given_up_leaves_no_place_behind() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((docs, mut shown)) = typed(&mut cx, dir.path(), "alpha beta") else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let answered = |cx: &mut TestAppContext| {
        settle(cx, |app| {
            let finder = docs.read(app).core.finder.as_ref();
            finder.is_none_or(|finder| finder.pending.is_empty() && finder.queued.is_empty())
        });
        settled(cx, &docs);
    };
    let asks = |shown: &mut gpui::VisualTestContext, cx: &mut TestAppContext| {
        shown.update(|window, app| docs.update(app, |docs, cx| docs.open_find(false, window, cx)));
        let query = super::finder(cx, &docs, |finder| finder.query.clone());
        cx.update(|app| query.update(app, |field, cx| field.set_text("nowhere", cx)));
        answered(cx);
        query
    };
    // The words change before the miss is told.
    let query = asks(&mut shown, &mut cx);
    shown.update(|window, app| {
        docs.update(app, |docs, cx| {
            docs.on_find_next(&FindNext, window, cx);
            let finder = docs.core.finder.as_ref().expect("open");
            assert!(!finder.pending.is_empty(), "the step is asked");
        });
        query.update(app, |field, cx| field.set_text("absent", cx));
    });
    answered(&mut cx);
    assert_eq!(cx.update(|app| docs.read(app).back.len()), 0, "new words");
    // The box closes before it.
    shown.update(|window, app| {
        docs.update(app, |docs, cx| {
            docs.on_find_next(&FindNext, window, cx);
            docs.close_find(window, cx);
        })
    });
    answered(&mut cx);
    assert_eq!(cx.update(|app| docs.read(app).back.len()), 0, "closed");
    // Back, then a jump from the same place, before it.
    asks(&mut shown, &mut cx);
    shown.update(|window, app| {
        docs.update(app, |docs, cx| {
            docs.on_find_next(&FindNext, window, cx);
            docs.on_back(&crate::navigate::GoBack, window, cx);
            docs.mark_place(cx);
        })
    });
    answered(&mut cx);
    let left = cx.update(|app| docs.read(app).back.len());
    assert_eq!(left, 1, "the jump's own place stays");
}
