//! Work queued ahead decides where a change lands.

use ely_lok::show::{GuideKind, Objects};

use super::link::{no_toasts, root_for};
use super::master::{pushed, rooted};
use super::objects::blank;
use super::slides::{in_window, type_in};
use super::*;
use crate::dialog::Dialog;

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
        deck.design_command(
            "slide.size",
            &[&(w / 2).to_string(), &(h / 2).to_string(), "true"],
            cx,
        );
        deck.add_guide(true, cx);
        let tab = deck.core.active().expect("a tab");
        deck.insert_media((tab, &clip), Some((1920, 1080)), cx);
    });
    let ((w, h), objects) = kernel(&mut cx, &deck);
    assert_eq!(objects.guides.len(), 1, "one guide");
    let guide = &objects.guides[0];
    assert_eq!(guide.kind, GuideKind::Vertical);
    assert!(
        (guide.at.0 - w / 2).abs() <= 2,
        "through the middle of {w}: {:?}",
        guide.at
    );
    let video = objects
        .objects
        .iter()
        .find(|object| object.kind == "media")
        .expect("the video");
    let (_, _, vw, vh) = video.rect;
    assert!(
        vw <= w * 8 / 10 + 2 && vh <= h * 8 / 10 + 2,
        "{vw} x {vh} within {w} x {h}"
    );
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
    let commands = ["slide.insert", "slide.delete", "slide.hide"];
    // The strip still shows slides when these land.
    update(&mut cx, &deck, |deck, cx| {
        deck.toggle_masters(cx);
        for command in commands {
            deck.slide_command(command, cx);
        }
    });
    settle(&cx, |app| counts(app, &deck) == (1, 1));
    quiet(&cx, &deck);
    assert_eq!(
        cx.update(|app| pushed(app, &root, "show.slide.in_masters")),
        3,
        "each refusal says so"
    );
    assert_eq!(
        cx.update(|app| counts(app, &deck)),
        (1, 1),
        "the master stays alone"
    );
    update(&mut cx, &deck, |deck, cx| deck.toggle_masters(cx));
    settle(&cx, |app| counts(app, &deck) == (2, 2));
    let hidden = cx.update(|app| {
        let slides = &deck
            .read(app)
            .active_tab()
            .expect("a tab")
            .extra
            .slides
            .list;
        slides.iter().filter(|slide| !slide.visible).count()
    });
    assert_eq!(hidden, 0, "no slide hid");
}

#[test]
fn a_guide_drag_ends_when_its_tab_goes_behind() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(deck) = blank(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    update(&mut cx, &deck, |deck, cx| deck.add_guide(true, cx));
    let guides = kernel(&mut cx, &deck).1.guides;
    assert_eq!(guides.len(), 1, "a guide to grab");
    update(&mut cx, &deck, |deck, _| {
        let tab = deck.core.active().expect("a tab");
        let at = gpui::point(gpui::px(4.0), gpui::px(4.0));
        deck.guide_drag = Some(crate::guides::Drag {
            tab,
            index: 0,
            guide: guides[0],
            at,
        });
    });
    update(&mut cx, &deck, |deck, cx| deck.new_blank(cx));
    settle(&cx, |app| deck.read(app).core.tabs.len() == 2);
    update(&mut cx, &deck, |deck, cx| deck.add_guide(false, cx));
    let (_, before) = kernel(&mut cx, &deck);
    assert!(
        cx.update(|app| deck.read(app).guide_drag.is_none()),
        "the drag ended with its tab"
    );
    update(&mut cx, &deck, |deck, cx| deck.drop_guide(cx));
    assert_eq!(
        kernel(&mut cx, &deck).1.guides,
        before.guides,
        "the other tab's guide stays"
    );
}

#[test]
fn a_chart_submitted_after_another_chart_got_marked_changes_none() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(deck) = blank(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let root = rooted(&mut cx, &deck);
    let open = |app: &gpui::App| matches!(deck.read(app).dialog, Some(Dialog::Chart(_)));
    update(&mut cx, &deck, |deck, cx| deck.ask_chart(cx));
    settle(&cx, open);
    update(&mut cx, &deck, |deck, cx| deck.chart_asked(cx));
    settle(&cx, |app| {
        let objects = deck
            .read(app)
            .active_tab()
            .and_then(|tab| tab.extra.objects.clone());
        objects.is_some_and(|objects| objects.objects.iter().any(|object| object.kind == "chart"))
    });
    let (_, objects) = kernel(&mut cx, &deck);
    let chart = objects
        .objects
        .iter()
        .position(|object| object.kind == "chart")
        .expect("a chart")
        .to_string();
    update(&mut cx, &deck, |deck, cx| {
        deck.object_command("object.deselect", &["false"], cx)
    });
    quiet(&cx, &deck);
    // A new chart's dialog, from a read with nothing marked.
    update(&mut cx, &deck, |deck, cx| deck.ask_chart(cx));
    settle(&cx, open);
    let cell = cx.update(|app| match &deck.read(app).dialog {
        Some(Dialog::Chart(editing)) => {
            editing.table.as_ref().expect("a table").series[0].1[0].clone()
        }
        _ => unreachable!("a chart dialog"),
    });
    type_in(&mut cx, &cell, "9");
    update(&mut cx, &deck, |deck, cx| {
        deck.object_command("object.select", &[&chart, "false"], cx);
        deck.chart_asked(cx);
    });
    settle(&cx, |app| {
        let text = Deck::text(app, "office.error.changed", &[]);
        root.read(app)
            .toasts(app)
            .iter()
            .any(|(said, _)| said.starts_with(text.as_ref()))
    });
    let (_, objects) = kernel(&mut cx, &deck);
    assert_eq!(
        objects
            .objects
            .iter()
            .filter(|object| object.kind == "chart")
            .count(),
        1,
        "no chart added"
    );
    let first = cx.update(|app| {
        let deck = deck.read(app);
        let mut worker = deck.core.worker.lock().expect("the worker lock");
        let read = worker
            .values(
                &deck.active_tab().expect("a tab").doc,
                ely_lok::sheet::CHART,
            )
            .expect("reads");
        ely_lok::show::slide_chart(&read)
            .expect("parses")
            .expect("the marked chart")
            .data
            .expect("a table")
            .series[0]
            .1[0]
    });
    assert_ne!(first, Some(9.0), "the marked chart kept its table");
}

#[test]
fn a_timer_asked_behind_the_master_view_opens_nothing_and_says_so() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(deck) = branded(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let root = rooted(&mut cx, &deck);
    // The strip still shows slides when the dialog is asked.
    in_window(&mut cx, &deck, |deck, window, cx| {
        deck.toggle_masters(cx);
        deck.ask_timer(window, cx);
    });
    settle(&cx, |app| {
        let text = Deck::text(app, "show.score.master", &[]);
        root.read(app)
            .toasts(app)
            .iter()
            .any(|(said, _)| said.starts_with(text.as_ref()))
    });
    quiet(&cx, &deck);
    assert!(
        cx.update(|app| deck.read(app).dialog.is_none()),
        "no timer dialog"
    );
    assert_eq!(
        cx.update(|app| pushed(app, &root, "show.score.master")),
        1,
        "said once"
    );
}
/// Whether the window said the deck changed meanwhile.
fn changed(app: &gpui::App, root: &Entity<ely_ui::Root>) -> bool {
    let text = Deck::text(app, "office.error.changed", &[]);
    root.read(app)
        .toasts(app)
        .iter()
        .any(|(said, _)| said.starts_with(text.as_ref()))
}

#[test]
fn a_timer_set_after_the_deck_changed_applies_nothing() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(deck) = branded(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let root = rooted(&mut cx, &deck);
    in_window(&mut cx, &deck, |deck, window, cx| {
        deck.ask_timer(window, cx)
    });
    settle(&cx, |app| {
        matches!(deck.read(app).dialog, Some(Dialog::Timer(_)))
    });
    // A slide added from outside while the dialog is open.
    update(&mut cx, &deck, |deck, cx| {
        deck.run_active("slide.insert", &[], cx)
    });
    quiet(&cx, &deck);
    update(&mut cx, &deck, |deck, cx| {
        deck.timer_asked(crate::slideshow::timer::dialog::Asked::This, cx)
    });
    settle(&cx, |app| changed(app, &root));
    let timers = cx.update(|app| {
        deck.read(app)
            .active_tab()
            .expect("a tab")
            .extra
            .timers
            .len()
    });
    assert_eq!(timers, 0, "no slide got a countdown");
}

#[test]
fn a_timer_asked_before_its_tab_went_behind_opens_nothing() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(deck) = blank(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let first = cx
        .update(|app| deck.read(app).core.active())
        .expect("a tab");
    update(&mut cx, &deck, |deck, cx| deck.new_blank(cx));
    settle(&cx, |app| deck.read(app).core.tabs.len() == 2);
    let second = cx
        .update(|app| deck.read(app).core.active())
        .expect("a tab");
    update(&mut cx, &deck, |deck, cx| {
        deck.core.set_active(Some(first));
        cx.notify();
    });
    quiet(&cx, &deck);
    // Asked behind queued input, then another deck comes forward.
    in_window(&mut cx, &deck, |deck, window, cx| {
        deck.run_active("slide.insert", &[], cx);
        deck.ask_timer(window, cx);
        deck.core.set_active(Some(second));
        cx.notify();
    });
    for _ in 0..100 {
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(20));
        cx.run_until_parked();
    }
    assert!(
        cx.update(|app| deck.read(app).dialog.is_none()),
        "no dialog on the other deck"
    );
}

#[test]
fn a_chart_inserted_after_its_slide_went_puts_nothing_in() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(deck) = blank(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let root = rooted(&mut cx, &deck);
    update(&mut cx, &deck, |deck, cx| {
        deck.run_active("slide.insert", &[], cx)
    });
    settle(&cx, |app| counts(app, &deck).0 == 2);
    update(&mut cx, &deck, |deck, cx| deck.ask_chart(cx));
    settle(&cx, |app| {
        matches!(deck.read(app).dialog, Some(Dialog::Chart(_)))
    });
    // The slide goes from outside while the dialog is open.
    update(&mut cx, &deck, |deck, cx| {
        deck.run_active("slide.delete", &[], cx)
    });
    settle(&cx, |app| counts(app, &deck).0 == 1);
    update(&mut cx, &deck, |deck, cx| deck.chart_asked(cx));
    settle(&cx, |app| changed(app, &root));
    let (_, objects) = kernel(&mut cx, &deck);
    assert!(
        objects.objects.iter().all(|object| object.kind != "chart"),
        "no chart on the slide left"
    );
}
#[test]
fn a_chart_inserted_after_a_slide_switch_puts_nothing_in() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(deck) = blank(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let root = rooted(&mut cx, &deck);
    update(&mut cx, &deck, |deck, cx| {
        deck.run_active("slide.insert", &[], cx)
    });
    settle(&cx, |app| counts(app, &deck).0 == 2);
    quiet(&cx, &deck);
    update(&mut cx, &deck, |deck, cx| deck.ask_chart(cx));
    settle(&cx, |app| {
        matches!(deck.read(app).dialog, Some(Dialog::Chart(_)))
    });
    // A thumbnail click: another slide, no edit.
    let view = cx.update(|app| deck.read(app).active_tab().expect("a tab").view.clone());
    cx.update(|app| view.update(app, |view, _| view.show_part(0)));
    update(&mut cx, &deck, |deck, cx| deck.chart_asked(cx));
    settle(&cx, |app| changed(app, &root));
    for part in [0, 1] {
        cx.update(|app| view.update(app, |view, _| view.show_part(part)));
        let (_, objects) = kernel(&mut cx, &deck);
        assert!(
            objects.objects.iter().all(|object| object.kind != "chart"),
            "no chart on slide {part}"
        );
    }
}
/// The kernel's marked chart and its first value.
fn marked_chart(cx: &mut TestAppContext, deck: &Entity<Deck>) -> Option<Option<f64>> {
    quiet(cx, deck);
    cx.update(|app| {
        let deck = deck.read(app);
        let mut worker = deck.core.worker.lock().expect("the worker lock");
        let read = worker
            .values(
                &deck.active_tab().expect("a tab").doc,
                ely_lok::sheet::CHART,
            )
            .expect("reads");
        let chart = ely_lok::show::slide_chart(&read).expect("parses")?;
        Some(chart.data.expect("a table").series[0].1[0])
    })
}

/// Opens the chart dialog; 9 in its first cell.
fn nine(cx: &mut TestAppContext, deck: &Entity<Deck>) -> bool {
    update(cx, deck, |deck, cx| deck.ask_chart(cx));
    settle(cx, |app| {
        matches!(deck.read(app).dialog, Some(Dialog::Chart(_)))
    });
    let (cell, changing) = cx.update(|app| match &deck.read(app).dialog {
        Some(Dialog::Chart(editing)) => (
            editing.table.as_ref().expect("a table").series[0].1[0].clone(),
            editing.changing,
        ),
        _ => unreachable!("a chart dialog"),
    });
    type_in(cx, &cell, "9");
    changing
}

#[test]
fn a_chart_edited_after_leaving_its_slide_and_coming_back_changes_none() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(deck) = blank(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let root = rooted(&mut cx, &deck);
    update(&mut cx, &deck, |deck, cx| {
        deck.run_active("slide.insert", &[], cx)
    });
    settle(&cx, |app| counts(app, &deck).0 == 2);
    quiet(&cx, &deck);
    nine(&mut cx, &deck);
    update(&mut cx, &deck, |deck, cx| deck.chart_asked(cx));
    settle(&cx, |app| {
        deck.read(app)
            .active_tab()
            .and_then(|tab| tab.extra.objects.as_ref())
            .is_some_and(|o| o.objects.iter().any(|o| o.kind == "chart"))
    });
    let chart = kernel(&mut cx, &deck)
        .1
        .objects
        .iter()
        .position(|object| object.kind == "chart")
        .expect("a chart")
        .to_string();
    update(&mut cx, &deck, |deck, cx| {
        deck.object_command("object.select", &[&chart, "false"], cx)
    });
    let before = marked_chart(&mut cx, &deck).expect("marked");
    assert!(nine(&mut cx, &deck), "the marked chart opens for editing");
    // Away and back: the mark goes, the version stays.
    let view = cx.update(|app| deck.read(app).active_tab().expect("a tab").view.clone());
    cx.update(|app| view.update(app, |view, _| view.show_part(0)));
    cx.update(|app| view.update(app, |view, _| view.show_part(1)));
    update(&mut cx, &deck, |deck, cx| deck.chart_asked(cx));
    settle(&cx, |app| changed(app, &root));
    let charts = kernel(&mut cx, &deck)
        .1
        .objects
        .iter()
        .filter(|object| object.kind == "chart")
        .count();
    assert_eq!(charts, 1, "no chart added");
    update(&mut cx, &deck, |deck, cx| {
        deck.object_command("object.select", &[&chart, "false"], cx)
    });
    assert_eq!(
        marked_chart(&mut cx, &deck),
        Some(before),
        "the chart kept its table"
    );
}

#[test]
fn a_chart_marked_on_a_master_opens_for_editing() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(deck) = branded(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    update(&mut cx, &deck, |deck, cx| deck.toggle_masters(cx));
    settle(&cx, |app| counts(app, &deck) == (1, 1));
    quiet(&cx, &deck);
    // A new chart goes on the master, marked.
    assert!(!nine(&mut cx, &deck), "nothing marked: a new chart");
    update(&mut cx, &deck, |deck, cx| deck.chart_asked(cx));
    settle(&cx, |app| deck.read(app).dialog.is_none());
    assert_eq!(
        marked_chart(&mut cx, &deck),
        Some(Some(9.0)),
        "the master's chart is marked"
    );
    assert!(
        nine(&mut cx, &deck),
        "the marked master chart opens for editing"
    );
}
#[test]
fn a_width_queued_behind_an_undo_keeps_the_undone_height() {
    use crate::design::Side;
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(deck) = blank(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    update(&mut cx, &deck, |deck, cx| {
        deck.resize(Side::Both((25_400, 15_750)), cx)
    });
    // Read-backs are twips; equal reads mean an equal size.
    let ((_, first), _) = kernel(&mut cx, &deck);
    update(&mut cx, &deck, |deck, cx| {
        deck.resize(Side::Height(19_050), cx)
    });
    let ((_, raised), _) = kernel(&mut cx, &deck);
    assert_ne!(raised, first, "the height took");
    // The fields still show 19.05 cm when the width goes.
    update(&mut cx, &deck, |deck, cx| {
        deck.run_active("edit.undo", &[], cx);
        deck.resize(Side::Width(30_000), cx);
    });
    let ((w, h), _) = kernel(&mut cx, &deck);
    assert!((w - 30_000).abs() <= 5, "the width took: {w}");
    assert_eq!(h, first, "the undone height stays exactly");
}

#[test]
fn widths_one_after_another_leave_the_height_alone() {
    use crate::design::Side;
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(deck) = blank(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    update(&mut cx, &deck, |deck, cx| {
        deck.resize(Side::Both((25_400, 19_050)), cx)
    });
    let ((_, first), _) = kernel(&mut cx, &deck);
    for width in [26_000, 27_000, 28_000] {
        update(&mut cx, &deck, |deck, cx| {
            deck.resize(Side::Width(width), cx)
        });
        let ((_, h), _) = kernel(&mut cx, &deck);
        assert_eq!(h, first, "after {width}, the height has not crept");
    }
}

#[test]
fn the_same_width_reaches_the_kernel_and_leaves_a_saved_deck_saved() {
    use crate::design::Side;
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(deck) = blank(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let root = root_for(&mut cx, &deck);
    update(&mut cx, &deck, |deck, cx| {
        deck.resize(Side::Both((25_400, 19_050)), cx)
    });
    let id = cx.update(|app| deck.read(app).core.active().expect("a tab"));
    let path = dir.path().join("saved.odp");
    in_window(&mut cx, &deck, |deck, window, cx| {
        deck.write_as(id, path.clone(), None, window, cx)
    });
    settle(&cx, |app| {
        let deck = deck.read(app);
        !deck.exporting(id) && deck.active_tab().is_some_and(|tab| !tab.dirty(app))
    });
    let steps = undo_steps(&mut cx, &deck);
    let sent = cx.update(|app| {
        deck.read(app)
            .active_tab()
            .expect("a tab")
            .view
            .read(app)
            .sent()
    });
    update(&mut cx, &deck, |deck, cx| {
        deck.resize(Side::Width(25_400), cx)
    });
    quiet(&cx, &deck);
    let now = cx.update(|app| {
        deck.read(app)
            .active_tab()
            .expect("a tab")
            .view
            .read(app)
            .sent()
    });
    assert_eq!(now, sent + 1, "the width went to the kernel");
    assert!(
        cx.update(|app| !deck.read(app).active_tab().expect("a tab").dirty(app)),
        "still saved"
    );
    assert_eq!(undo_steps(&mut cx, &deck), steps, "no undo step");
    no_toasts(&mut cx, &root);
}

#[test]
fn the_shown_width_again_after_an_undo_sets_it_again() {
    use crate::design::Side;
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(deck) = blank(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    update(&mut cx, &deck, |deck, cx| {
        deck.resize(Side::Both((25_400, 19_050)), cx)
    });
    update(&mut cx, &deck, |deck, cx| {
        deck.resize(Side::Width(30_000), cx)
    });
    let ((wide, _), _) = kernel(&mut cx, &deck);
    let (id, stale) = cx.update(|app| {
        let tab = deck.read(app).active_tab().expect("a tab");
        (tab.id, tab.extra.design.as_ref().expect("a design").size)
    });
    update(&mut cx, &deck, |deck, cx| {
        deck.run_active("edit.undo", &[], cx)
    });
    let ((narrow, _), _) = kernel(&mut cx, &deck);
    assert_ne!(narrow, wide, "the undo landed");
    // The undo landed; the panel's read still says 30 cm.
    update(&mut cx, &deck, |deck, cx| {
        let tab = deck.tab_mut(id).expect("the tab");
        tab.extra.design.as_mut().expect("a design").size = stale;
        tab.extra.size_asked = None;
        assert_eq!(tab.extra.shown_size().0, 30_000, "30 cm shows");
        deck.resize(Side::Width(30_000), cx);
    });
    let ((w, _), _) = kernel(&mut cx, &deck);
    assert_eq!(w, wide, "the width is 30 cm again");
}

#[test]
fn a_width_four_hundredths_of_a_millimetre_off_still_changes() {
    use crate::design::Side;
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(deck) = blank(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    update(&mut cx, &deck, |deck, cx| {
        deck.resize(Side::Both((25_404, 19_050)), cx)
    });
    let ((before, _), _) = kernel(&mut cx, &deck);
    update(&mut cx, &deck, |deck, cx| {
        deck.resize(Side::Width(25_400), cx)
    });
    let ((after, _), _) = kernel(&mut cx, &deck);
    assert!(after < before, "25.40 cm took: {before} then {after}");
}

#[test]
fn an_undo_with_no_history_leaves_a_saved_deck_saved() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some(deck) = blank(&mut cx, dir.path()) else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let root = root_for(&mut cx, &deck);
    let id = cx.update(|app| deck.read(app).core.active().expect("a tab"));
    let path = dir.path().join("saved.odp");
    in_window(&mut cx, &deck, |deck, window, cx| {
        deck.write_as(id, path.clone(), None, window, cx)
    });
    settle(&cx, |app| {
        let deck = deck.read(app);
        !deck.exporting(id) && deck.active_tab().is_some_and(|tab| !tab.dirty(app))
    });
    assert_eq!(undo_steps(&mut cx, &deck), 0, "a new deck has no history");
    update(&mut cx, &deck, |deck, cx| {
        deck.run_active("edit.undo", &[], cx)
    });
    quiet(&cx, &deck);
    assert!(
        cx.update(|app| !deck.read(app).active_tab().expect("a tab").dirty(app)),
        "still saved"
    );
    no_toasts(&mut cx, &root);
}
