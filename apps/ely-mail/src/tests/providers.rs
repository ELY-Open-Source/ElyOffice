use std::{io, sync::Arc};

use ely_mail_engine::{Auth, Checked, Error, Security, Stage, oauth};
use ely_ui::laid::LaidOut;
use gpui::{Modifiers, TestAppContext, TestDispatcher};

use super::{Keys, account, adding, step_words, type_in, window};
use crate::{add_view::failure, adding::Step, kinds::Kind};

#[test]
fn an_icloud_account_takes_apples_servers() {
    let dir = tempfile::tempdir().unwrap();
    let mut cx = TestAppContext::single();
    let (mail, cx) = window(&mut cx, dir.path(), Keys::default());
    adding(&mail, Kind::ICloud, cx);
    type_in(&mail, cx, |f| &f.address, "ann@icloud.com");
    let account = cx
        .update(|_, app| mail.read(app).adding.as_ref().unwrap().account(None, app))
        .unwrap();
    assert_eq!(
        (account.incoming.host.as_str(), account.incoming.port),
        ("imap.mail.me.com", 993)
    );
    assert_eq!(
        (
            account.outgoing.host.as_str(),
            account.outgoing.port,
            account.outgoing.security
        ),
        ("smtp.mail.me.com", 587, Security::StartTls)
    );
    assert_eq!(
        (account.user.as_str(), account.auth),
        ("ann@icloud.com", Auth::Password)
    );
}

#[test]
fn a_gmail_account_takes_an_app_password_and_googles_servers() {
    let dir = tempfile::tempdir().unwrap();
    let mut cx = TestAppContext::single();
    let (mail, cx) = window(&mut cx, dir.path(), Keys::default());
    adding(&mail, Kind::Gmail, cx);
    let page = cx
        .debug_bounds("mail-add-page")
        .expect("a button to Google's page");
    cx.simulate_click(page.center(), Modifiers::none());
    assert_eq!(
        cx.opened_url().as_deref(),
        Some("https://myaccount.google.com/apppasswords")
    );
    type_in(&mail, cx, |f| &f.address, "ann@gmail.com");
    let account = cx
        .update(|_, app| mail.read(app).adding.as_ref().unwrap().account(None, app))
        .unwrap();
    assert_eq!(
        (
            account.incoming.host.as_str(),
            account.incoming.port,
            account.incoming.security
        ),
        ("imap.gmail.com", 993, Security::Tls)
    );
    assert_eq!(
        (
            account.outgoing.host.as_str(),
            account.outgoing.port,
            account.outgoing.security
        ),
        ("smtp.gmail.com", 465, Security::Tls)
    );
    assert_eq!(
        (account.user.as_str(), account.auth),
        ("ann@gmail.com", Auth::Password)
    );
}

#[test]
fn a_personal_microsoft_account_sends_through_outlooks_published_server() {
    let dir = tempfile::tempdir().unwrap();
    let mut cx = TestAppContext::single();
    let (mail, cx) = window(&mut cx, dir.path(), Keys::default());
    adding(&mail, Kind::Microsoft, cx);
    for (personal, host) in [
        (true, "smtp-mail.outlook.com"),
        (false, "smtp.office365.com"),
    ] {
        let account = cx
            .update(|_, app| {
                let adding = mail.read(app).adding.as_ref().unwrap();
                adding.signed("bo@outlook.com", personal, app)
            })
            .unwrap();
        assert_eq!(
            (account.outgoing.host.as_str(), account.outgoing.port),
            (host, 587)
        );
        assert_eq!(account.incoming.host, "outlook.office365.com");
        assert_eq!(account.address, "bo@outlook.com");
    }
    // Signing in again keeps the stored server.
    let again = cx.update(|_, app| {
        mail.update(app, |mail, _| {
            mail.adding.as_mut().unwrap().again = Some(ely_mail_engine::AccountId(1));
        });
        let adding = mail.read(app).adding.as_ref().unwrap();
        adding.signed("bo@outlook.com", true, app)
    });
    assert_eq!(again.unwrap().outgoing.host, "smtp.office365.com");
}

#[test]
fn a_typed_server_signed_in_with_microsoft_keeps_its_host() {
    let dir = tempfile::tempdir().unwrap();
    let mut cx = TestAppContext::single();
    let (mail, cx) = window(&mut cx, dir.path(), Keys::default());
    adding(&mail, Kind::Imap, cx);
    cx.update(|_, app| {
        mail.update(app, |mail, _| {
            mail.adding.as_mut().unwrap().auth = Auth::Microsoft
        });
    });
    type_in(&mail, cx, |f| &f.incoming, "imap.example.com");
    type_in(&mail, cx, |f| &f.outgoing, "smtp.example.com");
    let account = cx
        .update(|_, app| {
            let adding = mail.read(app).adding.as_ref().unwrap();
            adding.signed("bo@outlook.com", true, app)
        })
        .unwrap();
    assert_eq!(account.outgoing.host, "smtp.example.com");
    assert_eq!(account.auth, Auth::Microsoft);
}

#[test]
fn a_build_without_a_client_id_says_so() {
    if oauth::microsoft().is_ok() {
        return eprintln!("SKIP: this build has a Microsoft client ID");
    }
    let dir = tempfile::tempdir().unwrap();
    let mut cx = TestAppContext::single();
    let (mail, cx) = window(&mut cx, dir.path(), Keys::default());
    adding(&mail, Kind::Microsoft, cx);
    cx.update(|_, app| mail.update(app, |mail, cx| mail.sign_in(cx)));
    let words = step_words(&mail, cx);
    assert!(
        words.starts_with("Microsoft sign-in is not in this build"),
        "{words}"
    );
}

#[test]
fn a_quiet_server_is_named_in_the_readers_language() {
    let dir = tempfile::tempdir().unwrap();
    let mut cx = TestAppContext::single();
    let (_, cx) = window(&mut cx, dir.path(), Keys::default());
    let said = |cx: &mut gpui::VisualTestContext, stage| {
        cx.update(|_, app| failure(&Error::Timeout(stage), app))
    };
    assert_eq!(
        said(cx, Stage::LoggingIn).as_ref(),
        "no answer while logging in"
    );
    assert!(
        said(cx, Stage::StartingTls).contains("proxy"),
        "the proxy is named"
    );
    cx.update(|_, app| ely_ui::i18n::install_as("zh-CN", app));
    assert_eq!(said(cx, Stage::LoggingIn).as_ref(), "登录时没有回应");
    let tls = said(cx, Stage::StartingTls);
    assert!(
        tls.contains("代理") && !tls.chars().any(|c| c.is_ascii_alphabetic()),
        "{tls}"
    );
    for stage in [
        Stage::ConnectingThroughProxy,
        Stage::WaitingForGreeting,
        Stage::SavingSentCopy,
        Stage::LoggingOut,
    ] {
        let words = said(cx, stage);
        assert!(
            !words.chars().any(|c| c.is_ascii_alphabetic()),
            "{stage}: {words}"
        );
    }
}

#[test]
fn a_closed_connection_names_its_step_and_the_proxy() {
    let dir = tempfile::tempdir().unwrap();
    let mut cx = TestAppContext::single();
    let (_, cx) = window(&mut cx, dir.path(), Keys::default());
    let said = |cx: &mut gpui::VisualTestContext, stage| {
        cx.update(|_, app| failure(&Error::Closed(stage), app))
    };
    let step = |cx: &mut gpui::VisualTestContext, key| {
        cx.update(|_, app| crate::mail::text(app, key, &[]))
    };
    for (stage, key) in [
        (Stage::WaitingForGreeting, "mail.stage.greeting_wait"),
        (Stage::StartingTls, "mail.stage.tls"),
    ] {
        let (words, name) = (said(cx, stage), step(cx, key));
        assert!(
            words.contains(name.as_ref()) && words.contains("proxy"),
            "{words}"
        );
    }
    cx.update(|_, app| ely_ui::i18n::install_as("zh-CN", app));
    let words = said(cx, Stage::WaitingForGreeting);
    assert!(
        words.contains("等待服务器问候") && words.contains("代理"),
        "{words}"
    );
}

#[test]
fn outlooks_held_account_says_what_to_do() {
    let dir = tempfile::tempdir().unwrap();
    let mut cx = TestAppContext::single();
    let (_, cx) = window(&mut cx, dir.path(), Keys::default());
    let held = Error::Rejected("NO User is authenticated but not connected.".into());
    let other = Error::Rejected("NO LOGIN failed.".into());
    let (held, other) = cx.update(|_, app| (failure(&held, app), failure(&other, app)));
    assert!(held.starts_with("Outlook took the sign-in"), "{held}");
    assert!(
        held.contains("(NO User is authenticated but not connected.)"),
        "{held}"
    );
    assert!(
        held.contains("outlook.live.com") && held.contains("Let devices and apps use IMAP"),
        "{held}"
    );
    let words = "535 Authentication unsuccessful, SmtpClientAuthentication is disabled for the Mailbox. Visit https://aka.ms/smtp_auth_disabled for more information.";
    let off = cx.update(|_, app| failure(&Error::Rejected(words.into()), app));
    assert!(
        off.starts_with("Microsoft has turned off SMTP sign-in") && off.contains(words),
        "{off}"
    );
    assert!(
        held.contains("account.live.com/activity") && held.contains("This was me"),
        "{held}"
    );
    cx.update(|_, app| ely_ui::i18n::install_as("zh-CN", app));
    let held = cx.update(|_, app| {
        failure(
            &Error::Rejected("NO User is authenticated but not connected.".into()),
            app,
        )
    });
    assert!(
        held.contains("转发和 IMAP")
            && held.contains("account.live.com/activity")
            && held.contains("这是我"),
        "{held}"
    );
    assert_eq!(
        other.as_ref(),
        "the server refused the sign-in: NO LOGIN failed."
    );
}

#[test]
fn a_refused_gmail_password_says_what_to_do() {
    let dir = tempfile::tempdir().unwrap();
    let laid = Arc::new(LaidOut::default());
    let mut cx = TestAppContext::build_with_text_system(TestDispatcher::new(0), None, laid.clone());
    let (mail, cx) = window(&mut cx, dir.path(), Keys::default());
    let rejected = || Error::Rejected("NO [AUTHENTICATIONFAILED] Invalid credentials".into());
    let refused = || io::Error::from(io::ErrorKind::ConnectionRefused);
    for locale in ["en-US", "zh-CN"] {
        cx.update(|_, app| ely_ui::i18n::install_as(locale, app));
        let cases: [(Kind, Option<Error>, Option<Error>, bool); 5] = [
            (Kind::Gmail, Some(rejected()), None, true),
            (Kind::Gmail, None, Some(rejected()), true),
            (Kind::ICloud, Some(rejected()), None, false),
            (
                Kind::Gmail,
                Some(Error::Timeout(Stage::LoggingIn)),
                None,
                false,
            ),
            (Kind::Gmail, Some(Error::Connect(refused())), None, false),
        ];
        for (kind, incoming, outgoing, advised) in cases {
            let failed = incoming
                .as_ref()
                .or(outgoing.as_ref())
                .map(|err| cx.update(|_, app| failure(err, app)));
            adding(&mail, kind, cx);
            cx.update(|_, app| {
                mail.update(app, |mail, _| {
                    mail.adding.as_mut().unwrap().step = Step::Checked {
                        account: Box::new(account("ann@gmail.com")),
                        kept: "secret".into(),
                        checked: Checked {
                            incoming: incoming.map_or(Ok(()), Err),
                            outgoing: outgoing.map_or(Ok(()), Err),
                        },
                    };
                })
            });
            laid.clear();
            for _ in 0..3 {
                cx.update(|window, _| window.refresh());
                cx.run_until_parked();
            }
            let failed = failed.expect("each case fails one side");
            assert!(
                laid.saw(&failed),
                "{locale} {kind:?}: the check result drew"
            );
            let advice = cx.update(|_, app| crate::mail::text(app, "mail.gmail.refused", &[]));
            assert_eq!(laid.saw(&advice), advised, "{locale} {kind:?} {failed}");
        }
    }
}

#[test]
fn qq_and_netease_take_their_servers_and_an_authorization_code() {
    let cases = [
        (
            Kind::Qq,
            "ann@qq.com",
            "https://mail.qq.com",
            "imap.qq.com",
            "smtp.qq.com",
        ),
        (
            Kind::Mail163,
            "ann@163.com",
            "https://mail.163.com",
            "imap.163.com",
            "smtp.163.com",
        ),
        (
            Kind::Mail126,
            "ann@126.com",
            "https://mail.126.com",
            "imap.126.com",
            "smtp.126.com",
        ),
    ];
    for (kind, address, url, imap, smtp) in cases {
        let dir = tempfile::tempdir().unwrap();
        let mut cx = TestAppContext::single();
        let (mail, cx) = window(&mut cx, dir.path(), Keys::default());
        adding(&mail, kind, cx);
        let page = cx
            .debug_bounds("mail-add-page")
            .expect("a button to the web mail");
        cx.simulate_click(page.center(), Modifiers::none());
        assert_eq!(cx.opened_url().as_deref(), Some(url));
        let wide = cx.update(|window, _| window.viewport_size().width);
        let pick = cx
            .debug_bounds("mail-add-kind")
            .expect("the kind picker is drawn");
        assert!(
            pick.right() <= wide,
            "the picker fits: {pick:?} in {wide:?}"
        );
        type_in(&mail, cx, |f| &f.address, address);
        let account = cx
            .update(|_, app| mail.read(app).adding.as_ref().unwrap().account(None, app))
            .unwrap();
        assert_eq!(
            (
                account.incoming.host.as_str(),
                account.incoming.port,
                account.incoming.security
            ),
            (imap, 993, Security::Tls)
        );
        assert_eq!(
            (
                account.outgoing.host.as_str(),
                account.outgoing.port,
                account.outgoing.security
            ),
            (smtp, 465, Security::Tls)
        );
        assert_eq!(
            (account.user.as_str(), account.auth),
            (address, Auth::Password)
        );
        let asked = cx.update(|_, app| {
            let input = mail
                .read(app)
                .adding
                .as_ref()
                .unwrap()
                .fields
                .password
                .read(app);
            (
                input.label_text().to_string(),
                input.placeholder_text().to_string(),
            )
        });
        let code = "Authorization code".to_string();
        assert_eq!(asked, (code.clone(), code), "the field asks for the code");
    }
}

#[test]
fn the_kind_picker_names_each_kind_in_full() {
    let dir = tempfile::tempdir().unwrap();
    let laid = Arc::new(LaidOut::default());
    let mut cx = TestAppContext::build_with_text_system(TestDispatcher::new(0), None, laid.clone());
    let (mail, cx) = window(&mut cx, dir.path(), Keys::default());
    cx.update(|_, app| ely_ui::i18n::install_as("zh-CN", app));
    adding(&mail, Kind::Gmail, cx);
    let at = cx
        .debug_bounds("mail-add-kind")
        .expect("the kind picker is drawn")
        .center();
    assert!(!laid.saw("QQ 邮箱"), "closed, only the chosen kind shows");
    cx.simulate_click(at, Modifiers::none());
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    for name in ["iCloud", "QQ 邮箱", "163 邮箱", "126 邮箱", "IMAP", "POP3"] {
        assert!(laid.saw(name), "the open list names {name}");
    }
    for key in ["down", "down", "down", "enter"] {
        cx.simulate_keystrokes(key);
    }
    let kind = cx.update(|_, app| mail.read(app).adding.as_ref().unwrap().kind);
    assert_eq!(kind, Kind::Qq, "the picked row sets the kind");
    assert!(
        cx.debug_bounds("mail-add-page").is_some(),
        "QQ shows its guidance"
    );
}
