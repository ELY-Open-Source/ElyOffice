//! Web requests through the mail tunnel, so faults read alike.

use std::{
    fmt,
    io::{self, Read as _, Write as _},
    net::TcpStream,
    sync::Arc,
};

use ureq::{
    Agent,
    config::Config,
    http::Uri,
    unversioned::{
        resolver::{DefaultResolver, ResolvedSocketAddrs, Resolver},
        transport::{
            Buffers, ConnectionDetails, Connector, LazyBuffers, NextTimeout, RustlsConnector, TcpConnector,
            Transport,
        },
    },
};

use super::Route;
use crate::{Error, Result, Stage};

/// An agent whose proxy, per request, is the engine's tunnel.
pub(crate) fn agent(config: Config) -> Result<Agent> {
    Ok(match super::current()? {
        None => config.into(),
        Some(route) => {
            let route = Arc::new(route);
            let tunneled = ().chain(Tunneled(route.clone())).chain(TcpConnector::default()).chain(RustlsConnector::default());
            Agent::with_parts(config, tunneled, Unresolved(route))
        }
    })
}

/// The tunnel's own fault, or ureq's words.
pub(crate) fn fault(err: ureq::Error) -> std::result::Result<Error, ureq::Error> {
    match err {
        ureq::Error::Other(other) => other.downcast::<Error>().map(|ours| *ours).map_err(ureq::Error::Other),
        other => Err(other),
    }
}

struct Tunneled(Arc<Route>);

impl fmt::Debug for Tunneled {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Tunneled({})", self.0.address)
    }
}

impl Connector<()> for Tunneled {
    type Out = Tunnel;

    fn connect(&self, details: &ConnectionDetails, _: Option<()>) -> std::result::Result<Option<Tunnel>, ureq::Error> {
        let uri = details.uri;
        // A bypassed host goes straight, as TcpConnector opens it.
        if self.0.proxy.is_no_proxy(uri) {
            return Ok(None);
        }
        let host = uri.host().ok_or(ureq::Error::HostNotFound)?;
        let port = uri.port_u16().unwrap_or(if uri.scheme_str() == Some("http") { 80 } else { 443 });
        let stream = opened(&self.0, host, port).map_err(|err| ureq::Error::Other(Box::new(err)))?;
        let buffers = LazyBuffers::new(details.config.input_buffer_size(), details.config.output_buffer_size());
        Ok(Some(Tunnel { stream, buffers }))
    }
}

/// A tunneled socket, one request long.
#[derive(Debug)]
pub(crate) struct Tunnel {
    stream: TcpStream,
    buffers: LazyBuffers,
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

    fn transmit_output(&mut self, amount: usize, timeout: NextTimeout) -> std::result::Result<(), ureq::Error> {
        self.stream.set_write_timeout(timeout.not_zero().map(|after| *after))?;
        self.stream.write_all(&self.buffers.output()[..amount]).map_err(|err| timed(err, timeout))
    }

    fn await_input(&mut self, timeout: NextTimeout) -> std::result::Result<bool, ureq::Error> {
        self.stream.set_read_timeout(timeout.not_zero().map(|after| *after))?;
        let amount = self.stream.read(self.buffers.input_append_buf()).map_err(|err| timed(err, timeout))?;
        self.buffers.input_appended(amount);
        Ok(amount > 0)
    }

    /// Never pooled: each request tunnels anew.
    fn is_open(&mut self) -> bool {
        false
    }
}

/// The tunnel on its own runtime; ureq blocks.
fn opened(route: &Route, host: &str, port: u16) -> Result<TcpStream> {
    std::thread::scope(|scope| {
        scope
            .spawn(|| {
                let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().map_err(Error::Connect)?;
                let stream = runtime.block_on(crate::net::within(Stage::ConnectingThroughProxy, super::tunnel(route, host, port)))??;
                let stream = stream.into_std().map_err(Error::Connect)?;
                stream.set_nonblocking(false).map_err(Error::Connect)?;
                Ok(stream)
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
    fn resolve(&self, uri: &Uri, config: &Config, timeout: NextTimeout) -> std::result::Result<ResolvedSocketAddrs, ureq::Error> {
        match self.0.proxy.is_no_proxy(uri) {
            true => DefaultResolver::default().resolve(uri, config, timeout),
            false => Ok(self.empty()),
        }
    }
}
