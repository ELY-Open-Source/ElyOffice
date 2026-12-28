//! Steps through changes in a drawn window.

use ely_office::prelude::*;
use gpui::TestAppContext;

use super::super::*;
use super::{colours::tracked, panel};
use crate::props::bar_tests::{frames, typed};
use crate::tests::{settle, settled, with_window};

#[test]
fn a_step_saves_nothing_and_one_without_a_place_says_so() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let mut cx = TestAppContext::single();
    let Some((docs, mut shown)) = typed(&mut cx, dir.path(), "Words") else {
        eprintln!("SKIP: no LOK build");
        return;
    };
    let root = crate::tests::words::rooted(&mut cx, &docs);
    let file = tracked(dir.path(), "tracked.fodt");
    with_window(&mut cx, &docs, |docs, _, cx| docs.open_file(file, cx));
    settle(&cx, |app| docs.read(app).core.tabs.len() == 2);
    settled(&cx, &docs);
    let review = panel(&mut cx, &docs);
    settle(&cx, |app| review.read(app).changes.len() == 1);
    frames(&mut shown);
    let view = cx.update(|app| docs.read(app).active_tab().expect("a tab").view.clone());
    shown.update(|window, app| {
        let focus = view.read(app).focus_handle().clone();
        window.focus(&focus, app);
    });
    frames(&mut shown);
    let was = cx.update(|app| view.read(app).cursor());
    let index = cx.update(|app| review.read(app).changes[0].index);
    shown.dispatch_action(NextChange);
    settle(&cx, |app| {
        view.read(app).cursor() != was && review.read(app).card.open == Some(index)
    });
    settled(&cx, &docs);
    cx.update(|app| {
        let tab = docs.read(app).active_tab().expect("a tab");
        assert!(!tab.dirty(app), "a step leaves nothing to save");
    });

    // A change the engine gives no place for.
    let nowhere = cx.update(|app| Docs::text(app, "doc.nav.nowhere", &[]));
    shown.update(|window, app| {
        review.update(app, |review, _| review.changes[0].anchor = None);
        window.dispatch_action(Box::new(PrevChange), app);
    });
    settle(&cx, |app| {
        let toasts = root.read(app).toasts(app);
        toasts.iter().any(|(text, _)| *text == nowhere)
    });
}
