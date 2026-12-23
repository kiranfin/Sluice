//! Which certificate counts: one that Windows trusts for the name, or the one the user has
//! accepted before. Everything else ends the handshake before anything secret is sent.

use std::sync::{Arc, OnceLock};

use ::aws_lc_rs::digest::{SHA256, digest};
use rustls::client::WebPkiServerVerifier;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::{CryptoProvider, aws_lc_rs, verify_tls12_signature, verify_tls13_signature};
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{ClientConfig, DigitallySignedStruct, RootCertStore, SignatureScheme, version::TLS12};
use suppaftp::tokio::AsyncRustlsConnector;
use tokio_rustls::TlsConnector;

use crate::RemoteError;

/// What the server has to present.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Expect {
    /// Any certificate; only used to read it.
    Anyone,
    /// One that the system trusts for this name.
    Certified,
    /// The certificate with this fingerprint.
    Pinned(String),
}

/// The certificate a server presented first.
#[derive(Debug)]
pub(super) struct Presented {
    pub(super) fingerprint: String,
    /// Whether the system trusts it for this name.
    pub(super) certified: bool,
}

pub(super) type Seen = Arc<OnceLock<Presented>>;

/// The root certificates of the system, read when first needed.
#[derive(Clone, Default)]
pub(crate) struct Roots(Arc<OnceLock<Option<Arc<WebPkiServerVerifier>>>>);

impl Roots {
    fn verifier(&self) -> Option<Arc<WebPkiServerVerifier>> {
        self.0.get_or_init(system_verifier).clone()
    }
}

fn provider() -> Arc<CryptoProvider> {
    Arc::new(aws_lc_rs::default_provider())
}

fn verifier_of(certificates: Vec<CertificateDer<'static>>) -> Option<Arc<WebPkiServerVerifier>> {
    let mut roots = RootCertStore::empty();
    roots.add_parsable_certificates(certificates);
    WebPkiServerVerifier::builder_with_provider(Arc::new(roots), provider())
        .build()
        .inspect_err(|error| tracing::warn!(%error, "no root certificate can be used"))
        .ok()
}

fn system_verifier() -> Option<Arc<WebPkiServerVerifier>> {
    let loaded = rustls_native_certs::load_native_certs();
    for error in &loaded.errors {
        tracing::warn!(%error, "a root certificate cannot be read");
    }
    verifier_of(loaded.certs)
}

/// SHA-256 of the certificate as Windows and `openssl` write it.
fn fingerprint(certificate: &CertificateDer<'_>) -> String {
    let hash = digest(&SHA256, certificate.as_ref());
    let bytes: Vec<String> = hash
        .as_ref()
        .iter()
        .map(|byte| format!("{byte:02X}"))
        .collect();
    bytes.join(":")
}

/// A TLS setup of its own. Each control connection needs one, because its data connections
/// have to resume exactly its session.
pub(super) fn connector(
    expect: Expect,
    roots: &Roots,
    seen: &Seen,
) -> Result<AsyncRustlsConnector, RemoteError> {
    let judge = Judge {
        expect,
        system: roots.verifier(),
        provider: provider(),
        seen: Arc::clone(seen),
    };
    let config = ClientConfig::builder_with_provider(provider())
        .with_protocol_versions(&[&TLS12])
        .map_err(|error| RemoteError::Protocol(error.to_string()))?
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(judge))
        .with_no_client_auth();
    Ok(TlsConnector::from(Arc::new(config)).into())
}

#[derive(Debug)]
struct Judge {
    expect: Expect,
    system: Option<Arc<WebPkiServerVerifier>>,
    provider: Arc<CryptoProvider>,
    seen: Seen,
}

impl ServerCertVerifier for Judge {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        server_name: &ServerName<'_>,
        ocsp_response: &[u8],
        now: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        let fingerprint = fingerprint(end_entity);
        let system = self.system.as_ref().map(|system| {
            system.verify_server_cert(end_entity, intermediates, server_name, ocsp_response, now)
        });
        let certified = matches!(system, Some(Ok(_)));
        let accepted = match &self.expect {
            Expect::Anyone => true,
            Expect::Certified => certified,
            Expect::Pinned(pinned) => *pinned == fingerprint,
        };
        // Only the first handshake decides what is reported.
        let _ = self.seen.set(Presented {
            fingerprint,
            certified,
        });
        if accepted {
            Ok(ServerCertVerified::assertion())
        } else {
            Err(rustls::Error::General(
                "the certificate is not trusted".into(),
            ))
        }
    }

    // The signatures prove that the server holds the key of the certificate, so they are
    // checked whatever is expected.
    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        let algorithms = &self.provider.signature_verification_algorithms;
        verify_tls12_signature(message, cert, dss, algorithms)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        let algorithms = &self.provider.signature_verification_algorithms;
        verify_tls13_signature(message, cert, dss, algorithms)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.provider
            .signature_verification_algorithms
            .supported_schemes()
    }
}

#[cfg(test)]
mod tests {
    use rustls::pki_types::pem::PemObject as _;

    use super::*;

    /// A throwaway self signed certificate for `localhost`; it protects nothing.
    const CERTIFICATE: &str = include_str!("test-certificate.pem");

    fn certificate() -> CertificateDer<'static> {
        CertificateDer::from_pem_slice(CERTIFICATE.as_bytes()).unwrap()
    }

    /// Whether the handshake would go on, and what would be noted.
    fn judge(expect: Expect, roots: Vec<CertificateDer<'static>>, name: &str) -> (bool, bool) {
        let seen = Seen::default();
        let judge = Judge {
            expect,
            system: verifier_of(roots),
            provider: provider(),
            seen: Arc::clone(&seen),
        };
        let name = ServerName::try_from(name.to_owned()).unwrap();
        let verdict = judge.verify_server_cert(&certificate(), &[], &name, &[], UnixTime::now());
        (verdict.is_ok(), seen.get().unwrap().certified)
    }

    #[test]
    fn a_trusted_certificate_counts_only_for_its_name() {
        let trusted = || vec![certificate()];
        assert_eq!(
            judge(Expect::Certified, trusted(), "localhost"),
            (true, true)
        );
        assert_eq!(
            judge(Expect::Certified, trusted(), "other.test"),
            (false, false)
        );
    }

    #[test]
    fn an_unknown_certificate_passes_only_when_pinned() {
        let pinned = Expect::Pinned(fingerprint(&certificate()));
        let other = Expect::Pinned("00:11".into());

        assert_eq!(judge(pinned, Vec::new(), "localhost"), (true, false));
        assert_eq!(judge(other, Vec::new(), "localhost"), (false, false));
        assert_eq!(
            judge(Expect::Certified, Vec::new(), "localhost"),
            (false, false)
        );
    }

    #[test]
    fn the_fingerprint_reads_like_the_one_of_openssl() {
        let print = fingerprint(&certificate());
        assert_eq!(print.len(), 32 * 3 - 1);
        assert!(print.chars().all(|c| c == ':' || c.is_ascii_hexdigit()));
    }
}
