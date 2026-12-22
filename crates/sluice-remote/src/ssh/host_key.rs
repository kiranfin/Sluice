//! Records the presented host key and lets only the expected one pass.

use std::sync::{Arc, OnceLock};

use russh::client;
use russh::keys::{HashAlg, PublicKeyOrCertificate};
use sluice_core::HostKey;

/// The key the server presented first, readable after a failed connection too.
pub(super) type Seen = Arc<OnceLock<HostKey>>;

pub(super) struct HostKeyCheck {
    expected: Option<String>,
    seen: Seen,
}

impl HostKeyCheck {
    /// Without `expected` any key passes; that is only used to read it.
    pub(super) fn new(expected: Option<&HostKey>, seen: &Seen) -> Self {
        Self {
            expected: expected.map(|key| key.fingerprint.clone()),
            seen: Arc::clone(seen),
        }
    }
}

impl client::Handler for HostKeyCheck {
    type Error = russh::Error;

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "the trait asks for a future"
    )]
    async fn check_server_key(
        &mut self,
        key: &PublicKeyOrCertificate,
    ) -> Result<bool, Self::Error> {
        let public = key.public_key();
        let presented = HostKey {
            algorithm: public.algorithm().as_str().to_owned(),
            fingerprint: public.fingerprint(HashAlg::Sha256).to_string(),
        };
        let trusted = self
            .expected
            .as_ref()
            .is_none_or(|expected| *expected == presented.fingerprint);
        // Only the first key exchange decides which key is reported.
        let _ = self.seen.set(presented);
        Ok(trusted)
    }
}
