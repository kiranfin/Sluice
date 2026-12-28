//! Whether a file is the one that was signed for this Sluice: an Ed25519 signature over the
//! checksums, and the SHA-256 of the installer that they name.

use std::{fs::File, io, path::Path};

use aws_lc_rs::{
    digest::{Context, SHA256},
    signature::{ED25519, UnparsedPublicKey},
};
use rustls::pki_types::{SubjectPublicKeyInfoDer, pem::PemObject as _};

use super::UpdateError;

/// The key that a release has to be signed with. A key that could not be read accepts
/// nothing.
#[derive(Debug, Clone)]
pub struct PublicKey(Option<SubjectPublicKeyInfoDer<'static>>);

impl PublicKey {
    /// Reads the key as `openssl pkey -pubout` writes it.
    #[must_use]
    pub fn from_pem(pem: &str) -> Self {
        let key = SubjectPublicKeyInfoDer::from_pem_slice(pem.as_bytes());
        Self(
            key.inspect_err(|error| tracing::warn!(%error, "the update key cannot be read"))
                .ok(),
        )
    }

    /// Checks that `signature` belongs to `message`.
    ///
    /// # Errors
    ///
    /// Fails for any other signature, and for a key that could not be read.
    pub(super) fn verify(&self, message: &[u8], signature: &[u8]) -> Result<(), UpdateError> {
        let key = self.0.as_ref().ok_or(UpdateError::Signature)?;
        UnparsedPublicKey::new(&ED25519, key.as_ref())
            .verify(message, signature)
            .map_err(|_| UpdateError::Signature)
    }
}

/// Whether the file at `path` has this SHA-256.
pub(super) fn has_hash(path: &Path, expected: &[u8; 32]) -> Result<(), UpdateError> {
    let mut hash = Context::new(&SHA256);
    io::copy(&mut File::open(path)?, &mut Hashing(&mut hash))?;
    if hash.finish().as_ref() == expected {
        Ok(())
    } else {
        Err(UpdateError::Checksum)
    }
}

/// Lets `io::copy` feed a hash.
struct Hashing<'a>(&'a mut Context);

impl io::Write for Hashing<'_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.update(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
