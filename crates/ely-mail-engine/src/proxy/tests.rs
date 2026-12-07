use ureq::{ProxyProtocol, http::Uri};

use super::{Named, build, scutil, windows};
use crate::{Error, ProxyFault};

/// `scutil --proxy` with ClashX's settings.
const CLASH: &str = "<dictionary> {
  ExceptionsList : <array> {
    0 : *.local
  }
  FTPPassive : 1
  HTTPEnable : 1
  HTTPPort : 7890
  HTTPProxy : 127.0.0.1
  HTTPSEnable : 1
  HTTPSPort : 7891
  HTTPSProxy : 127.0.0.1
  SOCKSEnable : 1
  SOCKSPort : 7892
  SOCKSProxy : 127.0.0.2
}
";

fn skipped(proxy: &ureq::Proxy, host: &str) -> bool {
    proxy.is_no_proxy(&format!("http://{host}/").parse::<Uri>().unwrap())
}

fn named(address: &str, system: bool) -> Named {
    Named {
        from: "test",
        address: address.into(),
        skips: Vec::new(),
        system,
    }
}

#[test]
fn the_secure_web_proxy_comes_first_with_its_exceptions() {
    let proxy = build(&scutil(CLASH).unwrap().expect("a proxy"))
        .unwrap()
        .proxy;
    assert_eq!(
        (proxy.protocol(), proxy.host(), proxy.port()),
        (ProxyProtocol::Http, "127.0.0.1", 7891)
    );
    assert!(skipped(&proxy, "printer.local"));
    assert!(!skipped(&proxy, "imap.gmail.com"));
}

#[test]
fn socks_stands_in_when_no_web_proxy_is_on() {
    let text = CLASH
        .replace("HTTPEnable : 1", "HTTPEnable : 0")
        .replace("HTTPSEnable : 1", "HTTPSEnable : 0");
    let proxy = build(&scutil(&text).unwrap().expect("a proxy"))
        .unwrap()
        .proxy;
    assert_eq!(
        (proxy.protocol(), proxy.host(), proxy.port()),
        (ProxyProtocol::Socks5, "127.0.0.2", 7892)
    );
}

#[test]
fn none_on_or_only_a_pac_file_goes_straight() {
    assert!(
        scutil("<dictionary> {\n  HTTPEnable : 0\n}\n")
            .unwrap()
            .is_none()
    );
    let pac = "<dictionary> {\n  ProxyAutoConfigEnable : 1\n  ProxyAutoConfigURLString : http://x/p.pac\n}\n";
    assert!(scutil(pac).unwrap().is_none());
}

#[test]
fn a_proxy_on_without_a_port_is_an_error() {
    let err = scutil("<dictionary> {\n  HTTPSEnable : 1\n  HTTPSProxy : 127.0.0.1\n}\n")
        .err()
        .expect("an error");
    assert!(
        matches!(&err, Error::Proxy(ProxyFault::NoProxy { from }) if from == "scutil"),
        "{err}"
    );
}

#[test]
fn windows_reads_one_proxy_or_one_per_scheme() {
    let proxy = build(&windows("127.0.0.1:7890", "localhost;*.corp.example;<local>").unwrap())
        .unwrap()
        .proxy;
    assert_eq!(
        (proxy.protocol(), proxy.host(), proxy.port()),
        (ProxyProtocol::Http, "127.0.0.1", 7890)
    );
    assert!(skipped(&proxy, "mail.corp.example"));
    assert!(!skipped(&proxy, "imap.gmail.com"));
    let each = build(&windows("ftp=f:1;http=h:2;https=s:3;socks=k:4", "").unwrap())
        .unwrap()
        .proxy;
    assert_eq!(
        (each.protocol(), each.host(), each.port()),
        (ProxyProtocol::Http, "s", 3)
    );
    let socks = build(&windows("socks=k:4", "").unwrap()).unwrap().proxy;
    assert_eq!(
        (socks.protocol(), socks.host(), socks.port()),
        (ProxyProtocol::Socks5, "k", 4)
    );
    let err = windows("ftp=ann:secret@f:1", "").err().expect("an error");
    assert!(
        matches!(&err, Error::Proxy(ProxyFault::NoProxy { from }) if from == "ProxyServer"),
        "{err}"
    );
}

#[test]
fn a_proxy_at_an_ipv6_address_reads_with_its_port() {
    let proxy = build(&named("http://[::1]:7890", false)).unwrap().proxy;
    assert_eq!(
        (proxy.protocol(), proxy.host(), proxy.port()),
        (ProxyProtocol::Http, "[::1]", 7890)
    );
}

#[test]
fn loopback_skips_the_system_proxy_but_not_a_named_one() {
    let system = build(&named("http://127.0.0.1:7890", true)).unwrap().proxy;
    let variable = build(&named("http://127.0.0.1:7890", false)).unwrap().proxy;
    for host in ["127.0.0.1", "localhost", "[::1]"] {
        assert!(skipped(&system, host), "{host}");
        assert!(!skipped(&variable, host), "{host}");
    }
    assert!(!skipped(&system, "imap.gmail.com"));
}

#[test]
fn credentials_are_decoded_and_bad_settings_refused() {
    let route = build(&named("http://ann:pa%3As%40s@127.0.0.1:7890", false)).unwrap();
    assert_eq!(route.login, Some(("ann".into(), "pa:s@s".into())));
    let plain = build(&named("http://ann:pass@127.0.0.1:7890", false)).unwrap();
    assert_eq!(plain.login, Some(("ann".into(), "pass".into())));
    let err = build(&named("http://ann:%FF@127.0.0.1:7890", false))
        .err()
        .expect("an error");
    let escaped = ProxyFault::Escaped {
        from: "test".into(),
        address: "http://127.0.0.1:7890".into(),
    };
    assert!(
        matches!(&err, Error::Proxy(fault) if *fault == escaped),
        "{err}"
    );
    let err = build(&named("http://[broken", false))
        .err()
        .expect("an error");
    assert!(
        matches!(&err, Error::Proxy(ProxyFault::Unparsed { from, .. }) if from == "test"),
        "{err}"
    );
}

#[test]
fn errors_carry_no_login_and_ports_must_fit() {
    let err = build(&named("http://ann:secret@[broken", false))
        .err()
        .expect("an error");
    let Error::Proxy(ProxyFault::Unparsed { address, .. }) = &err else {
        panic!("{err}")
    };
    assert_eq!(address, "http://[broken");
    for address in [
        "http://127.0.0.1:99999",
        "http://ann:secret@[::1]:70000",
        "127.0.0.1:65536",
    ] {
        let err = build(&named(address, false)).err().expect("an error");
        let Error::Proxy(ProxyFault::Port { address, .. }) = &err else {
            panic!("{err}")
        };
        assert!(!address.contains("secret"), "{address}");
    }
    assert_eq!(
        build(&named("http://[::1]:7890", false))
            .unwrap()
            .proxy
            .port(),
        7890
    );
}

#[test]
fn an_ipv6_system_proxy_reads() {
    let text = "<dictionary> {\n  HTTPSEnable : 1\n  HTTPSPort : 7890\n  HTTPSProxy : ::1\n}\n";
    let proxy = build(&scutil(text).unwrap().expect("a proxy"))
        .unwrap()
        .proxy;
    assert_eq!(
        (proxy.host().trim_matches(['[', ']']), proxy.port()),
        ("::1", 7890)
    );
}

fn missing<T>() -> std::io::Result<T> {
    Err(std::io::ErrorKind::NotFound.into())
}

#[test]
fn registry_values_missing_are_unset_and_unreadable_ones_errors() {
    let read = |enable, skips| super::Registry {
        enable,
        server: Ok("127.0.0.1:7890".into()),
        skips,
        pac: missing(),
    };
    assert!(
        super::registry(read(missing(), missing()))
            .unwrap()
            .is_none()
    );
    assert!(super::registry(read(Ok(0), missing())).unwrap().is_none());
    let named = super::registry(read(Ok(1), Ok("*.corp.example".into())))
        .unwrap()
        .expect("a proxy");
    assert!(skipped(&build(&named).unwrap().proxy, "mail.corp.example"));
    let denied = std::io::Error::from(std::io::ErrorKind::PermissionDenied);
    let err = super::registry(read(Err(denied), missing()))
        .err()
        .expect("an error");
    assert!(
        matches!(&err, Error::Proxy(ProxyFault::Unread { from, .. }) if from == "ProxyEnable"),
        "{err}"
    );
    let mistyped = std::io::Error::from(std::io::ErrorKind::InvalidData);
    let err = super::registry(read(Ok(1), Err(mistyped)))
        .err()
        .expect("an error");
    assert!(
        matches!(&err, Error::Proxy(ProxyFault::Unread { from, .. }) if from == "ProxyOverride"),
        "{err}"
    );
    let gone = super::Registry {
        enable: Ok(1),
        server: missing(),
        skips: missing(),
        pac: missing(),
    };
    let err = super::registry(gone).err().expect("an error");
    assert!(
        matches!(&err, Error::Proxy(ProxyFault::NoProxy { from }) if from == "ProxyServer"),
        "{err}"
    );
}

#[test]
fn an_ipv6_proxy_is_dialled_without_brackets() {
    let proxy = build(&named("http://[::1]:7890", false)).unwrap().proxy;
    assert_eq!(super::socket_host(&proxy), "::1");
    let named_host = build(&named("http://proxy.example:7890", false))
        .unwrap()
        .proxy;
    assert_eq!(super::socket_host(&named_host), "proxy.example");
}

#[test]
fn a_target_is_an_address_or_a_name_once() {
    use super::Target;
    let v6 = Target::Ip("::1".parse().unwrap());
    assert_eq!(
        (Target::of("[::1]"), Target::of("::1")),
        (v6, Target::Ip("::1".parse().unwrap()))
    );
    assert_eq!(
        Target::of("127.0.0.1"),
        Target::Ip("127.0.0.1".parse().unwrap())
    );
    assert_eq!(
        Target::of("mail.example"),
        Target::Name("mail.example".into())
    );
}

#[test]
fn no_proxy_takes_an_ipv6_host_either_way() {
    for skip in ["::1", "[::1]"] {
        let proxy = build(&Named {
            skips: vec![skip.into()],
            ..named("http://127.0.0.1:7890", false)
        })
        .unwrap()
        .proxy;
        assert!(
            proxy.is_no_proxy(&"https://[::1]/".parse::<Uri>().unwrap()),
            "{skip}"
        );
    }
}

/// What one proxy was asked, in a line.
async fn recorded(
    client: &mut (impl tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin),
    scheme: &str,
) -> std::io::Result<String> {
    use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
    match scheme {
        "http" | "https" => {
            let mut head = Vec::new();
            while !head.ends_with(b"\r\n\r\n") {
                head.push(client.read_u8().await?);
            }
            client.write_all(b"HTTP/1.1 200 OK\r\n\r\n").await?;
            Ok(String::from_utf8_lossy(&head)
                .lines()
                .next()
                .unwrap_or_default()
                .to_owned())
        }
        "socks4" | "socks4a" => {
            let mut ask = [0u8; 8];
            client.read_exact(&mut ask).await?;
            let mut rest = Vec::new();
            while rest.iter().filter(|byte| **byte == 0).count()
                < 1 + usize::from(ask[4..7] == [0, 0, 0])
            {
                rest.push(client.read_u8().await?);
            }
            client.write_all(&[0, 0x5A, 0, 0, 0, 0, 0, 0]).await?;
            let name = String::from_utf8_lossy(&rest)
                .split('\0')
                .nth(1)
                .unwrap_or_default()
                .to_owned();
            let (head, port) = (&ask[..2], u16::from_be_bytes([ask[2], ask[3]]));
            let ip = std::net::Ipv4Addr::new(ask[4], ask[5], ask[6], ask[7]);
            Ok(format!("{head:?} :{port} {ip} {name}")
                .trim_end()
                .to_owned())
        }
        _ => {
            let mut hello = [0u8; 3];
            client.read_exact(&mut hello).await?;
            client.write_all(&[5, 0]).await?;
            let mut ask = [0u8; 4];
            client.read_exact(&mut ask).await?;
            let host = match ask[3] {
                1 => std::net::Ipv4Addr::from(client.read_u32().await?).to_string(),
                4 => std::net::Ipv6Addr::from(client.read_u128().await?).to_string(),
                _ => {
                    let mut name = vec![0u8; client.read_u8().await? as usize];
                    client.read_exact(&mut name).await?;
                    String::from_utf8_lossy(&name).into_owned()
                }
            };
            let port = client.read_u16().await?;
            client.write_all(&[5, 0, 0, 1, 0, 0, 0, 0, 0, 0]).await?;
            Ok(format!(
                "{hello:?} {:?} ATYP {} {host} :{port}",
                &ask[..3],
                ask[3]
            ))
        }
    }
}

/// One tunnel to `host:80`: what the proxy read.
async fn asked(scheme: &'static str, host: &str) -> Result<String, Error> {
    let certs = fake::certs();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let acceptor = certs.acceptor.clone();
    let proxy = tokio::spawn(async move {
        let (tcp, _) = listener.accept().await.unwrap();
        match scheme {
            "https" => recorded(&mut acceptor.accept(tcp).await.unwrap(), scheme).await,
            _ => recorded(&mut { tcp }, scheme).await,
        }
    });
    let route = build(&named(&format!("{scheme}://127.0.0.1:{port}"), false)).unwrap();
    let tunnel = super::tunnel(&route, host, 80, &certs.trusted).await;
    let line = proxy.await.unwrap();
    tunnel.map(|_| line.unwrap())
}

/// SOCKS5 hello, CONNECT head, address and port.
const V5_V4: &str = "[5, 1, 0] [5, 1, 0] ATYP 1 127.0.0.1 :80";
const V5_V6: &str = "[5, 1, 0] [5, 1, 0] ATYP 4 ::1 :80";

/// Each type sends each target form as it should.
#[tokio::test]
async fn every_proxy_type_sends_each_target_form_exactly() {
    let no_address = |kind: &str| {
        Err(format!(
            "{}",
            ProxyFault::NoAddress {
                host: "::1".into(),
                kind: kind.into()
            }
        ))
    };
    let grid: [(&str, [Result<&str, String>; 3]); 6] = [
        (
            "http",
            [
                Ok("CONNECT localhost:80 HTTP/1.1"),
                Ok("CONNECT 127.0.0.1:80 HTTP/1.1"),
                Ok("CONNECT [::1]:80 HTTP/1.1"),
            ],
        ),
        (
            "https",
            [
                Ok("CONNECT localhost:80 HTTP/1.1"),
                Ok("CONNECT 127.0.0.1:80 HTTP/1.1"),
                Ok("CONNECT [::1]:80 HTTP/1.1"),
            ],
        ),
        (
            "socks4",
            [
                Ok("[4, 1] :80 127.0.0.1"),
                Ok("[4, 1] :80 127.0.0.1"),
                no_address("SOCKS4"),
            ],
        ),
        (
            "socks4a",
            [
                Ok("[4, 1] :80 0.0.0.1 localhost"),
                Ok("[4, 1] :80 127.0.0.1"),
                no_address("SOCKS4A"),
            ],
        ),
        ("socks5", [Ok("local"), Ok(V5_V4), Ok(V5_V6)]),
        (
            "socks5h",
            [
                Ok("[5, 1, 0] [5, 1, 0] ATYP 3 localhost :80"),
                Ok(V5_V4),
                Ok(V5_V6),
            ],
        ),
    ];
    for (scheme, wanted) in grid {
        for (host, want) in ["localhost", "127.0.0.1", "[::1]"].into_iter().zip(wanted) {
            let got = asked(scheme, host).await.map_err(|err| match err {
                Error::Proxy(fault) => fault.to_string(),
                other => panic!("{scheme} {host}: {other}"),
            });
            match want {
                // socks5:// resolves localhost here: either loopback.
                Ok("local") => assert!(
                    matches!(got.as_deref(), Ok(V5_V4 | V5_V6)),
                    "{scheme} {host}: {got:?}"
                ),
                want => assert_eq!(
                    got.as_deref().map_err(String::as_str),
                    want.as_deref().map_err(String::as_str),
                    "{scheme} {host}"
                ),
            }
        }
    }
}
