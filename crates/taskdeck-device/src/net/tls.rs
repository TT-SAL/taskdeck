//! The device's one TLS configuration (device.md §10.1, DEV-NET-002): rustls
//! with the ring provider, TLS 1.2 and 1.3, and either the platform verifier
//! (`TrustRoots::Platform`) or rustls' WebPKI verifier over the roots of
//! `webpki-roots` (`TrustRoots::Bundled`, `bridge.md` §12.6). HTTPS (through
//! the `ureq` connector below) and the socket (`socket.rs`) use the same
//! `ClientConfig`, so both verify alike. Only `test-trust` adds an anchor
//! (`TrustRoots::Extra`, §11.1 item 2). On Android no platform verifier is
//! built in or called: every run verifies with the bundled roots
//! (`bridge.md` §12.6).

use std::io::{Read, Write};
use std::sync::Arc;

use rustls::{ClientConfig, ClientConnection, RootCertStore, StreamOwned};
use ureq::unversioned::transport::{
    Buffers, ConnectionDetails, Connector, Either, LazyBuffers, NextTimeout, Transport, TransportAdapter,
};

use crate::TrustRoots;

/// Which verifier a configuration holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Platform,
    Bundled,
    #[cfg(feature = "test-trust")]
    Extra,
}

/// The configuration of one run (one `open`).
pub(crate) struct Tls {
    pub(crate) config: Arc<ClientConfig>,
    pub(crate) kind: Kind,
    /// The number of trust anchors of a bundled store (for its test).
    #[allow(dead_code)]
    pub(crate) anchors: usize,
}

impl std::fmt::Debug for Tls {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Tls").field("kind", &self.kind).finish_non_exhaustive()
    }
}

/// Whether this build carries the platform verifier: every target but
/// Android (`bridge.md` §12.6: no unsourced code in the phone's TLS path).
pub(crate) const PLATFORM_VERIFIER: bool = cfg!(not(target_os = "android"));

/// The verifier a requested trust becomes in a build that has the platform
/// verifier or not: `Platform` is `Bundled` where there is none, so a
/// `platform` request from a shell cannot reach code that is not there.
pub(crate) fn resolve(trust: &TrustRoots, platform_verifier: bool) -> Kind {
    match trust {
        TrustRoots::Platform if platform_verifier => Kind::Platform,
        TrustRoots::Platform | TrustRoots::Bundled => Kind::Bundled,
        #[cfg(feature = "test-trust")]
        TrustRoots::Extra(_) => Kind::Extra,
    }
}

/// The roots of `webpki-roots` 1.0.12 as a rustls store (DEV-NET-002).
pub(crate) fn bundled_store() -> RootCertStore {
    RootCertStore { roots: webpki_roots::TLS_SERVER_ROOTS.to_vec() }
}

impl Tls {
    /// Builds the configuration for `trust`; `None` when the platform
    /// verifier cannot be built (every relay request then fails as
    /// unreachable, §10.6 first row).
    pub(crate) fn new(trust: &TrustRoots) -> Option<Tls> {
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let builder = ClientConfig::builder_with_provider(provider.clone())
            .with_protocol_versions(&[&rustls::version::TLS13, &rustls::version::TLS12])
            .ok()?;
        let (config, kind, anchors) = match resolve(trust, PLATFORM_VERIFIER) {
            #[cfg(not(target_os = "android"))]
            Kind::Platform => {
                let v = rustls_platform_verifier::Verifier::new(provider).ok()?;
                (builder.dangerous().with_custom_certificate_verifier(Arc::new(v)).with_no_client_auth(), Kind::Platform, 0)
            }
            // `resolve` returns `Platform` only in a build that has the verifier.
            #[cfg(target_os = "android")]
            Kind::Platform => return None,
            Kind::Bundled => {
                let store = bundled_store();
                let n = store.roots.len();
                (builder.with_root_certificates(store).with_no_client_auth(), Kind::Bundled, n)
            }
            #[cfg(feature = "test-trust")]
            Kind::Extra => {
                // The test anchor is added to the platform verifier's roots;
                // Android has none (its test builds use the bundled roots).
                #[cfg(not(target_os = "android"))]
                {
                    let TrustRoots::Extra(pem) = trust else { return None };
                    use rustls::pki_types::CertificateDer;
                    use rustls::pki_types::pem::PemObject;
                    let anchor = CertificateDer::from_pem_slice(pem).ok()?;
                    let v = rustls_platform_verifier::Verifier::new_with_extra_roots([anchor], provider).ok()?;
                    (builder.dangerous().with_custom_certificate_verifier(Arc::new(v)).with_no_client_auth(), Kind::Extra, 1)
                }
                #[cfg(target_os = "android")]
                {
                    let TrustRoots::Extra(pem) = trust else { return None };
                    let _ = pem;
                    let store = bundled_store();
                    let n = store.roots.len();
                    (builder.with_root_certificates(store).with_no_client_auth(), Kind::Extra, n)
                }
            }
        };
        Some(Tls { config: Arc::new(config), kind, anchors })
    }
}

/// Without `test-trust` the trust roots are the platform's or the bundled
/// ones: this match fails to compile if a variant that could add an anchor
/// were reachable in such a build (DEV-NET-002).
#[cfg(not(feature = "test-trust"))]
#[allow(dead_code)]
fn no_extra_anchor(t: &TrustRoots) -> Kind {
    match t {
        TrustRoots::Platform => Kind::Platform,
        TrustRoots::Bundled => Kind::Bundled,
    }
}

/// The server name of a relay host (`host` or `host:port`, seal.md §5.4).
pub(crate) fn server_name(host: &str) -> Option<rustls::pki_types::ServerName<'static>> {
    let bare = match host.rsplit_once(':') {
        Some((h, p)) if !h.is_empty() && p.bytes().all(|b| b.is_ascii_digit()) => h,
        _ => host,
    };
    let bare = bare.trim_start_matches('[').trim_end_matches(']');
    rustls::pki_types::ServerName::try_from(bare.to_string()).ok()
}

/// The `ureq` connector that wraps a TCP transport in the device's own rustls
/// connection, so HTTPS verifies with the configuration of [`Tls`].
#[derive(Debug)]
pub(crate) struct Connect {
    pub(crate) config: Arc<ClientConfig>,
}

impl<In: Transport> Connector<In> for Connect {
    type Out = Either<In, TlsTransport>;

    fn connect(&self, details: &ConnectionDetails, chained: Option<In>) -> Result<Option<Self::Out>, ureq::Error> {
        let Some(transport) = chained else { return Ok(None) };
        if !details.needs_tls() || transport.is_tls() {
            return Ok(Some(Either::A(transport)));
        }
        let host = details.uri.authority().map(|a| a.as_str().to_string()).unwrap_or_default();
        let name = server_name(&host).ok_or(ureq::Error::Tls("invalid server name"))?;
        let mut conn = ClientConnection::new(self.config.clone(), name).map_err(|_| ureq::Error::Tls("tls setup"))?;
        let mut sock = TransportAdapter::new(transport.boxed(), details.current_time.clone());
        sock.set_timeout(details.timeout);
        while conn.is_handshaking() {
            // A refused certificate or handshake is rustls' `InvalidData`:
            // `Tls`, so that a fetcher can say so (device.md §13.1.2,
            // `device/ics_tls`); the relay client treats both alike.
            conn.complete_io(&mut sock).map_err(|e| match e.kind() {
                std::io::ErrorKind::InvalidData => ureq::Error::Tls("handshake"),
                _ => ureq::Error::Io(e),
            })?;
        }
        let buffers = LazyBuffers::new(details.config.input_buffer_size(), details.config.output_buffer_size());
        Ok(Some(Either::B(TlsTransport { buffers, stream: StreamOwned { conn, sock } })))
    }
}

/// An HTTPS transport over the device's rustls connection.
pub(crate) struct TlsTransport {
    buffers: LazyBuffers,
    stream: StreamOwned<ClientConnection, TransportAdapter>,
}

impl std::fmt::Debug for TlsTransport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TlsTransport").finish_non_exhaustive()
    }
}

impl Transport for TlsTransport {
    fn buffers(&mut self) -> &mut dyn Buffers {
        &mut self.buffers
    }

    fn transmit_output(&mut self, amount: usize, timeout: NextTimeout) -> Result<(), ureq::Error> {
        self.stream.get_mut().set_timeout(timeout);
        let output = &self.buffers.output()[..amount];
        self.stream.write_all(output)?;
        Ok(())
    }

    fn await_input(&mut self, timeout: NextTimeout) -> Result<bool, ureq::Error> {
        self.stream.get_mut().set_timeout(timeout);
        let input = self.buffers.input_append_buf();
        let amount = self.stream.read(input)?;
        self.buffers.input_appended(amount);
        Ok(amount > 0)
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

    /// DEV-NET-002, `bridge.md` §12.6: a run opened with `Bundled` verifies
    /// with exactly the roots of `webpki-roots`.
    #[test]
    fn bundled_roots_are_webpki_roots() {
        let t = Tls::new(&TrustRoots::Bundled).expect("the bundled configuration");
        assert_eq!(t.kind, Kind::Bundled);
        assert_eq!(t.anchors, webpki_roots::TLS_SERVER_ROOTS.len());
        assert!(t.anchors > 100, "the bundled store holds the WebPKI roots");
        let store = bundled_store();
        for (a, b) in store.roots.iter().zip(webpki_roots::TLS_SERVER_ROOTS.iter()) {
            assert_eq!(a.subject, b.subject);
        }
    }

    /// DEV-NET-002: `Platform` keeps the platform verifier where the build has
    /// one, and is the bundled roots where it has none (the Android build).
    #[test]
    fn platform_is_the_platform_verifier_only_where_it_exists() {
        assert_eq!(resolve(&TrustRoots::Platform, true), Kind::Platform);
        assert_eq!(resolve(&TrustRoots::Platform, false), Kind::Bundled);
        assert_eq!(resolve(&TrustRoots::Bundled, true), Kind::Bundled);
        assert_eq!(resolve(&TrustRoots::Bundled, false), Kind::Bundled);
        if let Some(t) = Tls::new(&TrustRoots::Platform) {
            assert_eq!(t.kind, if PLATFORM_VERIFIER { Kind::Platform } else { Kind::Bundled });
        }
    }

    #[test]
    fn server_names() {
        assert!(server_name("relay.example").is_some());
        assert!(server_name("relay.example:8443").is_some());
        assert!(server_name("127.0.0.1:8787").is_some());
        assert!(server_name("bad host").is_none());
    }
}
