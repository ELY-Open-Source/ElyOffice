//! A message's files: save, open, download, hand over (MAIL-10).

use std::time::Duration;

use ely_mail_engine::MessageId;
use gpui::{Entity, TestAppContext, VisualTestContext};

use super::{
    Keys, OPENED, settle, window,
    writing::{NOTE, opened, seeded},
};
use crate::mail::Mail;

const FILED: &str = "Content-Type: multipart/mixed; boundary=b\r\n\r\n--b\r\nContent-Type: text/plain\r\n\r\nsee the plan\r\n\
--b\r\nContent-Type: application/pdf\r\nContent-Disposition: attachment; filename=plan.pdf\r\n\r\n%PDF-1.7 plan\r\n--b--\r\n";

/// Shows message `id`, its body read.
fn shown(mail: &Entity<Mail>, id: MessageId, cx: &mut VisualTestContext) {
    let key = id.0.to_string().into();
    cx.update(|_, app| mail.update(app, |mail, cx| mail.select(&[key], cx)));
    settle(cx, |app| {
        mail.read(app)
            .reading
            .files(id)
            .is_some_and(|files| !files.is_empty())
    });
}

#[test]
fn a_file_saves_where_asked() {
    let dir = tempfile::tempdir().unwrap();
    let id = seeded(dir.path(), format!("{NOTE}{FILED}").as_bytes(), &[]);
    let mut cx = TestAppContext::single();
    let (mail, vcx) = window(&mut cx, dir.path(), Keys::default());
    shown(&mail, id, vcx);
    let target = dir.path().join("kept.pdf");
    let key = id.0.to_string().into();
    vcx.update(|_, app| mail.update(app, |mail, cx| mail.file_button(&key, 0, cx)));
    vcx.run_until_parked();
    let chosen = target.clone();
    vcx.simulate_new_path_selection(move |_| Some(chosen));
    vcx.run_until_parked();
    let deadline = std::time::Instant::now() + Duration::from_secs(60);
    while !target.exists() && std::time::Instant::now() < deadline {
        vcx.run_until_parked();
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(std::fs::read(&target).unwrap(), b"%PDF-1.7 plan");
}

#[test]
fn a_file_opens_as_a_copy_beside_the_mail() {
    let dir = tempfile::tempdir().unwrap();
    let id = seeded(dir.path(), format!("{NOTE}{FILED}").as_bytes(), &[]);
    let mut cx = TestAppContext::single();
    let (mail, vcx) = window(&mut cx, dir.path(), Keys::default());
    shown(&mail, id, vcx);
    let key = id.0.to_string().into();
    let copies = dir.path().join("opened").join(id.0.to_string());
    let mine = |copies: &std::path::Path| {
        OPENED
            .lock()
            .unwrap()
            .iter()
            .filter(|each| each.starts_with(copies))
            .cloned()
            .collect::<Vec<_>>()
    };
    for _ in 0..2 {
        vcx.update(|_, app| mail.update(app, |mail, cx| mail.open_file(&key, 0, cx)));
    }
    settle(vcx, |_| mine(&copies).len() == 2);
    // The two opens finish in either order.
    let opened = mine(&copies);
    assert!(opened.contains(&copies.join("plan.pdf")), "{opened:?}");
    assert_ne!(
        opened[0], opened[1],
        "a second open never overwrites the first copy"
    );
    assert!(
        opened
            .iter()
            .all(|copy| std::fs::read(copy).unwrap() == b"%PDF-1.7 plan")
    );
}

#[test]
fn a_waiting_file_brings_its_message_down() {
    let dir = tempfile::tempdir().unwrap();
    let partial = format!("{NOTE}{}", FILED.replace("%PDF-1.7 plan\r\n", ""));
    let id = seeded(dir.path(), partial.as_bytes(), &["2".to_owned()]);
    let mut cx = TestAppContext::single();
    let (mail, vcx) = window(&mut cx, dir.path(), Keys::default());
    shown(&mail, id, vcx);
    assert_eq!(
        vcx.update(|_, app| mail.read(app).reading.files(id).unwrap()[0].1),
        None
    );
    let key = id.0.to_string().into();
    vcx.update(|_, app| mail.update(app, |mail, cx| mail.open_file(&key, 0, cx)));
    assert!(
        vcx.update(|_, app| mail.read(app).downloading.contains(&id)),
        "a press downloads"
    );
    settle(vcx, |app| mail.read(app).downloading.is_empty());
    let copies = dir.path().join("opened");
    assert!(!copies.exists(), "nothing opens before the file is here");
}

#[test]
fn a_whole_message_attached_waits_and_downloads() {
    let dir = tempfile::tempdir().unwrap();
    // Partial sync kept only the root's header.
    let head = "Content-Type: multipart/mixed; boundary=b\r\nContent-Disposition: attachment; filename=pack\r\n\r\n";
    let id = seeded(
        dir.path(),
        format!("{NOTE}{head}").as_bytes(),
        &["TEXT".to_owned()],
    );
    let mut cx = TestAppContext::single();
    let (mail, vcx) = window(&mut cx, dir.path(), Keys::default());
    shown(&mail, id, vcx);
    assert_eq!(
        vcx.update(|_, app| mail.read(app).reading.files(id).unwrap()[0].1),
        None,
        "not here, not empty"
    );
    let key = id.0.to_string().into();
    vcx.update(|_, app| mail.update(app, |mail, cx| mail.file_button(&key, 0, cx)));
    assert!(
        vcx.update(|_, app| mail.read(app).downloading.contains(&id)),
        "the button downloads"
    );
    settle(vcx, |app| mail.read(app).downloading.is_empty());
}

#[test]
fn files_handed_over_open_a_draft_carrying_them() {
    let dir = tempfile::tempdir().unwrap();
    seeded(dir.path(), format!("{NOTE}\r\nx").as_bytes(), &[]);
    let file = dir.path().join("notes.txt");
    std::fs::write(&file, "hello").unwrap();
    let mut cx = TestAppContext::single();
    let (mail, vcx) = window(&mut cx, dir.path(), Keys::default());
    vcx.update(|_, app| mail.update(app, |mail, cx| mail.write_with(vec![file], cx)));
    let compose = opened(vcx);
    settle(vcx, |app| {
        compose
            .read(app)
            .is_ok_and(|compose| compose.files.len() == 1)
    });
    let sending = vcx.update(|_, app| compose.read(app).unwrap().sending);
    assert!(!sending, "it waits for the writer");
}

#[test]
fn a_file_named_with_a_path_opens_inside_its_folder() {
    let dir = tempfile::tempdir().unwrap();
    let named = FILED.replace("filename=plan.pdf", "filename=\"../../escaped.pdf\"");
    let id = seeded(dir.path(), format!("{NOTE}{named}").as_bytes(), &[]);
    let mut cx = TestAppContext::single();
    let (mail, vcx) = window(&mut cx, dir.path(), Keys::default());
    shown(&mail, id, vcx);
    let key = id.0.to_string().into();
    let copies = dir.path().join("opened").join(id.0.to_string());
    vcx.update(|_, app| mail.update(app, |mail, cx| mail.open_file(&key, 0, cx)));
    let mine = || {
        OPENED
            .lock()
            .unwrap()
            .iter()
            .filter(|each| each.starts_with(&copies))
            .cloned()
            .collect::<Vec<_>>()
    };
    settle(vcx, |_| !mine().is_empty());
    assert_eq!(mine(), [copies.join(".._.._escaped.pdf")]);
    assert!(!dir.path().join("escaped.pdf").exists());
    assert!(!dir.path().join("opened").join("escaped.pdf").exists());
}

#[cfg(windows)]
#[test]
fn a_file_that_runs_code_is_marked_and_never_opened() {
    let dir = tempfile::tempdir().unwrap();
    let named = FILED.replace("filename=plan.pdf", "filename=run.exe");
    let id = seeded(dir.path(), format!("{NOTE}{named}").as_bytes(), &[]);
    let mut cx = TestAppContext::single();
    let (mail, vcx) = window(&mut cx, dir.path(), Keys::default());
    shown(&mail, id, vcx);
    let key = id.0.to_string().into();
    let copies = dir.path().join("opened").join(id.0.to_string());
    vcx.update(|_, app| mail.update(app, |mail, cx| mail.open_file(&key, 0, cx)));
    let copy = copies.join("run.exe");
    settle(vcx, |_| copy.exists());
    // Time for a wrongly started opener to run.
    for _ in 0..20 {
        vcx.run_until_parked();
        std::thread::sleep(Duration::from_millis(20));
    }
    let opened = OPENED
        .lock()
        .unwrap()
        .iter()
        .any(|each| each.starts_with(&copies));
    assert!(!opened, "a program from mail never runs on a press");
    let zone = std::fs::read_to_string(format!("{}:Zone.Identifier", copy.display())).unwrap();
    assert!(zone.contains("ZoneId=3"), "{zone}");
}

#[test]
fn an_app_gone_at_launch_says_so_in_chinese_and_spanish() {
    // An installed one would start for real.
    if ely_platform::apps::installed(ely_platform::AppId::Pdf) {
        return eprintln!("SKIP: ElyPDF is installed here");
    }
    let dir = tempfile::tempdir().unwrap();
    let id = seeded(dir.path(), format!("{NOTE}{FILED}").as_bytes(), &[]);
    let mut cx = TestAppContext::single();
    let (mail, vcx) = window(&mut cx, dir.path(), Keys::default());
    let root = super::drafts::rooted(&mail, vcx);
    shown(&mail, id, vcx);
    // The check passed; at launch ElyPDF is gone.
    let launch = |path: &std::path::Path| {
        ely_platform::apps::open(ely_platform::AppId::Pdf, &[path.to_path_buf()])
    };
    vcx.update(|_, app| mail.update(app, |mail, _| mail.open_copy = std::sync::Arc::new(launch)));
    let key = id.0.to_string().into();
    for (locale, said) in [
        ("zh-CN", "ElyPDF 没有安装"),
        ("es-ES", "ElyPDF no está instalado"),
    ] {
        vcx.update(|_, app| ely_ui::i18n::install_as(locale, app));
        vcx.update(|_, app| mail.update(app, |mail, cx| mail.open_file(&key, 0, cx)));
        let head =
            vcx.update(|_, app| ely_ui::i18n::text(app, "mail.file.unopened", &[("error", "")]));
        settle(vcx, |app| {
            root.read(app)
                .toasts(app)
                .iter()
                .any(|(text, _)| text.starts_with(head.as_ref()))
        });
        let toasts = vcx.update(|_, app| root.read(app).toasts(app));
        assert!(
            toasts.iter().any(|(text, _)| text.contains(said)),
            "{locale}: {toasts:?}"
        );
    }
}
