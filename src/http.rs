//! The app's own HTTPS requests (the update feed and its download, the launch count), on
//! ureq 3 with the engine's TLS settings (`nimbra_core::tls::https_config`: Mozilla's roots,
//! then the authorities the system trusts), as ureq 2 had them through `tls_config`. ureq's
//! own TLS would make its settings afresh, without the system's certificate check, so it is
//! not built in: `Https` wraps each connection in rustls with the engine's settings, through
//! ureq's `unversioned` transport API (Cargo.toml pins ureq to a minor version for it).
//!
//! The rest is ureq 2's defaults, which ureq 3 changed: no proxy taken from the environment,
//! at most 5 redirects, with no `Authorization` header carried along.

use std::fmt;
use std::io::Read as _;

use ureq::config::{ConfigBuilder, RedirectAuthHeaders};
use ureq::typestate::AgentScope;
use ureq::unversioned::resolver::DefaultResolver;
use ureq::unversioned::transport::{
    Buffers, ConnectionDetails, Connector, Either, LazyBuffers, NextTimeout, TcpConnector,
    Transport, TransportAdapter,
};

/// The settings every agent starts from: add timeouts, then `agent`.
pub fn settings() -> ConfigBuilder<AgentScope> {
    ureq::Agent::config_builder()
        .proxy(None)
        .max_redirects(5)
        .redirect_auth_headers(RedirectAuthHeaders::Never)
}

/// An agent with `config` (from `settings`), its HTTPS on the engine's TLS settings.
pub fn agent(config: ureq::config::Config) -> ureq::Agent {
    let connector = ().chain(TcpConnector::default()).chain(Https);
    ureq::Agent::with_parts(config, connector, DefaultResolver::default())
}

/// Wraps an https request's connection in TLS with the engine's settings.
#[derive(Debug)]
struct Https;

impl<In: Transport> Connector<In> for Https {
    type Out = Either<In, HttpsTransport>;

    fn connect(
        &self,
        details: &ConnectionDetails,
        chained: Option<In>,
    ) -> Result<Option<Self::Out>, ureq::Error> {
        let Some(transport) = chained else {
            return Ok(None);
        };
        if !details.needs_tls() || transport.is_tls() {
            return Ok(Some(Either::A(transport)));
        }
        let host = details.uri.host().ok_or(ureq::Error::HostNotFound)?;
        let host = host.trim_start_matches('[').trim_end_matches(']');
        let name = rustls::pki_types::ServerName::try_from(host.to_string())
            .map_err(|_| ureq::Error::BadUri(format!("{host} is not a host name")))?;
        let mut connection = rustls::ClientConnection::new(nimbra_core::tls::https_config(), name)
            .map_err(|e| ureq::Error::Other(Box::new(e)))?;
        let mut socket = TransportAdapter::new(transport.boxed(), details.current_time.clone());
        socket.set_timeout(left_of(details));
        while connection.is_handshaking() {
            connection
                .complete_io(&mut socket)
                .map_err(ureq::Error::from)?;
        }
        Ok(Some(Either::B(HttpsTransport {
            buffers: LazyBuffers::new(
                details.config.input_buffer_size(),
                details.config.output_buffer_size(),
            ),
            stream: rustls::StreamOwned::new(connection, socket),
        })))
    }
}

/// What is left of the connection's time limit once the TCP connection is made: the
/// handshake counts towards it.
fn left_of(details: &ConnectionDetails) -> NextTimeout {
    use ureq::unversioned::transport::time::{Duration as Left, Instant as At};
    let mut timeout = details.timeout;
    if let (Left::Exact(limit), At::Exact(then), At::Exact(now)) =
        (timeout.after, details.now, (details.current_time)())
    {
        timeout.after = Left::Exact(limit.saturating_sub(now.saturating_duration_since(then)));
    }
    timeout
}

struct HttpsTransport {
    buffers: LazyBuffers,
    stream: rustls::StreamOwned<rustls::ClientConnection, TransportAdapter>,
}

impl fmt::Debug for HttpsTransport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HttpsTransport").finish_non_exhaustive()
    }
}

impl Transport for HttpsTransport {
    fn buffers(&mut self) -> &mut dyn Buffers {
        &mut self.buffers
    }

    fn transmit_output(&mut self, amount: usize, timeout: NextTimeout) -> Result<(), ureq::Error> {
        use std::io::Write as _;
        self.stream.get_mut().set_timeout(timeout);
        self.stream.write_all(&self.buffers.output()[..amount])?;
        Ok(())
    }

    fn await_input(&mut self, timeout: NextTimeout) -> Result<bool, ureq::Error> {
        self.stream.get_mut().set_timeout(timeout);
        let read = self.stream.read(self.buffers.input_append_buf())?;
        self.buffers.input_appended(read);
        Ok(read > 0)
    }

    fn is_open(&mut self) -> bool {
        self.stream.get_mut().get_mut().is_open()
    }

    fn is_tls(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_agent_keeps_ureq_2s_defaults() {
        let config = settings().build();
        assert!(config.proxy().is_none());
        assert_eq!(config.max_redirects(), 5);
        assert!(matches!(
            config.redirect_auth_headers(),
            RedirectAuthHeaders::Never
        ));
        // Built without ureq's own TLS: the engine's is the only one.
        let _ = agent(config);
    }
}
