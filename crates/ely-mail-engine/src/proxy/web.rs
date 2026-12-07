//! Web requests through the mail tunnel, so faults read alike.

use std::{
    fmt,
    io::{self, Read, Write},
    net::TcpStream,
    sync::Arc,
};

use ureq::{
    Agent,
    config::{Config, ConfigBuilder},
    http::Uri,
    typestate::AgentScope,
    unversioned::{
        resolver::{DefaultResolver, ResolvedSocketAddrs, Resolver},
        transport::{
            Buffers, ConnectionDetails, Connector, LazyBuffers, NextTimeout, RustlsConnector,
            TcpConnector, Transport,
        },
    },
};

use rustls::{ClientConnection, StreamOwned};
use tokio_rustls::TlsConnector;

use super::{Link, Route};
use crate::{Error, Result, Stage};

/// An agent whose proxy, per request, is the engine's tunnel.
pub(crate) fn agent(config: ConfigBuilder<AgentScope>) -> Result<Agent> {
    // Only the engine picks the proxy, never ureq.
    let config = config.proxy(None).build();
    Ok(match super::current()? {
        None => config.into(),
        Some(route) => through(config, route, crate::net::system_tls()?),
    })
}

/// An https:// proxy is checked by `tls`.
fn through(config: Config, route: Route, tls: TlsConnector) -> Agent {
    let route = Arc::new(route);
    let tunneled =
        ().chain(Tunneled(route.clone(), tls))
            .chain(TcpConnector::default())
            .chain(RustlsConnector::default());
    Agent::with_parts(config, tunneled, Unresolved(route))
}

/// The tunnel's own fault, or ureq's words.
pub(crate) fn fault(err: ureq::Error) -> std::result::Result<Error, ureq::Error> {
    match err {
        ureq::Error::Other(other) => other
            .downcast::<Error>()
            .map(|ours| *ours)
            .map_err(ureq::Error::Other),
        other => Err(other),
    }
}

struct Tunneled(Arc<Route>, TlsConnector);

impl fmt::Debug for Tunneled {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Tunneled({})", self.0.address)
    }
}

impl Connector<()> for Tunneled {
    type Out = Tunnel;

    fn connect(
        &self,
        details: &ConnectionDetails,
        _: Option<()>,
    ) -> std::result::Result<Option<Tunnel>, ureq::Error> {
        let uri = details.uri;
        // A bypassed host goes straight, as TcpConnector opens it.
        if self.0.proxy.is_no_proxy(uri) {
            return Ok(None);
        }
        let host = uri.host().ok_or(ureq::Error::HostNotFound)?;
        let port = uri
            .port_u16()
            .unwrap_or(if uri.scheme_str() == Some("http") {
                80
            } else {
                443
            });
        let stream = opened(&self.0, host, port, &self.1)
            .map_err(|err| ureq::Error::Other(Box::new(err)))?;
        let buffers = LazyBuffers::new(
            details.config.input_buffer_size(),
            details.config.output_buffer_size(),
        );
        Ok(Some(Tunnel { stream, buffers }))
    }
}

/// A tunneled socket, one request long.
#[derive(Debug)]
pub(crate) struct Tunnel {
    stream: Wire,
    buffers: LazyBuffers,
}

/// The tunnel, blocking; TLS stays for an https:// proxy.
#[derive(Debug)]
enum Wire {
    Plain(TcpStream),
    Secured(Box<StreamOwned<ClientConnection, TcpStream>>),
}

impl Wire {
    fn socket(&self) -> &TcpStream {
        match self {
            Wire::Plain(stream) => stream,
            Wire::Secured(stream) => &stream.sock,
        }
    }
}

impl Read for Wire {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        match self {
            Wire::Plain(stream) => stream.read(buf),
            Wire::Secured(stream) => stream.read(buf),
        }
    }
}

impl Write for Wire {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        match self {
            Wire::Plain(stream) => stream.write(buf),
            Wire::Secured(stream) => stream.write(buf),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        match self {
            Wire::Plain(stream) => stream.flush(),
            Wire::Secured(stream) => stream.flush(),
        }
    }
}

/// A socket timeout as ureq's own timeout.
fn timed(err: io::Error, timeout: NextTimeout) -> ureq::Error {
    match err.kind() {
        io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock => ureq::Error::Timeout(timeout.reason),
        _ => ureq::Error::Io(err),
    }
}

impl Transport for Tunnel {
    fn buffers(&mut self) -> &mut dyn Buffers {
        &mut self.buffers
    }

    fn transmit_output(
        &mut self,
        amount: usize,
        timeout: NextTimeout,
    ) -> std::result::Result<(), ureq::Error> {
        self.stream
            .socket()
            .set_write_timeout(timeout.not_zero().map(|after| *after))?;
        self.stream
            .write_all(&self.buffers.output()[..amount])
            .map_err(|err| timed(err, timeout))?;
        self.stream.flush().map_err(|err| timed(err, timeout))
    }

    fn await_input(&mut self, timeout: NextTimeout) -> std::result::Result<bool, ureq::Error> {
        self.stream
            .socket()
            .set_read_timeout(timeout.not_zero().map(|after| *after))?;
        let amount = self
            .stream
            .read(self.buffers.input_append_buf())
            .map_err(|err| timed(err, timeout))?;
        self.buffers.input_appended(amount);
        Ok(amount > 0)
    }

    /// Never pooled: each request tunnels anew.
    fn is_open(&mut self) -> bool {
        false
    }
}

/// The tunnel on its own runtime; ureq blocks.
fn opened(route: &Route, host: &str, port: u16, tls: &TlsConnector) -> Result<Wire> {
    std::thread::scope(|scope| {
        scope
            .spawn(|| {
                let runtime = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .map_err(Error::Connect)?;
                let link = runtime.block_on(crate::net::within(
                    Stage::ConnectingThroughProxy,
                    super::tunnel(route, host, port, tls),
                ))??;
                let blocking = |tcp: tokio::net::TcpStream| -> Result<TcpStream> {
                    let tcp = tcp.into_std().map_err(Error::Connect)?;
                    tcp.set_nonblocking(false).map_err(Error::Connect)?;
                    Ok(tcp)
                };
                Ok(match link {
                    Link::Plain(tcp) => Wire::Plain(blocking(tcp)?),
                    Link::Secured(tls) => {
                        let (tcp, session) = tls.into_inner();
                        Wire::Secured(Box::new(StreamOwned::new(session, blocking(tcp)?)))
                    }
                })
            })
            .join()
            .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
    })
}

/// The proxy resolves the host; bypassed hosts resolve here.
struct Unresolved(Arc<Route>);

impl fmt::Debug for Unresolved {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Unresolved({})", self.0.address)
    }
}

impl Resolver for Unresolved {
    fn resolve(
        &self,
        uri: &Uri,
        config: &Config,
        timeout: NextTimeout,
    ) -> std::result::Result<ResolvedSocketAddrs, ureq::Error> {
        match self.0.proxy.is_no_proxy(uri) {
            true => DefaultResolver::default().resolve(uri, config, timeout),
            false => Ok(self.empty()),
        }
    }
}

#[cfg(test)]
mod tests;
