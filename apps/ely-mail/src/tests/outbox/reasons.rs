//! Send failures in the reader's language.

use super::*;

#[test]
fn a_close_after_the_message_went_out_reads_in_the_readers_language() {
    let dir = tempfile::tempdir().unwrap();
    let mut cx = TestAppContext::single();
    let (_, cx) = window(&mut cx, dir.path(), Keys::default());
    cx.update(|_, app| ely_ui::i18n::install_as("zh-CN", app));
    let lost = Error::Unsure(Box::new(Error::Closed(
        ely_mail_engine::Stage::WaitingToAccept,
    )));
    let (unsure, _) = landing(Ok(Err(lost)), false);
    assert!(
        matches!(unsure, Landing::Unsure(Reason::Closed(_))),
        "the kind is kept"
    );
    let shown = cx.update(|_, app| {
        let (key, _, error) = say(&unsure, false).expect("it speaks");
        let error = crate::add_view::said(&error.expect("a reason"), app);
        text(app, key, &[("error", &error)])
    });
    assert!(!shown.chars().any(|c| c.is_ascii_alphabetic()), "{shown}");
}

#[test]
fn a_kept_reason_follows_the_language_shown_now() {
    let dir = tempfile::tempdir().unwrap();
    let mut cx = TestAppContext::single();
    let (_, cx) = window(&mut cx, dir.path(), Keys::default());
    let waiting = Queued {
        id: OutboxId(1),
        account: AccountId(1),
        going: Going::Queued,
        filing: None,
        message_id: "q@example.com".into(),
        unsent: unsent("Lunch?"),
        queued: 0,
        tried: Some(0),
        error: Some(Reason::Closed(ely_mail_engine::Stage::Sending)),
    };
    let english = cx.update(|_, app| state(&waiting, app));
    cx.update(|_, app| ely_ui::i18n::install_as("zh-CN", app));
    let chinese = cx.update(|_, app| state(&waiting, app));
    assert!(
        english.chars().any(|c| c.is_ascii_alphabetic()),
        "{english}"
    );
    assert!(
        !chinese.chars().any(|c| c.is_ascii_alphabetic()),
        "{chinese}"
    );
}

fn chinese(shown: &str) -> bool {
    shown
        .chars()
        .any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c))
}

#[test]
fn every_send_failure_reads_in_the_readers_language() {
    use ely_mail_engine::{ProxyFault, Stage, Token};
    let dir = tempfile::tempdir().unwrap();
    let mut cx = TestAppContext::single();
    let (_, cx) = window(&mut cx, dir.path(), Keys::default());
    cx.update(|_, app| ely_ui::i18n::install_as("zh-CN", app));
    let said = || "拒绝".to_owned();
    let failures = [
        Error::Connect(std::io::Error::other(said())),
        Error::Tls(said()),
        Error::Rejected(said()),
        Error::Server(said()),
        Error::Protocol(said()),
        Error::Timeout(Stage::Sending),
        Error::Closed(Stage::Sending),
        Error::Unsure(Box::new(Error::Closed(Stage::WaitingToAccept))),
        Error::Vault(said()),
        Error::NoSecret,
        Error::Store(said()),
        Error::SignIn(said()),
        Error::SignInAgain(said()),
        Error::Token(Token::Status(502)),
        Error::Token(Token::Unreachable(said())),
        Error::Token(Token::Unreadable(said())),
        Error::Token(Token::Stopped(said())),
        Error::Token(Token::IdToken),
        Error::Proxy(ProxyFault::NotText {
            from: "ALL_PROXY".into(),
        }),
        Error::Proxy(ProxyFault::Port {
            from: "ALL_PROXY".into(),
            address: "http://127.0.0.1:65536".into(),
        }),
        Error::Proxy(ProxyFault::Unparsed {
            from: "ALL_PROXY".into(),
            address: "http://[x".into(),
            detail: said(),
        }),
        Error::Proxy(ProxyFault::Escaped {
            from: "ALL_PROXY".into(),
            address: "http://127.0.0.1:1".into(),
        }),
        Error::Proxy(ProxyFault::NoProxy {
            from: "ProxyServer".into(),
        }),
        Error::Proxy(ProxyFault::Unread {
            from: "ProxyEnable".into(),
            detail: said(),
        }),
        Error::Proxy(ProxyFault::Host {
            host: "mail.example".into(),
            detail: said(),
        }),
        Error::Proxy(ProxyFault::Unsupported("Socks4".into())),
        Error::Proxy(ProxyFault::NoAddress {
            host: "::1".into(),
            kind: "SOCKS4".into(),
        }),
        Error::Proxy(ProxyFault::Refused {
            said: "HTTP/1.1 407".into(),
            again: false,
        }),
        Error::Proxy(ProxyFault::Password),
        Error::Proxy(ProxyFault::Garbled),
        Error::Proxy(ProxyFault::TooLong),
        Error::TooLarge {
            size: 9_000,
            limit: 4_000,
        },
        Error::Unsupported(Extension::EightBitMime),
        Error::Unsupported(Extension::SmtpUtf8),
        Error::Unsupported(Extension::StartTls),
        Error::Unsupported(Extension::XOauth2),
        Error::Unsupported(Extension::Auth),
        Error::NotAddress("某人".into()),
        Error::Unavailable("microsoft"),
    ];
    for error in failures {
        let english = error.to_string();
        let reason = Reason::from(&error);
        let shown = cx.update(|_, app| crate::add_view::said(&reason, app));
        assert!(!shown.contains(&english), "{english} kept: {shown}");
        assert!(chinese(&shown), "{shown}");
    }
    for error in [Error::Invalid(said()), Error::Mime(said())] {
        assert!(
            matches!(Reason::from(&error), Reason::Internal(_)),
            "unreachable: {error}"
        );
    }
    let kinds = [
        Reason::AccountGone,
        Reason::NoSentFolder,
        Reason::TaskBroke(said()),
        Reason::Internal(said()),
    ];
    for reason in kinds {
        let shown = cx.update(|_, app| crate::add_view::said(&reason, app));
        assert!(chinese(&shown), "{shown}");
    }
}

#[test]
fn a_build_without_a_client_id_says_so() {
    let dir = tempfile::tempdir().unwrap();
    let mut cx = TestAppContext::single();
    let (_, cx) = window(&mut cx, dir.path(), Keys::default());
    let reason = Reason::from(&Error::Unavailable("microsoft"));
    let (shown, want) = cx.update(|_, app| {
        let want = text(app, "mail.error.unavailable.microsoft", &[]);
        (crate::add_view::said(&reason, app), want)
    });
    assert_eq!(shown, want);
}

#[test]
fn an_earlier_reason_keeps_its_words() {
    let dir = tempfile::tempdir().unwrap();
    let mut cx = TestAppContext::single();
    let (_, cx) = window(&mut cx, dir.path(), Keys::default());
    let reason = Reason::Earlier("refused by policy".into());
    let shown = cx.update(|_, app| crate::add_view::said(&reason, app));
    assert!(shown.contains("refused by policy"), "{shown}");
}

#[test]
fn sizes_read_in_the_limits_unit() {
    use crate::add_view::sizes;
    let pair = |a: &str, b: &str| (a.to_owned(), b.to_owned());
    assert_eq!(
        sizes(10_000, 9_999),
        pair("10000 B", "9999 B"),
        "10.0 KB both"
    );
    assert_eq!(
        sizes(10_000_001, 10_000_000),
        pair("10000001 B", "10000000 B")
    );
    assert_eq!(
        sizes(10_500, 9_999),
        pair("10.5 KB", "10.0 KB"),
        "past the rounding"
    );
    assert_eq!(sizes(12_000_000, 10_000_000), pair("12 MB", "10 MB"));
    assert_eq!(sizes(1_250, 1_249), pair("1250 B", "1249 B"), "1.2 KB both");
}

#[test]
fn a_server_without_an_extension_reads_in_the_readers_language() {
    let dir = tempfile::tempdir().unwrap();
    let mut cx = TestAppContext::single();
    let (_, cx) = window(&mut cx, dir.path(), Keys::default());
    cx.update(|_, app| ely_ui::i18n::install_as("zh-CN", app));
    let refused = [
        Extension::SmtpUtf8,
        Extension::EightBitMime,
        Extension::Auth,
    ]
    .map(Error::Unsupported);
    for error in refused {
        let (failed, _) = landing(Ok(Err(error)), false);
        let Landing::Failed(reason) = failed else {
            panic!("a refusal fails")
        };
        let shown = cx.update(|_, app| crate::add_view::said(&reason, app));
        assert!(!shown.chars().any(|c| c.is_ascii_alphabetic()), "{shown}");
    }
}

#[test]
fn sizes_rounded_alike_show_their_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let mut cx = TestAppContext::single();
    let (_, cx) = window(&mut cx, dir.path(), Keys::default());
    let large = Reason::TooLarge {
        size: 10_000_001,
        limit: 10_000_000,
    };
    let shown = cx.update(|_, app| crate::add_view::said(&large, app));
    assert!(
        shown.contains("10000001 B") && shown.contains("10000000 B"),
        "{shown}"
    );
}

#[test]
fn a_gateway_error_from_the_token_endpoint_keeps_only_its_status() {
    let dir = tempfile::tempdir().unwrap();
    let mut cx = TestAppContext::single();
    let (_, cx) = window(&mut cx, dir.path(), Keys::default());
    cx.update(|_, app| ely_ui::i18n::install_as("zh-CN", app));
    let reason = Reason::from(&Error::Token(ely_mail_engine::Token::Status(502)));
    let shown = cx.update(|_, app| crate::add_view::said(&reason, app));
    assert!(
        shown.contains("502") && !shown.chars().any(|c| c.is_ascii_alphabetic()),
        "{shown}"
    );
}

#[test]
fn a_proxy_port_out_of_range_reads_in_the_readers_language() {
    let dir = tempfile::tempdir().unwrap();
    let mut cx = TestAppContext::single();
    let (_, cx) = window(&mut cx, dir.path(), Keys::default());
    cx.update(|_, app| ely_ui::i18n::install_as("zh-CN", app));
    let fault = ely_mail_engine::ProxyFault::Port {
        from: "ALL_PROXY".into(),
        address: "http://127.0.0.1:65536".into(),
    };
    let shown = cx.update(|_, app| crate::add_view::said(&Reason::from(&Error::Proxy(fault)), app));
    assert_eq!(shown, "ALL_PROXY 里的 http://127.0.0.1:65536 端口超出范围");
}
