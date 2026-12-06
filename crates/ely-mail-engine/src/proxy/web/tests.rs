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

/// Sign-in and pictures pass an https:// proxy into blocking reads.
#[tokio::test]
async fn a_web_request_passes_an_https_proxy() {
    let certs = fake::certs();
    let web = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let web_port = web.local_addr().unwrap().port();
    tokio::spawn(async move {
        let (mut client, _) = web.accept().await.unwrap();
        head(&mut client).await;
        client.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 3\r\nConnection: close\r\n\r\npng").await.unwrap();
    });
    let proxy = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_port = proxy.local_addr().unwrap().port();
    let acceptor = certs.acceptor.clone();
    tokio::spawn(async move {
        let (tcp, _) = proxy.accept().await.unwrap();
        let mut client = acceptor.accept(tcp).await.unwrap();
        let asked = head(&mut client).await;
        assert!(asked.starts_with(&format!("CONNECT 127.0.0.1:{web_port} ")), "{asked}");
        client.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n").await.unwrap();
        let mut server = TcpStream::connect(("127.0.0.1", web_port)).await.unwrap();
        copy_bidirectional(&mut client, &mut server).await.unwrap();
    });
    let address = format!("https://127.0.0.1:{proxy_port}");
    let route = build(&Named { from: "test", address, skips: Vec::new(), system: false }).unwrap();
    let agent = through(ureq::Agent::config_builder().build(), route, certs.trusted);
    let url = format!("http://127.0.0.1:{web_port}/p.png");
    let body = tokio::task::spawn_blocking(move || agent.get(&url).call().unwrap().body_mut().read_to_vec().unwrap());
    assert_eq!(body.await.unwrap(), b"png");
}
