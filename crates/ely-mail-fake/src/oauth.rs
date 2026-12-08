//! A fake token endpoint and browser for OAuth tests.

use std::{
    collections::HashMap,
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    sync::mpsc,
    thread,
};

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use ely_mail_engine::oauth::{Provider, SignIn, Tokens};

/// Answers each request in turn; reports each form.
pub fn endpoint(answers: Vec<(u16, String)>) -> (String, mpsc::Receiver<HashMap<String, String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/token", listener.local_addr().unwrap());
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        for (status, body) in answers {
            let (mut stream, asked) = loop {
                let (mut stream, _) = listener.accept().unwrap();
                match form(&mut stream) {
                    Ok(asked) => break (stream, asked),
                    // A stray client; the next may be real.
                    Err(why) => eprintln!("fake oauth: dropped a connection: {why}"),
                }
            };
            // Tests that ignore the forms drop the receiver.
            sender.send(asked).ok();
            let reply = format!(
                "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(reply.as_bytes()).unwrap();
        }
    });
    (url, receiver)
}

/// How every token request starts.
const TOKEN_POST: &[u8] = b"POST /token ";

/// The posted form, or why the connection never asked.
fn form(stream: &mut TcpStream) -> Result<HashMap<String, String>, String> {
    let mut data = Vec::new();
    let mut chunk = [0u8; 4096];
    loop {
        let asked = data.starts_with(TOKEN_POST);
        let count = match stream.read(&mut chunk) {
            Ok(count) => count,
            Err(err) if !asked => return Err(err.to_string()),
            Err(err) => panic!("the token request broke: {err}"),
        };
        assert!(count > 0 || !asked, "the token request ended early");
        if count == 0 {
            return Err(format!("ended after {} bytes", data.len()));
        }
        data.extend_from_slice(&chunk[..count]);
        let shared = data.len().min(TOKEN_POST.len());
        if data[..shared] != TOKEN_POST[..shared] {
            return Err("not a token request".into());
        }
        let text = String::from_utf8_lossy(&data).to_string();
        if let Some((head, rest)) = text.split_once("\r\n\r\n") {
            let length: usize = head
                .lines()
                .find_map(|line| {
                    line.to_ascii_lowercase()
                        .strip_prefix("content-length:")
                        .map(|v| v.trim().parse().unwrap())
                })
                .expect("the token request has a length");
            assert!(rest.len() <= length, "the token request overran");
            if rest.len() == length {
                return Ok(form_urlencoded::parse(rest.as_bytes())
                    .into_owned()
                    .collect());
            }
        }
    }
}

pub fn provider(token: String) -> Provider {
    Provider {
        name: "test",
        authorize: "https://auth.example/authorize".into(),
        token,
        client_id: "client-1".into(),
        scope: "mail openid email".into(),
        extra: &[("prompt", "consent")],
        redirect_host: "127.0.0.1",
    }
}

pub fn id_token(claims: &str) -> String {
    format!("e30.{}.sig", URL_SAFE_NO_PAD.encode(claims))
}

pub fn query(url: &str) -> HashMap<String, String> {
    let (_, query) = url.split_once('?').unwrap();
    form_urlencoded::parse(query.as_bytes())
        .into_owned()
        .collect()
}

/// The browser following the redirect; returns the status line.
pub fn browse(redirect: &str, path: &str) -> String {
    let address = redirect.trim_start_matches("http://");
    let mut stream = TcpStream::connect(address).unwrap();
    write!(stream, "GET {path} HTTP/1.1\r\nHost: {address}\r\n\r\n").unwrap();
    let mut reply = String::new();
    stream.read_to_string(&mut reply).unwrap();
    reply.lines().next().unwrap().to_owned()
}

/// The browser coming back to the page `url` opened.
pub fn approve(url: &str) -> thread::JoinHandle<String> {
    let asked = query(url);
    let (redirect, state) = (asked["redirect_uri"].clone(), asked["state"].clone());
    thread::spawn(move || browse(&redirect, &format!("/?code=c&state={state}")))
}

/// Completes a sign-in whose endpoint answers with body.
pub async fn signed_in(body: String) -> ely_mail_engine::Result<Tokens> {
    let (token, _) = endpoint(vec![(200, body)]);
    let sign_in = SignIn::start(provider(token), "").await.unwrap();
    let browser = approve(sign_in.url());
    let result = sign_in.finish().await;
    browser.join().unwrap();
    result
}

#[cfg(test)]
mod tests {
    use std::{
        io::{Read, Write},
        net::{Shutdown, TcpStream},
        sync::mpsc::RecvTimeoutError,
        time::Duration,
    };

    use super::endpoint;

    #[test]
    fn a_stray_connection_first_leaves_the_waiting_request_served() {
        let (url, asked) = endpoint(vec![(200, "{}".into())]);
        let address = url.trim_start_matches("http://").trim_end_matches("/token");
        let mut stray = TcpStream::connect(address).unwrap();
        let mut real = TcpStream::connect(address).unwrap();
        let body = "grant_type=refresh_token";
        write!(
            real,
            "POST /token HTTP/1.1\r\nHost: {address}\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        )
        .unwrap();
        stray.write_all(&[0x16, 0x03, 0x01, 0x00]).unwrap();
        stray.shutdown(Shutdown::Write).unwrap();
        let mut reply = String::new();
        real.read_to_string(&mut reply).unwrap();
        assert!(reply.starts_with("HTTP/1.1 200"), "{reply}");
        assert_eq!(asked.recv().unwrap()["grant_type"], "refresh_token");
    }

    fn post(address: &str, head: &str, body: &str) -> TcpStream {
        let mut stream = TcpStream::connect(address).unwrap();
        // One write: a dropped peer resets later writes.
        let request = format!("{head}\r\nHost: {address}\r\n{body}");
        stream.write_all(request.as_bytes()).unwrap();
        stream
    }

    #[test]
    fn a_truncated_token_request_fails_the_endpoint() {
        let (url, asked) = endpoint(vec![(200, "{}".into())]);
        let address = url.trim_start_matches("http://").trim_end_matches("/token");
        let cut = post(
            address,
            "POST /token HTTP/1.1",
            "Content-Length: 40\r\n\r\ngrant_type=",
        );
        cut.shutdown(Shutdown::Write).unwrap();
        let ended = asked.recv_timeout(Duration::from_secs(60));
        assert_eq!(ended, Err(RecvTimeoutError::Disconnected));
    }

    #[test]
    fn another_request_with_a_body_leaves_the_answer() {
        let (url, asked) = endpoint(vec![(200, "{}".into())]);
        let address = url.trim_start_matches("http://").trim_end_matches("/token");
        let mut other = post(
            address,
            "POST /other HTTP/1.1",
            "Content-Length: 3\r\n\r\na=b",
        );
        let body = "grant_type=refresh_token";
        let length = format!("Content-Length: {}\r\n\r\n{body}", body.len());
        let mut real = post(address, "POST /token HTTP/1.1", &length);
        let mut reply = String::new();
        real.read_to_string(&mut reply).unwrap();
        assert!(reply.starts_with("HTTP/1.1 200"), "{reply}");
        assert_eq!(asked.recv().unwrap()["grant_type"], "refresh_token");
        let mut dropped = String::new();
        // Closed or reset, either way unanswered.
        other.read_to_string(&mut dropped).ok();
        assert_eq!(dropped, "");
    }
}
