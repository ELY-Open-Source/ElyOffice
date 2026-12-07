//! Mail and sign-in go through the named proxy (#35).

use std::sync::{Arc, Mutex};

use base64::{Engine as _, engine::general_purpose::STANDARD};
use ely_mail_engine::{Error, Imap, ProxyFault, Result, Secret, Security, Smtp, fetch, oauth};
use fake::{Certs, certs, expect, login, send, serve};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt, copy_bidirectional},
    net::{TcpListener, TcpStream},
};

/// What each proxy was asked, line by line.
type Asked = Arc<Mutex<Vec<String>>>;

async fn listen() -> (TcpListener, u16) {
    listen_on("127.0.0.1:0").await
}

async fn listen_on(address: &str) -> (TcpListener, u16) {
    let listener = TcpListener::bind(address).await.unwrap();
    let port = listener.local_addr().unwrap().port();
    (listener, port)
}

async fn head(stream: &mut TcpStream) -> String {
    let mut head = Vec::new();
    while !head.ends_with(b"\r\n\r\n") {
        head.push(stream.read_u8().await.unwrap());
    }
    String::from_utf8(head).unwrap()
}

/// A CONNECT proxy giving `answer`; keeps each ask and login.
async fn http_proxy(answer: &'static str) -> (u16, Asked) {
    http_proxy_on("127.0.0.1:0", answer).await
}

async fn http_proxy_on(address: &str, answer: &'static str) -> (u16, Asked) {
    let (listener, port) = listen_on(address).await;
    let asked = Asked::default();
    let seen = asked.clone();
    tokio::spawn(async move {
        loop {
            let (mut client, _) = listener.accept().await.unwrap();
            let head = head(&mut client).await;
            let line = head.lines().next().unwrap().to_owned();
            let target = line.split(' ').nth(1).unwrap().to_owned();
            seen.lock().unwrap().push(line);
            let login = head
                .lines()
                .find(|line| line.starts_with("Proxy-Authorization: "));
            seen.lock().unwrap().extend(login.map(str::to_owned));
            client.write_all(answer.as_bytes()).await.unwrap();
            if answer.starts_with("HTTP/1.1 200") {
                let mut server = TcpStream::connect(target).await.unwrap();
                tokio::spawn(async move { copy_bidirectional(&mut client, &mut server).await });
            }
        }
    });
    (port, asked)
}

/// A CONNECT proxy behind TLS with the test certificate.
async fn tls_proxy(certs: &Certs) -> (u16, Asked) {
    let (listener, port) = listen().await;
    let asked = Asked::default();
    let seen = asked.clone();
    let acceptor = certs.acceptor.clone();
    tokio::spawn(async move {
        loop {
            let (tcp, _) = listener.accept().await.unwrap();
            let Ok(mut client) = acceptor.accept(tcp).await else {
                continue;
            };
            let mut head = Vec::new();
            while !head.ends_with(b"\r\n\r\n") {
                head.push(client.read_u8().await.unwrap());
            }
            let line = String::from_utf8(head)
                .unwrap()
                .lines()
                .next()
                .unwrap()
                .to_owned();
            let target = line.split(' ').nth(1).unwrap().to_owned();
            seen.lock().unwrap().push(line);
            client
                .write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                .await
                .unwrap();
            let mut server = TcpStream::connect(target).await.unwrap();
            tokio::spawn(async move { copy_bidirectional(&mut client, &mut server).await });
        }
    });
    (port, asked)
}

/// Bytes up to a zero.
async fn until_zero(client: &mut TcpStream) -> String {
    let mut text = Vec::new();
    loop {
        match client.read_u8().await.unwrap() {
            0 => return String::from_utf8(text).unwrap(),
            byte => text.push(byte),
        }
    }
}

/// A SOCKS4 proxy, taking 4A names; keeps "user target".
async fn socks4_proxy() -> (u16, Asked) {
    let (listener, port) = listen().await;
    let asked = Asked::default();
    let seen = asked.clone();
    tokio::spawn(async move {
        loop {
            let (mut client, _) = listener.accept().await.unwrap();
            let mut ask = [0u8; 8];
            // A target refused before asking closes without a word.
            if client.read_exact(&mut ask).await.is_err() {
                continue;
            }
            assert_eq!(ask[..2], [4, 1], "a SOCKS4 CONNECT");
            let port = u16::from_be_bytes([ask[2], ask[3]]);
            let user = until_zero(&mut client).await;
            let host = match ask[4..7] {
                [0, 0, 0] => until_zero(&mut client).await,
                _ => std::net::Ipv4Addr::new(ask[4], ask[5], ask[6], ask[7]).to_string(),
            };
            let target = format!("{host}:{port}");
            seen.lock().unwrap().push(format!("{user} {target}"));
            client
                .write_all(&[0, 0x5A, 0, 0, 0, 0, 0, 0])
                .await
                .unwrap();
            let mut server = TcpStream::connect(target).await.unwrap();
            tokio::spawn(async move { copy_bidirectional(&mut client, &mut server).await });
        }
    });
    (port, asked)
}

async fn field(client: &mut TcpStream) -> String {
    let length = client.read_u8().await.unwrap() as usize;
    let mut text = vec![0u8; length];
    client.read_exact(&mut text).await.unwrap();
    String::from_utf8(text).unwrap()
}

/// A SOCKS5 proxy; with `login`, it asks for one.
async fn socks_proxy(login: bool) -> (u16, Asked) {
    let (listener, port) = listen().await;
    let asked = Asked::default();
    let seen = asked.clone();
    tokio::spawn(async move {
        loop {
            let (mut client, _) = listener.accept().await.unwrap();
            let mut hello = [0u8; 2];
            client.read_exact(&mut hello).await.unwrap();
            let mut methods = vec![0u8; hello[1] as usize];
            client.read_exact(&mut methods).await.unwrap();
            if login {
                client.write_all(&[5, 2]).await.unwrap();
                assert_eq!(client.read_u8().await.unwrap(), 1, "RFC 1929");
                let user = field(&mut client).await;
                let password = field(&mut client).await;
                seen.lock().unwrap().push(format!("{user}:{password}"));
                client.write_all(&[1, 0]).await.unwrap();
            } else {
                client.write_all(&[5, 0]).await.unwrap();
            }
            let mut ask = [0u8; 4];
            client.read_exact(&mut ask).await.unwrap();
            assert_eq!(ask[..3], [5, 1, 0], "a CONNECT");
            let host = match ask[3] {
                1 => {
                    let mut ip = [0u8; 4];
                    client.read_exact(&mut ip).await.unwrap();
                    format!("ip {}", std::net::Ipv4Addr::from(ip))
                }
                4 => {
                    let mut ip = [0u8; 16];
                    client.read_exact(&mut ip).await.unwrap();
                    format!("ip [{}]", std::net::Ipv6Addr::from(ip))
                }
                _ => format!("name {}", field(&mut client).await),
            };
            let port = client.read_u16().await.unwrap();
            let target = format!("{}:{port}", host.split_once(' ').unwrap().1);
            seen.lock().unwrap().push(host);
            seen.lock().unwrap().push(target.clone());
            client
                .write_all(&[5, 0, 0, 1, 0, 0, 0, 0, 0, 0])
                .await
                .unwrap();
            // Servers here listen on 127.0.0.1 only; ::1 stands for it.
            let reached = target
                .replace("[::1]", "127.0.0.1")
                .replace("localhost", "127.0.0.1");
            let mut server = TcpStream::connect(reached).await.unwrap();
            tokio::spawn(async move { copy_bidirectional(&mut client, &mut server).await });
        }
    });
    (port, asked)
}

/// One IMAP login and logout; the server's port.
async fn log_in() -> (u16, Result<()>) {
    log_in_trusting(&certs()).await
}

/// As `log_in`, trusting `certs` for server and proxy.
async fn log_in_trusting(certs: &Certs) -> (u16, Result<()>) {
    let (server, _) = serve(
        certs,
        Security::Tls,
        vec![
            send("* OK ready\n"),
            expect("{tag} LOGIN \"ann@example.com\" \"pw\""),
            send("{tag} OK done\n"),
            expect("{tag} CAPABILITY"),
            send("* CAPABILITY IMAP4rev1\n{tag} OK caps\n"),
            expect("{tag} LOGOUT"),
            send("* BYE\n{tag} OK bye\n"),
        ],
    )
    .await;
    let logged = match Imap::connect(
        &server,
        &login(Secret::Password("pw".into())),
        &certs.trusted,
    )
    .await
    {
        Ok(imap) => imap.logout().await,
        Err(err) => Err(err),
    };
    (server.port, logged)
}

/// One SMTP connect; the proxy answers first.
async fn send_mail() -> Result<()> {
    let certs = certs();
    let (server, _) = serve(
        &certs,
        Security::Tls,
        vec![send(
            "220 ready
",
        )],
    )
    .await;
    Smtp::connect(
        &server,
        &login(Secret::Password("pw".into())),
        &certs.trusted,
    )
    .await
    .map(drop)
}

/// A web server giving `reply` once, after reading the ask.
async fn web_server(reply: String) -> u16 {
    web_server_on("127.0.0.1:0", reply).await
}

async fn web_server_on(address: &str, reply: String) -> u16 {
    let (listener, port) = listen_on(address).await;
    tokio::spawn(async move {
        let (mut client, _) = listener.accept().await.unwrap();
        let asked = head(&mut client).await;
        let length = asked
            .lines()
            .find_map(|line| {
                line.to_ascii_lowercase()
                    .strip_prefix("content-length: ")
                    .map(str::to_owned)
            })
            .map_or(0, |length| length.parse().unwrap());
        let mut body = vec![0u8; length];
        client.read_exact(&mut body).await.unwrap();
        client.write_all(reply.as_bytes()).await.unwrap();
    });
    port
}

/// A picture's bytes, fetched as the app does.
async fn picture_of(url: String) -> Vec<u8> {
    tokio::task::spawn_blocking(move || fetch::picture(&url))
        .await
        .unwrap()
        .unwrap()
        .1
}

fn ok(kind: &str, body: &str) -> String {
    format!(
        "HTTP/1.1 200 OK\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

fn provider(token: String) -> oauth::Provider {
    oauth::Provider {
        name: "test",
        authorize: String::new(),
        token,
        client_id: "id".into(),
        scope: String::new(),
        extra: &[],
        redirect_host: "127.0.0.1",
    }
}

fn named(proxy: &str, skip: Option<&str>) {
    // SAFETY: this binary's only test; no reader meanwhile.
    unsafe {
        for name in [
            "ALL_PROXY",
            "all_proxy",
            "HTTPS_PROXY",
            "https_proxy",
            "HTTP_PROXY",
            "http_proxy",
            "NO_PROXY",
            "no_proxy",
        ] {
            std::env::remove_var(name);
        }
        std::env::set_var("ALL_PROXY", proxy);
        if let Some(skip) = skip {
            std::env::set_var("NO_PROXY", skip);
        }
    }
}

#[tokio::test]
async fn mail_and_sign_in_go_through_the_named_proxy() {
    let (port, asked) = http_proxy("HTTP/1.1 200 Connection established\r\n\r\n").await;
    named(&format!("http://127.0.0.1:{port}"), None);
    let (server, logged) = log_in().await;
    logged.unwrap();
    assert_eq!(
        *asked.lock().unwrap(),
        [format!("CONNECT 127.0.0.1:{server} HTTP/1.1")]
    );

    let json = r#"{"access_token":"a-1","expires_in":60}"#;
    let token = web_server(ok("application/json", json)).await;
    let tokens = oauth::refresh(&provider(format!("http://127.0.0.1:{token}/token")), "r-1")
        .await
        .unwrap();
    assert_eq!(tokens.access, "a-1");
    assert_eq!(
        asked.lock().unwrap()[1],
        format!("CONNECT 127.0.0.1:{token} HTTP/1.1")
    );

    // Each redirect is asked of the proxy again.
    let picture = web_server(ok("image/png", "png")).await;
    let moved = format!(
        "HTTP/1.1 302 Found\r\nLocation: http://localhost:{picture}/p.png\r\nContent-Length: 0\r\n\r\n"
    );
    let first = web_server(moved).await;
    named(&format!("http://127.0.0.1:{port}"), Some("127.0.0.1"));
    let url = format!("http://127.0.0.1:{first}/p.png");
    let (kind, bytes) = tokio::task::spawn_blocking(move || fetch::picture(&url))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        (kind.as_str(), bytes.as_slice()),
        ("image/png", &b"png"[..])
    );
    assert_eq!(
        asked.lock().unwrap()[2],
        format!("CONNECT localhost:{picture} HTTP/1.1")
    );

    let (port, asked) = http_proxy("HTTP/1.1 200 Connection established\r\n\r\n").await;
    named(&format!("http://ann:pa%3As%40s@127.0.0.1:{port}"), None);
    log_in().await.1.unwrap();
    let login = format!(
        "Proxy-Authorization: Basic {}",
        STANDARD.encode("ann:pa:s@s")
    );
    assert_eq!(asked.lock().unwrap()[1], login);
    // Sign-in sends the same decoded login.
    let token = web_server(ok("application/json", json)).await;
    oauth::refresh(&provider(format!("http://127.0.0.1:{token}/token")), "r-1")
        .await
        .unwrap();
    assert_eq!(asked.lock().unwrap()[3], login);

    let (port, asked) = socks_proxy(false).await;
    named(&format!("socks5://127.0.0.1:{port}"), None);
    let (server, logged) = log_in().await;
    logged.unwrap();
    assert_eq!(
        *asked.lock().unwrap(),
        ["ip 127.0.0.1".to_owned(), format!("127.0.0.1:{server}")]
    );
    // socks5:// resolves here, socks5h:// leaves it to the proxy.
    let token = web_server(ok("application/json", json)).await;
    let tokens = oauth::refresh(&provider(format!("http://localhost:{token}/token")), "r-1")
        .await
        .unwrap();
    assert_eq!(tokens.access, "a-1");
    let local = asked.lock().unwrap()[2].clone();
    assert!(local == "ip 127.0.0.1" || local == "ip [::1]", "{local}");
    let picture = web_server(ok("image/png", "png")).await;
    assert_eq!(
        picture_of(format!("http://localhost:{picture}/p.png")).await,
        b"png"
    );
    // An IPv6 address goes as one, never to the resolver.
    let token = web_server(ok("application/json", json)).await;
    oauth::refresh(&provider(format!("http://[::1]:{token}/token")), "r-1")
        .await
        .unwrap();
    assert_eq!(asked.lock().unwrap()[6], "ip [::1]");
    let picture = web_server(ok("image/png", "png")).await;
    assert_eq!(
        picture_of(format!("http://[::1]:{picture}/p.png")).await,
        b"png"
    );
    assert_eq!(asked.lock().unwrap()[8], "ip [::1]");
    named(&format!("socks5h://127.0.0.1:{port}"), None);
    let token = web_server(ok("application/json", json)).await;
    oauth::refresh(&provider(format!("http://localhost:{token}/token")), "r-1")
        .await
        .unwrap();
    assert_eq!(asked.lock().unwrap()[10], "name localhost");
    let picture = web_server(ok("image/png", "png")).await;
    assert_eq!(
        picture_of(format!("http://localhost:{picture}/p.png")).await,
        b"png"
    );
    assert_eq!(asked.lock().unwrap()[12], "name localhost");

    let (port, asked) = socks_proxy(true).await;
    named(&format!("socks5://ann:pa%3Ass@127.0.0.1:{port}"), None);
    let (server, logged) = log_in().await;
    logged.unwrap();
    assert_eq!(
        *asked.lock().unwrap(),
        [
            "ann:pa:ss".to_owned(),
            "ip 127.0.0.1".to_owned(),
            format!("127.0.0.1:{server}")
        ]
    );

    let (port, asked) = http_proxy("HTTP/1.1 407 Proxy Authentication Required\r\n\r\n").await;
    named(&format!("http://127.0.0.1:{port}"), None);
    let err = log_in().await.1.unwrap_err();
    let refused = ProxyFault::Refused {
        said: "HTTP/1.1 407 Proxy Authentication Required".into(),
        again: false,
    };
    assert!(
        matches!(&err, Error::Proxy(fault) if *fault == refused),
        "{err}"
    );
    let (busy, _) = http_proxy("HTTP/1.1 503 Service Unavailable\r\n\r\n").await;
    named(&format!("http://127.0.0.1:{busy}"), None);
    let err = log_in().await.1.unwrap_err();
    assert!(
        matches!(&err, Error::Proxy(ProxyFault::Refused { again: true, .. })),
        "{err}"
    );
    let err = send_mail().await.unwrap_err();
    assert!(
        matches!(&err, Error::Proxy(ProxyFault::Refused { again: true, .. })) && err.passes_later(),
        "{err}"
    );
    // Sign-in tunnels too: a busy proxy passes, a refusal stays.
    let err = oauth::refresh(&provider("http://127.0.0.1:1/token".into()), "r-1")
        .await
        .err()
        .unwrap();
    assert!(
        matches!(&err, Error::Proxy(ProxyFault::Refused { again: true, .. })),
        "{err}"
    );
    assert!(err.passes_later(), "{err}");
    named(&format!("http://127.0.0.1:{port}"), None);
    let err = oauth::refresh(&provider("http://127.0.0.1:1/token".into()), "r-1")
        .await
        .err()
        .unwrap();
    assert!(
        matches!(&err, Error::Proxy(fault) if *fault == refused),
        "{err}"
    );
    assert!(!err.passes_later(), "{err}");
    let err = send_mail().await.unwrap_err();
    assert!(
        matches!(&err, Error::Proxy(fault) if *fault == refused) && !err.passes_later(),
        "{err}"
    );

    named(&format!("http://127.0.0.1:{port}"), Some("127.0.0.1"));
    log_in().await.1.unwrap();
    let token = web_server(ok("application/json", json)).await;
    oauth::refresh(&provider(format!("http://127.0.0.1:{token}/token")), "r-1")
        .await
        .unwrap();
    assert_eq!(
        asked.lock().unwrap().len(),
        3,
        "a bypassed host goes straight"
    );

    // A setting that does not parse never means straight.
    named("http://[broken", None);
    let token = web_server(ok("application/json", json)).await;
    let err = oauth::refresh(&provider(format!("http://127.0.0.1:{token}/token")), "r-1")
        .await
        .err()
        .unwrap();
    let unparsed = |err: &Error| matches!(err, Error::Proxy(ProxyFault::Unparsed { from, .. }) if from == "ALL_PROXY");
    assert!(unparsed(&err), "{err}");
    let err = log_in().await.1.unwrap_err();
    assert!(unparsed(&err), "{err}");
    named("http://127.0.0.1:65536", None);
    let err = oauth::refresh(&provider(format!("http://127.0.0.1:{token}/token")), "r-1")
        .await
        .err()
        .unwrap();
    let port = ProxyFault::Port {
        from: "ALL_PROXY".into(),
        address: "http://127.0.0.1:65536".into(),
    };
    assert!(
        matches!(&err, Error::Proxy(fault) if *fault == port),
        "{err}"
    );
    assert!(matches!(log_in().await.1.unwrap_err(), Error::Proxy(fault) if fault == port));

    // An https:// proxy: TLS first, checked as the server is.
    let certs = certs();
    let (port, asked) = tls_proxy(&certs).await;
    named(&format!("https://127.0.0.1:{port}"), None);
    let (server, logged) = log_in_trusting(&certs).await;
    logged.unwrap();
    assert_eq!(
        *asked.lock().unwrap(),
        [format!("CONNECT 127.0.0.1:{server} HTTP/1.1")]
    );
    // Sign-in uses the system's trust: the test one fails.
    let token = web_server(ok("application/json", json)).await;
    let err = oauth::refresh(&provider(format!("http://127.0.0.1:{token}/token")), "r-1")
        .await
        .err()
        .unwrap();
    assert!(matches!(&err, Error::Tls(_)), "{err}");

    // SOCKS4 sends the address; 4A lets the proxy resolve.
    let (port, asked) = socks4_proxy().await;
    named(&format!("socks4://ann@127.0.0.1:{port}"), None);
    let (server, logged) = log_in().await;
    logged.unwrap();
    let token = web_server(ok("application/json", json)).await;
    oauth::refresh(&provider(format!("http://127.0.0.1:{token}/token")), "r-1")
        .await
        .unwrap();
    assert_eq!(
        *asked.lock().unwrap(),
        [
            format!("ann 127.0.0.1:{server}"),
            format!("ann 127.0.0.1:{token}")
        ]
    );
    // socks4:// resolves a name here; IPv6 has no place.
    let picture = web_server(ok("image/png", "png")).await;
    assert_eq!(
        picture_of(format!("http://localhost:{picture}/p.png")).await,
        b"png"
    );
    assert_eq!(asked.lock().unwrap()[2], format!("ann 127.0.0.1:{picture}"));
    let err = oauth::refresh(&provider("http://[::1]:1/token".into()), "r-1")
        .await
        .err()
        .unwrap();
    let v6 = |kind: &str| ProxyFault::NoAddress {
        host: "::1".into(),
        kind: kind.into(),
    };
    assert!(
        matches!(&err, Error::Proxy(fault) if *fault == v6("SOCKS4")),
        "{err}"
    );
    named(&format!("socks4a://127.0.0.1:{port}"), None);
    let token = web_server(ok("application/json", json)).await;
    oauth::refresh(&provider(format!("http://localhost:{token}/token")), "r-1")
        .await
        .unwrap();
    assert_eq!(asked.lock().unwrap()[3], format!(" localhost:{token}"));
    let picture = web_server(ok("image/png", "png")).await;
    assert_eq!(
        picture_of(format!("http://localhost:{picture}/p.png")).await,
        b"png"
    );
    assert_eq!(asked.lock().unwrap()[4], format!(" localhost:{picture}"));
    let err = oauth::refresh(&provider("http://[::1]:1/token".into()), "r-1")
        .await
        .err()
        .unwrap();
    assert!(
        matches!(&err, Error::Proxy(fault) if *fault == v6("SOCKS4A")),
        "{err}"
    );

    // A machine without IPv6 cannot dial a proxy at [::1].
    match std::net::TcpListener::bind("[::1]:0") {
        Err(error) => {
            eprintln!("SKIP: no IPv6 loopback ({error}); the proxy at [::1] is not dialed")
        }
        Ok(_) => {
            let (port, asked) =
                http_proxy_on("[::1]:0", "HTTP/1.1 200 Connection established\r\n\r\n").await;
            named(&format!("http://[::1]:{port}"), None);
            let (server, logged) = log_in().await;
            logged.unwrap();
            assert_eq!(
                *asked.lock().unwrap(),
                [format!("CONNECT 127.0.0.1:{server} HTTP/1.1")]
            );
            // NO_PROXY ::1 sends [::1] straight, past ureq's own reading.
            named(&format!("http://[::1]:{port}"), Some("::1"));
            let json = r#"{"access_token":"a-2","expires_in":60}"#;
            let token = web_server_on("[::1]:0", ok("application/json", json)).await;
            let tokens = oauth::refresh(&provider(format!("http://[::1]:{token}/token")), "r-1")
                .await
                .unwrap();
            assert_eq!(tokens.access, "a-2");
            let picture = web_server_on("[::1]:0", ok("image/png", "png")).await;
            assert_eq!(
                picture_of(format!("http://[::1]:{picture}/p.png")).await,
                b"png"
            );
            assert_eq!(
                asked.lock().unwrap().len(),
                1,
                "a bypassed host goes straight"
            );
        }
    }

    #[cfg(windows)]
    let garbled = <std::ffi::OsString as std::os::windows::ffi::OsStringExt>::from_wide(&[0xD800]);
    #[cfg(unix)]
    let garbled = <std::ffi::OsString as std::os::unix::ffi::OsStringExt>::from_vec(vec![0xff]);
    // SAFETY: this binary's only test; no reader meanwhile.
    unsafe { std::env::set_var("ALL_PROXY", garbled) };
    let err = log_in().await.1.unwrap_err();
    let not_text = ProxyFault::NotText {
        from: "ALL_PROXY".into(),
    };
    assert!(
        matches!(&err, Error::Proxy(fault) if *fault == not_text),
        "{err}"
    );
}
