//! R27.107: a closed connection names its step.

use ely_mail_engine::{Error, Secret, Security, Smtp};
use fake::{Step, certs, expect, login, send, serve};

async fn connect(security: Security, steps: Vec<Step>, secret: Secret) -> Error {
    let certs = certs();
    let (server, script) = serve(&certs, security, steps).await;
    let err = Smtp::connect(&server, &login(secret), &certs.trusted)
        .await
        .err()
        .unwrap();
    script.await.unwrap().unwrap();
    err
}

#[tokio::test]
async fn a_connection_closed_before_the_greeting_says_so() {
    // As a proxy that drops SMTP ports.
    let err = connect(Security::StartTls, vec![], Secret::Password("pw".into())).await;
    assert!(
        matches!(
            err,
            Error::Closed(ely_mail_engine::Stage::WaitingForGreeting)
        ),
        "{err}"
    );
}

#[tokio::test]
async fn a_connection_closed_at_xoauth2_says_so() {
    let steps = vec![
        send("220 mx ready\n"),
        expect("EHLO [127.0.0.1]"),
        send("250-mx\n250 AUTH XOAUTH2\n"),
        Step::Prefix("AUTH XOAUTH2 ".into()),
    ];
    let err = connect(Security::Tls, steps, Secret::Token("tok".into())).await;
    assert!(
        matches!(err, Error::Closed(ely_mail_engine::Stage::LoggingIn)),
        "{err}"
    );
}

#[tokio::test]
async fn a_greeting_that_is_not_smtp_is_unreadable_not_closed() {
    let steps = vec![send("HTTP/1.1 403 Forbidden\n"), Step::Hang];
    let err = connect(Security::StartTls, steps, Secret::Password("pw".into())).await;
    assert!(matches!(err, Error::Protocol(_)), "{err}");
}

#[tokio::test]
async fn a_connection_closed_after_quit_says_so() {
    let certs = certs();
    let steps = vec![
        send("220 mx ready\n"),
        expect("EHLO [127.0.0.1]"),
        send("250-mx\n250 AUTH XOAUTH2\n"),
        Step::Prefix("AUTH XOAUTH2 ".into()),
        send("235 ok\n"),
        expect("QUIT"),
    ];
    let (server, script) = serve(&certs, Security::Tls, steps).await;
    let smtp = Smtp::connect(&server, &login(Secret::Token("tok".into())), &certs.trusted)
        .await
        .unwrap();
    let err = smtp.quit().await.err().unwrap();
    script.await.unwrap().unwrap();
    assert!(
        matches!(err, Error::Closed(ely_mail_engine::Stage::LoggingOut)),
        "{err}"
    );
}

#[tokio::test]
async fn a_connection_closed_in_the_tls_handshake_says_so() {
    let steps = vec![
        send("220 mx ready\n"),
        expect("EHLO [127.0.0.1]"),
        send("250-mx\n250 STARTTLS\n"),
        expect("STARTTLS"),
        send("220 go\n"),
    ];
    let err = connect(Security::StartTls, steps, Secret::Password("pw".into())).await;
    assert!(
        matches!(err, Error::Closed(ely_mail_engine::Stage::StartingTls)),
        "{err}"
    );
}

#[tokio::test]
async fn starttls_against_implicit_tls_waits_for_a_greeting() {
    // The server waits for a ClientHello; the client for 220.
    let certs = certs();
    let (mut server, script) = serve(&certs, Security::Tls, vec![Step::Hang]).await;
    server.security = Security::StartTls;
    let err = Smtp::connect(
        &server,
        &login(Secret::Password("pw".into())),
        &certs.trusted,
    )
    .await
    .err()
    .unwrap();
    assert!(
        matches!(
            err,
            Error::Timeout(ely_mail_engine::Stage::WaitingForGreeting)
        ),
        "{err}"
    );
    script.abort();
}

#[tokio::test]
async fn implicit_tls_against_starttls_fails_the_handshake() {
    let certs = certs();
    let (mut server, script) = serve(
        &certs,
        Security::StartTls,
        vec![send("220 mx ready\n"), Step::Hang],
    )
    .await;
    server.security = Security::Tls;
    let err = Smtp::connect(
        &server,
        &login(Secret::Password("pw".into())),
        &certs.trusted,
    )
    .await
    .err()
    .unwrap();
    assert!(matches!(err, Error::Tls(_)), "{err}");
    script.abort();
}

/// Logged in by XOAUTH2 over TLS, then `rest`.
fn token_session(rest: Vec<Step>) -> Vec<Step> {
    let mut steps = vec![
        send("220 mx ready\n"),
        expect("EHLO [127.0.0.1]"),
        send("250-mx\n250 AUTH XOAUTH2\n"),
        Step::Prefix("AUTH XOAUTH2 ".into()),
        send("235 ok\n"),
    ];
    steps.extend(rest);
    steps
}

async fn send_one(rest: Vec<Step>) -> Error {
    let certs = certs();
    let (server, script) = serve(&certs, Security::Tls, token_session(rest)).await;
    let mut smtp = Smtp::connect(&server, &login(Secret::Token("tok".into())), &certs.trusted)
        .await
        .unwrap();
    let to = ["bo@example.com".to_owned()];
    let err = smtp
        .send("ann@example.com", &to, b"Subject: Hi\r\n\r\nHello\r\n")
        .await
        .err()
        .unwrap();
    script.await.unwrap().unwrap();
    err
}

#[tokio::test]
async fn a_connection_closed_at_mail_from_is_closed_and_retried() {
    let err = send_one(vec![expect("MAIL FROM:<ann@example.com>")]).await;
    assert!(
        matches!(err, Error::Closed(ely_mail_engine::Stage::Sending)),
        "{err}"
    );
}

#[tokio::test]
async fn a_connection_closed_before_acceptance_is_unsure_and_says_closed() {
    let rest = vec![
        expect("MAIL FROM:<ann@example.com>"),
        send("250 ok\n"),
        expect("RCPT TO:<bo@example.com>"),
        send("250 ok\n"),
        expect("DATA"),
        send("354 go\n"),
        Step::Data("Subject: Hi\n\nHello".into()),
    ];
    let err = send_one(rest).await;
    let closed = matches!(&err, Error::Unsure(why) if matches!(**why, Error::Closed(ely_mail_engine::Stage::WaitingToAccept)));
    assert!(closed, "{err}");
}
