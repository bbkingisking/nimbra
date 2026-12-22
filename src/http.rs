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

    /// A server on this machine that answers anything in plain HTTP. What it was sent
    /// first (its first 4 bytes), once the request is over.
    fn plain_server() -> (u16, std::thread::JoinHandle<Vec<u8>>) {
        use std::io::Write as _;
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a port");
        let port = listener.local_addr().expect("its port").port();
        let server = std::thread::spawn(move || {
            let (mut socket, _) = listener.accept().expect("a connection");
            // A request that never comes fails the test rather than hang it.
            socket
                .set_read_timeout(Some(std::time::Duration::from_secs(10)))
                .expect("a read timeout");
            // The whole request is read before the answer: closing a connection with some
            // of it unread makes Windows reset it, and the reset could reach the client
            // before the answer did. A TLS handshake (a record of type 22) has no end of
            // headers, and is answered as it comes.
            let mut sent = Vec::new();
            let mut chunk = [0u8; 1024];
            while sent.first() != Some(&0x16) && !sent.windows(4).any(|end| end == b"\r\n\r\n") {
                let read = socket.read(&mut chunk).expect("a request");
                if read == 0 {
                    break;
                }
                sent.extend_from_slice(&chunk[..read]);
            }
            let _ = socket.write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 2\r\n\r\nok");
            let _ = socket.shutdown(std::net::Shutdown::Write);
            sent.truncate(4);
            sent
        });
        (port, server)
    }

    fn quick_agent() -> ureq::Agent {
        agent(
            settings()
                .timeout_global(Some(std::time::Duration::from_secs(10)))
                .build(),
        )
    }

    #[test]
    fn an_https_request_never_goes_out_in_plain_text() {
        let (port, server) = plain_server();
        let asked = quick_agent()
            .get(&format!("https://127.0.0.1:{port}/"))
            .call();
        // A TLS handshake (a record of type 22) went first, and a plain answer is no
        // answer to it.
        assert_eq!(server.join().expect("the server")[0], 0x16);
        assert!(asked.is_err());
    }

    #[test]
    fn a_plain_http_request_is_sent_as_it_is() {
        let (port, server) = plain_server();
        let mut answer = quick_agent()
            .get(&format!("http://127.0.0.1:{port}/"))
            .call()
            .expect("an answer");
        assert_eq!(answer.body_mut().read_to_string().expect("its body"), "ok");
        assert_eq!(server.join().expect("the server"), b"GET ");
    }
}
