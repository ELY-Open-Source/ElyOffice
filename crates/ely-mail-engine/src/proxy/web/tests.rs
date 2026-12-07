use std::time::SystemTime;

use tokio::{
    io::{AsyncReadExt as _, AsyncWriteExt as _, copy_bidirectional},
    net::{TcpListener, TcpStream},
};

use super::through;
use crate::proxy::{Named, build};

async fn head(stream: &mut (impl tokio::io::AsyncRead + Unpin)) -> String {
    let mut head = Vec::new();
    while !head.ends_with(b"\r\n\r\n") {
        head.push(stream.read_u8().await.unwrap());
    }
    String::from_utf8(head).unwrap()
}

/// A server answering `reply` once, after reading the ask..
async fn web_server(reply: &'static str) -> u16 {
    let web = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = web.local_addr().unwrap().port();
    tokio::spawn(async move {
        let (mut client, _) = web.accept().await.unwrap();
        let asked = head(&mut client).await.to_ascii_lowercase();
        let length = asked
            .lines()
            .find_map(|line| line.strip_prefix("content-length: "))
            .map_or(0, |n| n.parse().unwrap());
        client.read_exact(&mut vec![0u8; length]).await.unwrap();
        client.write_all(reply.as_bytes()).await.unwrap();
    });
    port
}

/// Sign-in and pictures pass an https:// proxy into blocking reads.
#[tokio::test]
async fn sign_in_and_pictures_pass_an_https_proxy() {
    let certs = fake::certs();
    let json = "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 38\r\nConnection: close\r\n\r\n{\"access_token\":\"a-1\",\"expires_in\":60}";
    let token = web_server(json).await;
    let picture = web_server("HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nContent-Length: 3\r\nConnection: close\r\n\r\npng").await;
    let proxy = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_port = proxy.local_addr().unwrap().port();
    let acceptor = certs.acceptor.clone();
    tokio::spawn(async move {
        loop {
            let (tcp, _) = proxy.accept().await.unwrap();
            let mut client = acceptor.accept(tcp).await.unwrap();
            let asked = head(&mut client).await;
            let target = asked.split(' ').nth(1).unwrap().to_owned();
            assert!(asked.starts_with("CONNECT 127.0.0.1:"), "{asked}");
            client
                .write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                .await
                .unwrap();
            let mut server = TcpStream::connect(target).await.unwrap();
            tokio::spawn(async move { copy_bidirectional(&mut client, &mut server).await });
        }
    });
    let address = format!("https://127.0.0.1:{proxy_port}");
    let route = || {
        build(&Named {
            from: "test",
            address: address.clone(),
            skips: Vec::new(),
            system: false,
        })
        .unwrap()
    };
    let config = ureq::Agent::config_builder()
        .proxy(None)
        .http_status_as_error(false)
        .build();
    let signing = through(config.clone(), route(), certs.trusted.clone());
    let fetching = through(config, route(), certs.trusted);
    let done = tokio::task::spawn_blocking(move || {
        let url = format!("http://127.0.0.1:{token}/token");
        let (status, body) =
            crate::oauth::token::sent(&signing, &url, &[("grant_type", "refresh_token".into())])
                .unwrap();
        let tokens =
            crate::oauth::token::answered("test", status, &body, SystemTime::now(), true).unwrap();
        let fetched =
            crate::fetch::fetched(&fetching, &format!("http://127.0.0.1:{picture}/p.png")).unwrap();
        (tokens.access, fetched)
    });
    let (access, (kind, bytes)) = done.await.unwrap();
    assert_eq!(
        (access.as_str(), kind.as_str(), bytes.as_slice()),
        ("a-1", "image/png", &b"png"[..])
    );
}
