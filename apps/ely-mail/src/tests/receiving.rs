//! A refused outgoing login still lets an account receive (#160).

use std::{io, sync::Arc};

use ely_mail_engine::{Checked, Error};
use ely_ui::laid::LaidOut;
use gpui::{Entity, TestAppContext, TestDispatcher, VisualTestContext};

use super::{Keys, account, adding, settle, step_words, window};
use crate::{adding::Step, kinds::Kind, mail::Mail};

fn refused() -> Error {
    Error::Rejected("535 Authentication unsuccessful".into())
}

/// The check landed with these two answers.
fn checked(
    mail: &Entity<Mail>,
    (incoming, outgoing): (Option<Error>, Option<Error>),
    cx: &mut VisualTestContext,
) {
    cx.update(|_, app| {
        mail.update(app, |mail, _| {
            mail.adding.as_mut().unwrap().step = Step::Checked {
                account: Box::new(account("ann@outlook.com")),
                kept: "token".into(),
                checked: Checked {
                    incoming: incoming.map_or(Ok(()), Err),
                    outgoing: outgoing.map_or(Ok(()), Err),
                },
            };
        })
    });
}

#[test]
fn only_a_refused_outgoing_login_offers_receiving() {
    let dir = tempfile::tempdir().unwrap();
    let laid = Arc::new(LaidOut::default());
    let mut cx = TestAppContext::build_with_text_system(TestDispatcher::new(0), None, laid.clone());
    let (mail, cx) = window(&mut cx, dir.path(), Keys::default());
    let unreachable = || Error::Connect(io::Error::from(io::ErrorKind::ConnectionRefused));
    for locale in ["en-US", "zh-CN"] {
        cx.update(|_, app| ely_ui::i18n::install_as(locale, app));
        let closed = || Error::Closed(ely_mail_engine::Stage::WaitingForGreeting);
        let cases: [(Option<Error>, Option<Error>, bool); 5] = [
            (None, Some(refused()), true),
            (None, Some(unreachable()), false),
            (None, Some(closed()), false),
            (Some(refused()), Some(refused()), false),
            (None, None, false),
        ];
        for (incoming, outgoing, offered) in cases {
            let failed = incoming.is_some() || outgoing.is_some();
            let case = format!("{locale} {incoming:?} {outgoing:?}");
            adding(&mail, Kind::Microsoft, cx);
            checked(&mail, (incoming, outgoing), cx);
            laid.clear();
            for _ in 0..3 {
                cx.update(|window, _| window.refresh());
                cx.run_until_parked();
            }
            let mut said = |key: &str| {
                let words = cx.update(|_, app| crate::mail::text(app, key, &[]));
                laid.saw(&words)
            };
            assert_eq!(
                said("mail.add.save_receiving"),
                offered,
                "{case}: the button"
            );
            assert_eq!(said("mail.add.receiving_only"), offered, "{case}: the line");
            // A failed check names what stays and the button.
            let unsaved = cx.update(|_, app| {
                let action = crate::mail::text(
                    app,
                    "mail.add.sign_in",
                    &[(
                        "method",
                        &crate::view::auth(ely_mail_engine::Auth::Microsoft, app),
                    )],
                );
                crate::mail::text(app, "mail.add.not_added", &[("action", &action)])
            });
            assert_eq!(laid.saw(&unsaved), failed && !offered, "{case}: not added");
            cx.update(|_, app| mail.update(app, |mail, cx| mail.close_adding(cx)));
        }
    }
}

#[test]
fn an_account_refused_only_for_sending_is_kept_for_receiving() {
    let dir = tempfile::tempdir().unwrap();
    let laid = Arc::new(LaidOut::default());
    let mut cx = TestAppContext::build_with_text_system(TestDispatcher::new(0), None, laid.clone());
    let (mail, cx) = window(&mut cx, dir.path(), Keys::default());
    adding(&mail, Kind::Microsoft, cx);
    // Unreachable is not refused: nothing is kept.
    let unreachable = Error::Connect(io::Error::from(io::ErrorKind::ConnectionRefused));
    checked(&mail, (None, Some(unreachable)), cx);
    cx.update(|_, app| mail.update(app, |mail, cx| mail.save(cx)));
    assert_eq!(step_words(&mail, cx), "checked", "the dialog waits");
    checked(&mail, (None, Some(refused())), cx);
    cx.update(|_, app| mail.update(app, |mail, cx| mail.save(cx)));
    settle(cx, |app| mail.read(app).adding.is_none());
    let kept = cx.update(|_, app| {
        mail.read(app)
            .accounts()
            .iter()
            .map(|(_, a)| a.address.clone())
            .collect::<Vec<_>>()
    });
    assert_eq!(kept, ["ann@outlook.com"]);
    // Signing in again replaces a token; it never keeps half.
    let id = cx.update(|_, app| mail.read(app).accounts()[0].0);
    adding(&mail, Kind::Microsoft, cx);
    cx.update(|_, app| {
        mail.update(app, |mail, _| {
            mail.adding.as_mut().unwrap().again = Some(id)
        })
    });
    checked(&mail, (None, Some(refused())), cx);
    laid.clear();
    for _ in 0..3 {
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
    }
    let button = cx.update(|_, app| crate::mail::text(app, "mail.add.save_receiving", &[]));
    assert!(
        !laid.saw(&button),
        "no receiving button when signing in again"
    );
    // The old account stands; there are no entries to keep.
    let (kept, entries) = cx.update(|_, app| {
        let action = crate::mail::text(
            app,
            "mail.add.sign_in",
            &[(
                "method",
                &crate::view::auth(ely_mail_engine::Auth::Microsoft, app),
            )],
        );
        let words = |key| crate::mail::text(app, key, &[("action", &action)]);
        (words("mail.add.again_failed"), words("mail.add.not_added"))
    });
    assert!(
        laid.saw(&kept) && !laid.saw(&entries),
        "signing in again names the old account"
    );
    cx.update(|_, app| mail.update(app, |mail, cx| mail.save(cx)));
    assert_eq!(step_words(&mail, cx), "checked", "signing in again waits");
}
