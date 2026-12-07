use std::{cell::RefCell, rc::Rc};

use futures::channel::oneshot;
use gpui::{AppContext as _, Empty, TestAppContext};

use super::{Write, hold, quit, quit_with_last_window, write};

/// A write that ends when its sender says.
fn gated(cx: &mut TestAppContext) -> (Write, oneshot::Sender<()>) {
    let (go, wait) = oneshot::channel();
    let task = cx.update(|cx| {
        cx.background_spawn(async move {
            wait.await.ok();
        })
    });
    (write(task), go)
}

#[gpui::test]
fn closing_the_last_window_quits_only_after_the_writes(cx: &mut TestAppContext) {
    let (pending, go) = gated(cx);
    cx.update(|cx| {
        hold(move || Some(pending.clone()), cx);
        quit_with_last_window(cx);
    });
    let window = cx.add_window(|_, _| Empty);
    cx.update(|cx| crate::tray::testing::opened(ely_platform::AppId::Doc, window.into(), cx));
    window
        .update(cx, |_, window, _| window.remove_window())
        .expect("the window lives");
    cx.run_until_parked();
    assert_eq!(cx.quit_requests(), 0, "the write still runs");
    go.send(()).expect("the write waits");
    cx.run_until_parked();
    assert_eq!(cx.quit_requests(), 1, "then the app quits");
}

#[gpui::test]
fn a_second_quit_shares_the_wait_and_later_writes_are_awaited(cx: &mut TestAppContext) {
    let (first, go_first) = gated(cx);
    let queue = Rc::new(RefCell::new(first));
    let held = Rc::clone(&queue);
    cx.update(|cx| hold(move || Some(held.borrow().clone()), cx));
    cx.update(quit);
    cx.update(quit);
    // A write asked while quitting joins the wait.
    let (second, go_second) = gated(cx);
    *queue.borrow_mut() = second;
    go_first.send(()).expect("the first waits");
    cx.run_until_parked();
    assert_eq!(cx.quit_requests(), 0, "the later write still runs");
    go_second.send(()).expect("the second waits");
    cx.run_until_parked();
    assert_eq!(cx.quit_requests(), 1, "one quit, after both");
}

#[gpui::test]
fn work_that_came_during_the_wait_stops_the_quit(cx: &mut TestAppContext) {
    let (pending, go) = gated(cx);
    cx.update(|cx| {
        hold(move || Some(pending.clone()), cx);
        super::quit_unless(cx, |_| true);
    });
    go.send(()).expect("the write waits");
    cx.run_until_parked();
    assert_eq!(cx.quit_requests(), 0, "a new document keeps the app");
    cx.update(quit);
    assert_eq!(cx.quit_requests(), 1, "a later quit is not stuck behind it");
}
