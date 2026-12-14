//! Quitting from the tray reopens the window to ask.

use ely_platform::AppId;
use gpui::TestAppContext;

use super::{
    Keys, settle, window,
    writing::{NOTE, seeded},
};

/// Unshipped: its saved window place is no one's.
const APP: AppId = AppId::Agent;
const PNG: &[u8] = include_bytes!("../../../../assets/icons/ely-mail.png");

#[test]
fn a_quit_from_the_tray_opens_the_window_to_ask() {
    let dir = tempfile::tempdir().unwrap();
    seeded(dir.path(), format!("{NOTE}\r\nx").as_bytes(), &[]);
    let mut cx = TestAppContext::single();
    let (mail, cx) = window(&mut cx, dir.path(), Keys::default());
    let kept = mail.clone();
    // A reopened main window needs the theme.
    cx.update(|_, app| ely_ui::install_theme(app));
    let tray = cx.update(|_, app| {
        ely_ui::tray::keep(
            APP,
            PNG,
            "envelope",
            move |window, cx| crate::mail::attach(APP, &kept, true, window, cx),
            app,
        )
    });
    if let Err(error) = tray {
        return eprintln!("SKIP: no tray host: {error:#}");
    }
    let before = cx.update(|_, app| app.windows().len());
    cx.update(|_, app| mail.update(app, |mail, _| mail.pending = 1));
    let leaves = cx.update(|_, app| mail.update(app, |mail, cx| mail.may_quit(cx)));
    assert!(!leaves, "it asks");
    settle(cx, |app| app.windows().len() == before + 1);
    cx.update(|_, app| {
        let mail = mail.read(app);
        assert!(mail.quitting, "the question shows");
        assert!(mail.root.upgrade().is_some(), "in the reopened window");
    });
}

#[test]
fn a_held_login_write_never_outlasts_a_later_choice() {
    use ely_platform::login_start;
    let dir = tempfile::tempdir().unwrap();
    let mut cx = TestAppContext::single();
    let (mail, cx) = window(&mut cx, dir.path(), Keys::default());
    settle(cx, |app| mail.read(app).login.read.is_some());
    let gate = cx.update(|_, app| mail.read(app).login.gate.clone());
    let held = gate.clone().try_lock_owned().unwrap();
    cx.update(|_, app| mail.update(app, |mail, cx| mail.set_login(true, cx)));
    cx.run_until_parked();
    assert!(
        !login_start::enabled(AppId::Mail).unwrap(),
        "the write waits its turn"
    );
    cx.update(|_, app| mail.update(app, |mail, cx| mail.set_login(false, cx)));
    cx.run_until_parked();
    drop(held);
    cx.run_until_parked();
    settle(cx, |_| gate.try_lock().is_ok());
    assert!(
        !login_start::enabled(AppId::Mail).unwrap(),
        "the later off stands"
    );
    cx.update(|_, app| mail.update(app, |mail, cx| mail.set_login(true, cx)));
    settle(cx, |_| login_start::enabled(AppId::Mail).unwrap());
    cx.update(|_, app| mail.update(app, |mail, cx| mail.set_login(false, cx)));
    settle(cx, |_| !login_start::enabled(AppId::Mail).unwrap());
}

#[test]
fn a_quit_before_any_window_still_asks() {
    let dir = tempfile::tempdir().unwrap();
    seeded(dir.path(), format!("{NOTE}\r\nx").as_bytes(), &[]);
    let mut cx = TestAppContext::single();
    let tls = ely_mail_engine::system_tls().map_err(|err| err.to_string());
    let providers = std::sync::Arc::new(super::Auth::provider);
    let parts = super::parts_of(&mut cx, dir.path(), Keys::default(), tls, providers);
    cx.update(|app| {
        ely_ui::install_theme(app);
        ely_ui::install_no_launch_files(app);
    });
    let mail = cx.update(|app| crate::mail::in_tray(APP, parts, app));
    if !cx.update(|app| ely_ui::tray::kept(app)) {
        return eprintln!("SKIP: no tray host");
    }
    let until = |cx: &mut TestAppContext, done: &dyn Fn(&gpui::App) -> bool| {
        for _ in 0..500 {
            std::thread::sleep(std::time::Duration::from_millis(20));
            cx.run_until_parked();
            if cx.update(|app| done(app)) {
                return;
            }
        }
        panic!("the state never settled");
    };
    until(&mut cx, &|app| mail.read(app).accounts.is_some());
    assert_eq!(
        cx.update(|app| app.windows().len()),
        0,
        "a login start has none"
    );
    cx.update(|app| mail.update(app, |mail, _| mail.pending = 1));
    cx.update(ely_ui::commands::quit);
    until(&mut cx, &|app| app.windows().len() == 1);
    cx.update(|app| {
        let mail = mail.read(app);
        assert!(mail.quitting, "the Outbox question shows");
        assert!(
            mail.seeking.input.is_some(),
            "the window brought its search box"
        );
    });
}
