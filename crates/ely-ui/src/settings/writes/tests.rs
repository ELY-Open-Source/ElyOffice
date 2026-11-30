use std::time::{Duration, Instant};

use ely_platform::{
    AppId,
    settings::{Appearance, AppTheme, Store, THEME, ThemePreset},
};
use futures::channel::oneshot;
use gpui::{AppContext as _, TestAppContext};
use serde_json::Value;

/// Holds the queue until the sender says.
fn gate(cx: &mut TestAppContext) -> oneshot::Sender<()> {
    let (go, wait) = oneshot::channel::<()>();
    cx.update(|cx| {
        let held = cx.background_spawn(async move { wait.await.ok(); });
        *cx.default_global::<super::Writes>().0.borrow_mut() = Some(crate::draining::write(held));
    });
    go
}

fn on_disk() -> Option<Value> {
    Store::shared().expect("the store").read().expect("reads").get(THEME).cloned()
}

#[gpui::test]
fn the_last_theme_picked_is_the_one_kept_and_quitting_waits(cx: &mut TestAppContext) {
    let _root = ely_platform::test_root();
    let _turn = crate::settings::SHARED_FILE.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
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
    assert_eq!(on_disk(), Some(Value::from("nordic")), "the later pick wins");
    assert_eq!(cx.quit_requests(), 1, "then the app quits");
}

/// Steps both apps until `done`, files watched for real.
fn until(a: &mut TestAppContext, b: &mut TestAppContext, done: impl Fn(&mut TestAppContext) -> bool) {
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
fn another_app_follows_the_shared_theme_unless_it_keeps_its_own(a: &mut TestAppContext, b: &mut TestAppContext) {
    let _root = ely_platform::test_root();
    let _turn = crate::settings::SHARED_FILE.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    for (cx, app) in [(&mut *a, AppId::Doc), (&mut *b, AppId::Table)] {
        // The file watcher runs on its own thread.
        cx.executor().allow_parking();
        cx.update(|cx| {
            ely_gpui_component::init_for_tests(cx);
            crate::settings::install(app, cx);
            crate::theme::install(cx);
        });
    }
    let shared = |cx: &mut TestAppContext| cx.update(|cx| crate::settings::app_theme::effective(cx).0);
    a.update(|cx| crate::settings::picks::pick(THEME, ThemePreset::Sage.word().into(), cx));
    until(a, b, |b| shared(b) == ThemePreset::Sage);
    let own = AppTheme { preset: ThemePreset::Paper, appearance: Appearance::Dark };
    b.update(|cx| crate::settings::app_theme::set(Some(own), cx));
    a.update(|cx| crate::settings::picks::pick(THEME, ThemePreset::Graphite.word().into(), cx));
    until(a, b, |b| b.update(|cx| crate::settings::current(cx).theme) == ThemePreset::Graphite);
    assert_eq!(shared(b), ThemePreset::Paper, "its own theme stays");
    b.update(|cx| crate::settings::app_theme::set(None, cx));
    until(a, b, |b| shared(b) == ThemePreset::Graphite);
}

#[gpui::test]
fn going_individual_while_a_pick_waits_keeps_that_pick(cx: &mut TestAppContext) {
    let _root = ely_platform::test_root();
    let _turn = crate::settings::SHARED_FILE.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    cx.update(|cx| {
        ely_gpui_component::init_for_tests(cx);
        crate::settings::install_defaults(cx);
        crate::theme::install(cx);
    });
    let go = gate(cx);
    cx.update(|cx| {
        crate::settings::picks::pick(THEME, ThemePreset::Sage.word().into(), cx);
        crate::settings::picks::pick(ely_platform::settings::APPEARANCE, Value::from("dark"), cx);
        // As the scope control does: copy what shows.
        let (preset, appearance) = crate::settings::app_theme::shown(cx);
        crate::settings::app_theme::set(Some(AppTheme { preset, appearance }), cx);
        let own = crate::settings::app_theme::current(cx).expect("its own theme");
        assert_eq!((own.preset, own.appearance), (ThemePreset::Sage, Appearance::Dark));
    });
    go.send(()).expect("the gate waits");
    cx.run_until_parked();
}
