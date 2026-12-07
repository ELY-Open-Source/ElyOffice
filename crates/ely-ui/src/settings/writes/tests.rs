use std::time::{Duration, Instant};

use ely_platform::{
    AppId,
    settings::{AppTheme, Appearance, Store, THEME, ThemePreset},
};
use gpui::TestAppContext;
use serde_json::Value;

use super::gate;

fn on_disk() -> Option<Value> {
    Store::shared()
        .expect("the store")
        .read()
        .expect("reads")
        .get(THEME)
        .cloned()
}

#[gpui::test]
fn the_last_theme_picked_is_the_one_kept_and_quitting_waits(cx: &mut TestAppContext) {
    let _root = ely_platform::test_root();
    let _turn = crate::settings::SHARED_FILE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    cx.update(|cx| {
        ely_gpui_component::init_for_tests(cx);
        crate::settings::install_defaults(cx);
        crate::theme::install(cx);
    });
    let go = gate(cx);
    cx.update(|cx| {
        crate::settings::picks::pick(THEME, ThemePreset::Paper.word().into(), cx);
        crate::settings::picks::pick(THEME, ThemePreset::Nordic.word().into(), cx);
        crate::draining::quit(cx);
    });
    cx.run_until_parked();
    assert_eq!(cx.quit_requests(), 0, "the picks still wait");
    go.send(()).expect("the gate waits");
    cx.run_until_parked();
    assert_eq!(
        on_disk(),
        Some(Value::from("nordic")),
        "the later pick wins"
    );
    assert_eq!(cx.quit_requests(), 1, "then the app quits");
}

/// Steps both apps until `done`, files watched for real.
fn until(
    a: &mut TestAppContext,
    b: &mut TestAppContext,
    done: impl Fn(&mut TestAppContext) -> bool,
) {
    let deadline = Instant::now() + Duration::from_secs(20);
    while Instant::now() < deadline {
        for cx in [&mut *a, &mut *b] {
            cx.run_until_parked();
            cx.executor().advance_clock(Duration::from_millis(200));
        }
        if done(b) {
            return;
        }
        // The watcher's thread reports in real time.
        std::thread::sleep(Duration::from_millis(20));
    }
    panic!("the other app never followed");
}

#[gpui::test]
fn another_app_follows_the_shared_theme_unless_it_keeps_its_own(
    a: &mut TestAppContext,
    b: &mut TestAppContext,
) {
    let _root = ely_platform::test_root();
    let _turn = crate::settings::SHARED_FILE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    for (cx, app) in [(&mut *a, AppId::Doc), (&mut *b, AppId::Table)] {
        // The file watcher runs on its own thread.
        cx.executor().allow_parking();
        cx.update(|cx| {
            ely_gpui_component::init_for_tests(cx);
            crate::settings::install(app, cx);
            crate::theme::install(cx);
        });
    }
    let shared =
        |cx: &mut TestAppContext| cx.update(|cx| crate::settings::app_theme::effective(cx).0);
    a.update(|cx| crate::settings::picks::pick(THEME, ThemePreset::Sage.word().into(), cx));
    until(a, b, |b| shared(b) == ThemePreset::Sage);
    let own = AppTheme {
        preset: ThemePreset::Paper,
        appearance: Appearance::Dark,
    };
    b.update(|cx| crate::settings::app_theme::set(Some(own), cx));
    a.update(|cx| crate::settings::picks::pick(THEME, ThemePreset::Graphite.word().into(), cx));
    until(a, b, |b| {
        b.update(|cx| crate::settings::current(cx).theme) == ThemePreset::Graphite
    });
    assert_eq!(shared(b), ThemePreset::Paper, "its own theme stays");
    b.update(|cx| crate::settings::app_theme::set(None, cx));
    until(a, b, |b| shared(b) == ThemePreset::Graphite);
}

#[gpui::test]
fn work_in_the_queue_runs_in_the_order_asked(cx: &mut TestAppContext) {
    let ran = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let go = gate(cx);
    // A reread asked after a write samples after it.
    for step in 1..=3 {
        let ran = std::sync::Arc::clone(&ran);
        cx.update(|cx| super::in_turn(move || ran.lock().expect("the list").push(step), cx))
            .detach();
    }
    cx.run_until_parked();
    assert!(
        ran.lock().expect("the list").is_empty(),
        "nothing passes the held write"
    );
    go.send(()).expect("the gate waits");
    cx.run_until_parked();
    assert_eq!(*ran.lock().expect("the list"), [1, 2, 3]);
}

#[gpui::test]
fn a_reread_waits_behind_the_writes_asked_before_it(cx: &mut TestAppContext) {
    let _root = ely_platform::test_root();
    let _turn = crate::settings::SHARED_FILE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    cx.update(|cx| {
        ely_gpui_component::init_for_tests(cx);
        crate::settings::install_defaults(cx);
        crate::theme::install(cx);
    });
    let theme = |cx: &mut TestAppContext| cx.update(|cx| crate::settings::current(cx).theme);
    let before = theme(cx);
    let go = gate(cx);
    // Another app wrote; the watcher and a save reread alike.
    Store::shared()
        .expect("the store")
        .set_if(THEME, Value::from("indigo"), || true)
        .expect("writes");
    cx.update(|cx| crate::settings::reread(cx).detach());
    cx.run_until_parked();
    assert_eq!(theme(cx), before, "no sample passes the held write");
    go.send(()).expect("the gate waits");
    cx.run_until_parked();
    assert_eq!(theme(cx), ThemePreset::Indigo);
}
