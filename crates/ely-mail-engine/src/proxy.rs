//! The proxy the system names, for mail and web (#35).

#[cfg(any(windows, test))]
use std::io;
use std::net::IpAddr;

use base64::{Engine as _, engine::general_purpose::STANDARD};
use rustls::pki_types::ServerName;
use tokio::{
    io::{AsyncReadExt as _, AsyncWriteExt as _},
    net::TcpStream,
};
use tokio_rustls::{TlsConnector, client::TlsStream};
use ureq::{Proxy, ProxyProtocol, http::Uri};

use crate::{Error, ProxyFault, Result, Stage};

/// Proxy variables, read in curl's order.
const NAMED: [&str; 6] = [
    "ALL_PROXY",
    "all_proxy",
    "HTTPS_PROXY",
    "https_proxy",
    "HTTP_PROXY",
    "http_proxy",
];

/// The system's own settings never take loopback.
const LOOPBACK: [&str; 3] = ["localhost", "127.", "::1"];

/// A proxy as one setting names it.
struct Named {
    /// The variable or setting it came from.
    from: &'static str,
    address: String,
    /// Hosts that go straight.
    skips: Vec<String>,
    system: bool,
}

/// A proxy, its bypass list inside, and its login decoded.
pub(crate) struct Route {
    proxy: Proxy,
    login: Option<(String, String)>,
    /// The address without its login.
    address: String,
}

/// The proxy and its login; None when none is set.
fn current() -> Result<Option<Route>> {
    let named = match env()? {
        Some(named) => Some(named),
        None => system()?,
    };
    let Some(named) = named else {
        return Ok(None);
    };
    let route = build(&named)?;
    let proxy = &route.proxy;
    log::info!(
        "net: the {:?} proxy {}:{} from {}",
        proxy.protocol(),
        proxy.host(),
        proxy.port(),
        named.from
    );
    Ok(Some(route))
}

/// The proxy for `host`; None goes straight.
pub(crate) fn for_host(host: &str) -> Result<Option<Route>> {
    let Some(route) = current()? else {
        return Ok(None);
    };
    let proxy = &route.proxy;
    let uri: Uri = format!("http://{}/", authority(host, 1)).parse().map_err(
        |err: ureq::http::uri::InvalidUri| {
            Error::Proxy(ProxyFault::Host {
                host: host.into(),
                detail: err.to_string(),
            })
        },
    )?;
    if proxy.is_no_proxy(&uri) {
        log::info!("net: {host} is bypassed; straight");
        return Ok(None);
    }
    Ok(Some(route))
}

/// A system setting that failed to read.
#[cfg(any(windows, target_os = "macos", test))]
fn unread(from: &str, detail: impl std::fmt::Display) -> Error {
    Error::Proxy(ProxyFault::Unread {
        from: from.into(),
        detail: detail.to_string(),
    })
}

#[cfg(any(windows, target_os = "macos", test))]
fn no_proxy(from: &str) -> Error {
    Error::Proxy(ProxyFault::NoProxy { from: from.into() })
}

fn authority(host: &str, port: u16) -> String {
    match host.contains(':') && !host.starts_with('[') {
        true => format!("[{host}]:{port}"),
        false => format!("{host}:{port}"),
    }
}

/// The first variable set; one not text is an error.
fn variable(names: &[&'static str]) -> Result<Option<(&'static str, String)>> {
    for name in names {
        match std::env::var(name) {
            Ok(value) if !value.trim().is_empty() => return Ok(Some((name, value))),
            Ok(_) | Err(std::env::VarError::NotPresent) => {}
            Err(std::env::VarError::NotUnicode(_)) => {
                return Err(Error::Proxy(ProxyFault::NotText {
                    from: (*name).into(),
                }));
            }
        }
    }
    Ok(None)
}

fn env() -> Result<Option<Named>> {
    let Some((from, address)) = variable(&NAMED)? else {
        return Ok(None);
    };
    let skips = variable(&["NO_PROXY", "no_proxy"])?
        .map(|(_, list)| list)
        .unwrap_or_default();
    let skips = skips
        .split(',')
        .map(str::trim)
        .filter(|skip| !skip.is_empty())
        .map(str::to_owned)
        .collect();
    Ok(Some(Named {
        from,
        address,
        skips,
        system: false,
    }))
}

/// The address without its login, for errors.
fn shown(address: &str) -> String {
    let (scheme, rest) = address.split_once("://").unwrap_or(("", address));
    let host = rest.rsplit_once('@').map_or(rest, |(_, host)| host);
    match scheme {
        "" => host.to_owned(),
        _ => format!("{scheme}://{host}"),
    }
}

/// An explicit port must fit; ureq would take the default.
fn port_fits(address: &str) -> bool {
    let rest = address.split_once("://").map_or(address, |(_, rest)| rest);
    let rest = rest.split('/').next().unwrap_or_default();
    let host = rest.rsplit_once('@').map_or(rest, |(_, host)| host);
    let tail = host.rfind(']').map_or(host, |end| &host[end + 1..]);
    tail.rsplit_once(':')
        .is_none_or(|(_, port)| port.parse::<u16>().is_ok())
}

/// The login decoded once; a bad setting is an error.
fn build(named: &Named) -> Result<Route> {
    let (from, address) = (named.from.to_owned(), shown(&named.address));
    if !port_fits(&named.address) {
        return Err(Error::Proxy(ProxyFault::Port { from, address }));
    }
    let unparsed = |err: ureq::Error| {
        Error::Proxy(ProxyFault::Unparsed {
            from: from.clone(),
            address: address.clone(),
            detail: err.to_string(),
        })
    };
    let parsed = Proxy::new(&named.address).map_err(unparsed)?;
    let decoded = |text: &str| {
        percent_encoding::percent_decode_str(text)
            .decode_utf8()
            .map(|text| text.into_owned())
            .map_err(|_| {
                Error::Proxy(ProxyFault::Escaped {
                    from: from.clone(),
                    address: address.clone(),
                })
            })
    };
    let login = match parsed.username() {
        Some(user) => Some((
            decoded(user)?,
            decoded(parsed.password().unwrap_or_default())?,
        )),
        None => None,
    };
    let mut builder = Proxy::builder(parsed.protocol())
        .host(parsed.host())
        .port(parsed.port());
    if let Some(user) = parsed.username() {
        builder = builder.username(user);
    }
    if let Some(password) = parsed.password() {
        builder = builder.password(password);
    }
    let looped = if named.system { &LOOPBACK[..] } else { &[] };
    for skip in named
        .skips
        .iter()
        .map(String::as_str)
        .chain(looped.iter().copied())
    {
        // ureq matches the URI host, which brackets IPv6.
        builder = match skip.parse::<std::net::Ipv6Addr>() {
            Ok(_) => builder.no_proxy(&format!("[{skip}]")),
            Err(_) => builder.no_proxy(skip),
        };
    }
    let proxy = builder.build().map_err(unparsed)?;
    Ok(Route {
        proxy,
        login,
        address,
    })
}

#[cfg(windows)]
fn system() -> Result<Option<Named>> {
    use winreg::{RegKey, enums::HKEY_CURRENT_USER};
    let path = r"Software\Microsoft\Windows\CurrentVersion\Internet Settings";
    let key = match RegKey::predef(HKEY_CURRENT_USER).open_subkey(path) {
        Ok(key) => key,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(unread("Internet Settings", err)),
    };
    registry(Registry {
        enable: key.get_value("ProxyEnable"),
        server: key.get_value("ProxyServer"),
        skips: key.get_value("ProxyOverride"),
        pac: key.get_value("AutoConfigURL"),
    })
}

/// The Internet Settings values, as read.
#[cfg(any(windows, test))]
struct Registry {
    enable: io::Result<u32>,
    server: io::Result<String>,
    skips: io::Result<String>,
    pac: io::Result<String>,
}

/// Missing is unset; any other failure is an error.
#[cfg(any(windows, test))]
fn given<T>(name: &str, value: io::Result<T>) -> Result<Option<T>> {
    match value {
        Ok(value) => Ok(Some(value)),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(unread(name, err)),
    }
}

#[cfg(any(windows, test))]
fn registry(read: Registry) -> Result<Option<Named>> {
    let on = given("ProxyEnable", read.enable)? == Some(1);
    let pac = given("AutoConfigURL", read.pac)?;
    if !on {
        if pac.is_some() {
            log::warn!("net: the system proxy is a PAC file; not followed");
        }
        return Ok(None);
    }
    let server = given("ProxyServer", read.server)?.ok_or_else(|| no_proxy("ProxyServer"))?;
    let skips = given("ProxyOverride", read.skips)?.unwrap_or_default();
    windows(&server, &skips).map(Some)
}

/// One proxy, or one per scheme: secure web, web, SOCKS.
#[cfg(any(windows, test))]
fn windows(server: &str, skips: &str) -> Result<Named> {
    let address = match server.contains('=') {
        false => format!("http://{}", server.trim()),
        true => {
            let entry = |kind: &str| {
                server
                    .split(';')
                    .find_map(|part| part.trim().strip_prefix(kind))
            };
            let chosen = [("https=", "http"), ("http=", "http"), ("socks=", "socks5")]
                .into_iter()
                .find_map(|(kind, scheme)| Some(format!("{scheme}://{}", entry(kind)?)));
            chosen.ok_or_else(|| no_proxy("ProxyServer"))?
        }
    };
    // `<local>` is hosts without a dot; mail hosts have one.
    let skips = skips
        .split(';')
        .map(str::trim)
        .filter(|skip| !skip.is_empty() && *skip != "<local>")
        .map(str::to_owned)
        .collect();
    Ok(Named {
        from: "ProxyServer",
        address,
        skips,
        system: true,
    })
}

#[cfg(target_os = "macos")]
fn system() -> Result<Option<Named>> {
    let read = std::process::Command::new("/usr/sbin/scutil")
        .arg("--proxy")
        .output();
    match read {
        Ok(out) if out.status.success() => scutil(&String::from_utf8_lossy(&out.stdout)),
        Ok(out) => Err(unread("scutil", out.status)),
        Err(err) => Err(unread("scutil", err)),
    }
}

/// Linux sets proxies through the variables only.
#[cfg(not(any(windows, target_os = "macos")))]
fn system() -> Result<Option<Named>> {
    Ok(None)
}

/// The secure web proxy, else SOCKS, else the web proxy.
#[cfg(any(target_os = "macos", test))]
fn scutil(text: &str) -> Result<Option<Named>> {
    let lines: Vec<(&str, &str)> = text
        .lines()
        .filter_map(|line| line.trim().split_once(" : "))
        .collect();
    let value = |key: &str| {
        lines
            .iter()
            .find(|(name, _)| *name == key)
            .map(|(_, value)| *value)
    };
    let on = |key: &str| value(key) == Some("1");
    let chosen = [("HTTPS", "http"), ("SOCKS", "socks5"), ("HTTP", "http")]
        .into_iter()
        .find(|(prefix, _)| on(&format!("{prefix}Enable")));
    let Some((prefix, scheme)) = chosen else {
        if on("ProxyAutoConfigEnable") {
            log::warn!("net: the system proxy is a PAC file; not followed");
        }
        return Ok(None);
    };
    let host = value(&format!("{prefix}Proxy")).ok_or_else(|| no_proxy("scutil"))?;
    let port = value(&format!("{prefix}Port"))
        .and_then(|port| port.parse().ok())
        .ok_or_else(|| no_proxy("scutil"))?;
    let mut skips = Vec::new();
    let mut listing = false;
    for line in text.lines().map(str::trim) {
        match line {
            "ExceptionsList : <array> {" => listing = true,
            "}" => listing = false,
            _ if listing => skips.extend(line.split_once(" : ").map(|(_, skip)| skip.to_owned())),
            _ => {}
        }
    }
    let address = format!("{scheme}://{}", authority(host, port));
    Ok(Some(Named {
        from: "scutil",
        address,
        skips,
        system: true,
    }))
}

/// A stream to `host:port` through the route's proxy.
pub(crate) async fn tunnel(
    route: &Route,
    host: &str,
    port: u16,
    tls: &TlsConnector,
) -> Result<Link> {
    let proxy = &route.proxy;
    let tcp = TcpStream::connect((socket_host(proxy), proxy.port()))
        .await
        .map_err(Error::Connect)?;
    let mut stream = match proxy.protocol() {
        ProxyProtocol::Https => Link::Secured(Box::new(secured(tcp, proxy, tls).await?)),
        _ => Link::Plain(tcp),
    };
    let login = route
        .login
        .as_ref()
        .map(|(user, password)| (user.as_str(), password.as_str()));
    let to = Target::of(host);
    let opened = match proxy.protocol() {
        ProxyProtocol::Http | ProxyProtocol::Https => {
            connect(&mut stream, login, &to.shown(), port).await
        }
        ProxyProtocol::Socks4 => {
            let v4 = |ip: &IpAddr| ip.is_ipv4();
            let to = to.resolved(port, v4, "SOCKS4").await?;
            socks4(&mut stream, login, &to, port, "SOCKS4").await
        }
        ProxyProtocol::Socks4A => socks4(&mut stream, login, &to, port, "SOCKS4A").await,
        ProxyProtocol::Socks5 => {
            let to = to.resolved(port, |_| true, "SOCKS5").await?;
            socks5(&mut stream, login, &to, port).await
        }
        ProxyProtocol::Socks5h => socks5(&mut stream, login, &to, port).await,
        other => Err(Error::Proxy(ProxyFault::Unsupported(format!("{other:?}")))),
    };
    opened?;
    Ok(stream)
}

/// The server; an address never reaches a resolver.
#[derive(Debug, PartialEq)]
enum Target {
    Ip(IpAddr),
    Name(String),
}

impl Target {
    /// Brackets around an IPv6 literal are dropped.
    fn of(host: &str) -> Self {
        let bare = host
            .strip_prefix('[')
            .and_then(|inner| inner.strip_suffix(']'))
            .unwrap_or(host);
        match bare.parse() {
            Ok(ip) => Self::Ip(ip),
            Err(_) => Self::Name(host.to_owned()),
        }
    }

    fn shown(&self) -> String {
        match self {
            Self::Ip(ip) => ip.to_string(),
            Self::Name(name) => name.clone(),
        }
    }

    /// socks4:// and socks5:// resolve a name here, as ureq did.
    async fn resolved(
        self,
        port: u16,
        fits: impl Fn(&IpAddr) -> bool,
        kind: &'static str,
    ) -> Result<Self> {
        let found = match &self {
            Self::Ip(ip) => Some(*ip).filter(&fits),
            Self::Name(name) => {
                let all = tokio::net::lookup_host((name.as_str(), port))
                    .await
                    .map_err(Error::Connect)?;
                all.map(|address| address.ip()).find(&fits)
            }
        };
        found.map(Self::Ip).ok_or_else(|| self.unreachable(kind))
    }

    fn unreachable(&self, kind: &'static str) -> Error {
        Error::Proxy(ProxyFault::NoAddress {
            host: self.shown(),
            kind: kind.into(),
        })
    }
}

/// TLS to an https:// proxy, checked like the server.
async fn secured(
    tcp: TcpStream,
    proxy: &Proxy,
    tls: &TlsConnector,
) -> Result<TlsStream<TcpStream>> {
    let host = socket_host(proxy).to_owned();
    let name =
        ServerName::try_from(host.clone()).map_err(|err| Error::Tls(format!("{host}: {err}")))?;
    tls.connect(name, tcp)
        .await
        .map_err(|err| match crate::net::dropped(&err) {
            true => Error::Closed(Stage::ConnectingThroughProxy),
            false => Error::Tls(err.to_string()),
        })
}

/// Sockets take an IPv6 literal without brackets.
fn socket_host(proxy: &Proxy) -> &str {
    proxy.host().trim_start_matches('[').trim_end_matches(']')
}

/// HTTP CONNECT; byte by byte, leaving the server's bytes unread.
async fn connect(
    stream: &mut Link,
    login: Option<(&str, &str)>,
    host: &str,
    port: u16,
) -> Result<()> {
    let target = authority(host, port);
    let mut ask = format!("CONNECT {target} HTTP/1.1\r\nHost: {target}\r\n");
    if let Some((user, password)) = login {
        let pair = format!("{user}:{password}");
        ask.push_str(&format!(
            "Proxy-Authorization: Basic {}\r\n",
            STANDARD.encode(pair)
        ));
    }
    ask.push_str("\r\n");
    sent(stream, ask.as_bytes()).await?;
    let mut head = Vec::new();
    while !head.ends_with(b"\r\n\r\n") {
        if head.len() >= 8192 {
            return Err(Error::Proxy(ProxyFault::Garbled));
        }
        head.push(stream.read_u8().await.map_err(Error::Connect)?);
    }
    let text = String::from_utf8_lossy(&head);
    let status = text.lines().next().unwrap_or_default();
    match status.split(' ').nth(1) {
        Some("200") => Ok(()),
        code => {
            let again = matches!(code, Some("408" | "429"))
                || code.is_some_and(|c| c.len() == 3 && c.starts_with('5'));
            Err(Error::Proxy(ProxyFault::Refused {
                said: status.into(),
                again,
            }))
        }
    }
}

/// RFC 1928 and 1929; the proxy resolves a name.
async fn socks5(
    stream: &mut Link,
    login: Option<(&str, &str)>,
    to: &Target,
    port: u16,
) -> Result<()> {
    let methods: &[u8] = if login.is_some() { &[0, 2] } else { &[0] };
    sent(stream, &[&[5, methods.len() as u8], methods].concat()).await?;
    let mut chosen = [0u8; 2];
    stream
        .read_exact(&mut chosen)
        .await
        .map_err(Error::Connect)?;
    match (chosen, login) {
        ([5, 0], _) => {}
        ([5, 2], Some((user, password))) => {
            let (user, password) = (short(user)?, short(password)?);
            let ask = [
                &[1, user.len() as u8],
                user,
                &[password.len() as u8],
                password,
            ]
            .concat();
            sent(stream, &ask).await?;
            let mut answer = [0u8; 2];
            stream
                .read_exact(&mut answer)
                .await
                .map_err(Error::Connect)?;
            if answer[1] != 0 {
                return Err(Error::Proxy(ProxyFault::Password));
            }
        }
        _ => {
            return Err(Error::Proxy(ProxyFault::Refused {
                said: format!("SOCKS method {}", chosen[1]),
                again: false,
            }));
        }
    }
    let target = match to {
        Target::Ip(IpAddr::V4(ip)) => [&[1][..], &ip.octets()].concat(),
        Target::Ip(IpAddr::V6(ip)) => [&[4][..], &ip.octets()].concat(),
        Target::Name(name) => [&[3, short(name)?.len() as u8][..], short(name)?].concat(),
    };
    let ask = [&[5, 1, 0][..], &target, &port.to_be_bytes()].concat();
    sent(stream, &ask).await?;
    let mut reply = [0u8; 4];
    stream
        .read_exact(&mut reply)
        .await
        .map_err(Error::Connect)?;
    if reply[1] != 0 {
        // RFC 1928: failure, unreachable network or host, refused, TTL.
        let again = matches!(reply[1], 1 | 3 | 4 | 5 | 6);
        return Err(Error::Proxy(ProxyFault::Refused {
            said: format!("SOCKS {}", reply[1]),
            again,
        }));
    }
    let bound = match reply[3] {
        1 => 4,
        4 => 16,
        3 => stream.read_u8().await.map_err(Error::Connect)? as usize,
        _ => return Err(Error::Proxy(ProxyFault::Garbled)),
    };
    let mut rest = vec![0u8; bound + 2];
    stream.read_exact(&mut rest).await.map_err(Error::Connect)?;
    Ok(())
}

/// SOCKS4, or 4A for a name; no IPv6.
async fn socks4(
    stream: &mut Link,
    login: Option<(&str, &str)>,
    to: &Target,
    port: u16,
    kind: &'static str,
) -> Result<()> {
    let user = short(login.map_or("", |(user, _)| user))?;
    let (ip, name) = match to {
        Target::Ip(IpAddr::V4(ip)) => (ip.octets(), None),
        Target::Ip(IpAddr::V6(_)) => return Err(to.unreachable(kind)),
        Target::Name(name) => ([0, 0, 0, 1], Some(short(name)?)),
    };
    let mut ask = [&[4, 1][..], &port.to_be_bytes(), &ip, user, &[0]].concat();
    if let Some(name) = name {
        ask.extend_from_slice(name);
        ask.push(0);
    }
    sent(stream, &ask).await?;
    let mut reply = [0u8; 8];
    stream
        .read_exact(&mut reply)
        .await
        .map_err(Error::Connect)?;
    match reply[1] {
        0x5A => Ok(()),
        code => Err(Error::Proxy(ProxyFault::Refused {
            said: format!("SOCKS4 {code:#x}"),
            again: false,
        })),
    }
}

/// Writes and flushes: TLS holds bytes until flushed.
async fn sent(stream: &mut Link, bytes: &[u8]) -> Result<()> {
    stream.write_all(bytes).await.map_err(Error::Connect)?;
    stream.flush().await.map_err(Error::Connect)
}

/// SOCKS fields carry at most 255 bytes.
fn short(text: &str) -> Result<&[u8]> {
    match text.len() <= 255 {
        true => Ok(text.as_bytes()),
        false => Err(Error::Proxy(ProxyFault::TooLong)),
    }
}

mod link;
mod web;

pub(crate) use link::Link;

pub(crate) use web::{agent, fault};

#[cfg(test)]
mod tests;
