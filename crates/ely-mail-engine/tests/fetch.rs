use std::{
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{Receiver, Sender, channel},
    },
    thread,
    time::{Duration, Instant},
};

use ely_mail_engine::{Error, fetch};

/// Answers one request with `kind` and `body`.
fn serve(kind: &'static str, body: Vec<u8>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        let mut reader = BufReader::new(stream.try_clone().unwrap());
        let mut line = String::new();
        while reader.read_line(&mut line).unwrap() > 2 {
            line.clear();
        }
        let mut stream = stream;
        let head = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: {kind}\r\nContent-Length: {}\r\n\r\n",
            body.len()
        );
        stream.write_all(head.as_bytes()).unwrap();
        // The client may stop reading a body it refuses.
        stream.write_all(&body).ok();
    });
    format!("http://127.0.0.1:{port}/p.png")
}

#[test]
fn a_web_picture_comes_with_its_type() {
    let url = serve("image/PNG; charset=binary", b"\x89PNG".to_vec());
    let (kind, bytes) = fetch::picture(&url).unwrap();
    assert_eq!(kind, "image/png");
    assert_eq!(bytes, b"\x89PNG");
}

#[test]
fn only_web_pictures_under_the_limit_are_taken() {
    let page = serve("text/html", b"<p>no</p>".to_vec());
    let refused = |result: ely_mail_engine::Result<_>| matches!(result, Err(Error::Fetch(_)));
    assert!(refused(fetch::picture(&page)));
    assert!(refused(fetch::picture("file:///etc/passwd")));
    let huge = serve("image/png", vec![0; fetch::LARGEST as usize + 1]);
    assert!(refused(fetch::picture(&huge)));
}

/// How long a test waits for its own servers.
const WAIT: Duration = Duration::from_secs(10);

/// Takes one connection, or none within `WAIT`.
fn accepted(listener: &TcpListener) -> Option<TcpStream> {
    listener.set_nonblocking(true).unwrap();
    let until = Instant::now() + WAIT;
    while Instant::now() < until {
        if let Ok((stream, _)) = listener.accept() {
            stream.set_nonblocking(false).unwrap();
            return Some(stream);
        }
        thread::sleep(Duration::from_millis(5));
    }
    None
}

/// One redirect to `to`, after `go` says or `pause` passes.
fn redirect(to: String, asked: Sender<()>, go: Receiver<()>, pause: Duration) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    thread::spawn(move || {
        let Some(stream) = accepted(&listener) else {
            return;
        };
        let mut reader = BufReader::new(stream.try_clone().unwrap());
        let mut line = String::new();
        while reader.read_line(&mut line).unwrap_or(0) > 2 {
            line.clear();
        }
        asked.send(()).ok();
        go.recv_timeout(pause).ok();
        let mut stream = stream;
        let head = format!("HTTP/1.1 302 Found\r\nLocation: {to}\r\nContent-Length: 0\r\n\r\n");
        stream.write_all(head.as_bytes()).ok();
    });
    format!("http://127.0.0.1:{port}/r")
}

#[test]
fn a_redirect_is_followed_unless_the_fetch_stopped_meanwhile() {
    // Followed while going.
    let (asked, _heard) = channel();
    let (_go, wait) = channel();
    let url = redirect(
        serve("image/png", b"\x89PNG".to_vec()),
        asked,
        wait,
        Duration::ZERO,
    );
    let got = fetch::picture_while(&url, &|| true).unwrap();
    assert_eq!(got.map(|(kind, _)| kind).as_deref(), Some("image/png"));
    // Stopped after the first request: the target hears nothing.
    let target = TcpListener::bind("127.0.0.1:0").unwrap();
    let to = format!(
        "http://127.0.0.1:{}/p.png",
        target.local_addr().unwrap().port()
    );
    let (asked, heard) = channel();
    let (go, wait) = channel();
    let url = redirect(to, asked, wait, WAIT);
    let going = Arc::new(AtomicBool::new(true));
    let flag = going.clone();
    let fetching = thread::spawn(move || {
        fetch::picture_while(&url, &|| flag.load(Ordering::SeqCst)).map(|got| got.is_some())
    });
    heard
        .recv_timeout(WAIT)
        .expect("the first server was asked");
    going.store(false, Ordering::SeqCst);
    go.send(()).unwrap();
    assert!(
        !fetching.join().unwrap().unwrap(),
        "stopped, so nothing came"
    );
    target.set_nonblocking(true).unwrap();
    assert!(
        target.accept().is_err(),
        "the redirect's target was never asked"
    );
}

#[test]
fn every_hop_shares_one_time_limit() {
    let end = serve("image/png", b"\x89PNG".to_vec());
    let hold = Duration::from_millis(400);
    let (asked, _heard) = channel();
    let (_go, wait) = channel();
    let middle = redirect(end, asked, wait, hold);
    let (asked, _heard) = channel();
    let (_go, wait) = channel();
    let first = redirect(middle, asked, wait, hold);
    let fetched = fetch::picture_within(&first, &|| true, Duration::from_millis(600));
    assert!(
        matches!(fetched, Err(Error::Fetch(_))),
        "two hops of 400 ms pass 600"
    );
}

#[test]
fn a_redirect_place_resolves_against_the_last() {
    let from = "https://a.ex/mail/p/one.gif?x=1";
    let hop = |place| fetch::hop(from, place);
    assert_eq!(
        hop("HTTPS://b.ex/x.png").as_deref(),
        Some("https://b.ex/x.png")
    );
    assert_eq!(hop("//c.ex/y.png").as_deref(), Some("https://c.ex/y.png"));
    assert_eq!(hop("/z.png").as_deref(), Some("https://a.ex/z.png"));
    assert_eq!(
        hop("two.png").as_deref(),
        Some("https://a.ex/mail/p/two.png")
    );
    assert_eq!(
        hop("?x=2").as_deref(),
        Some("https://a.ex/mail/p/one.gif?x=2")
    );
    assert_eq!(
        hop("../q/r.png").as_deref(),
        Some("https://a.ex/mail/q/r.png")
    );
    assert_eq!(
        hop("ftp://b.ex/x").as_deref(),
        Some("ftp://b.ex/x"),
        "then refused"
    );
    let (asked, _heard) = channel();
    let (_go, wait) = channel();
    let away = redirect("ftp://b.ex/x".into(), asked, wait, Duration::ZERO);
    assert!(matches!(
        fetch::picture_while(&away, &|| true),
        Err(Error::Fetch(_))
    ));
}
