//! Passwords and passphrases, kept by Windows and nowhere else.

use keyring::v1::{Entry, Error};
use secrecy::{ExposeSecret as _, SecretString};
use sluice_core::ServerId;

/// Name under which Sluice files its entries in the Credential Manager.
const SERVICE: &str = "Sluice";

/// Why a secret could not be read or written. Never contains the secret.
#[derive(Debug, thiserror::Error)]
#[error("credential manager: {0}")]
pub struct SecretError(String);

/// One secret per server: its password, or the passphrase of its key file.
pub trait SecretStore: Send + Sync {
    /// The saved secret, if there is one.
    ///
    /// # Errors
    ///
    /// Fails if the store cannot be reached.
    fn get(&self, id: &ServerId) -> Result<Option<SecretString>, SecretError>;

    /// Saves or replaces the secret.
    ///
    /// # Errors
    ///
    /// Fails if the store refuses it.
    fn set(&self, id: &ServerId, secret: &SecretString) -> Result<(), SecretError>;

    /// Forgets the secret; succeeds if there was none.
    ///
    /// # Errors
    ///
    /// Fails if the store cannot be reached.
    fn delete(&self, id: &ServerId) -> Result<(), SecretError>;
}

/// The Windows Credential Manager.
pub struct WindowsSecrets;

fn entry(id: &ServerId) -> Result<Entry, SecretError> {
    Entry::new(SERVICE, &id.0).map_err(describe)
}

/// Only the message: some variants carry the stored bytes in their debug output.
fn describe(error: impl std::fmt::Display) -> SecretError {
    SecretError(error.to_string())
}

impl SecretStore for WindowsSecrets {
    fn get(&self, id: &ServerId) -> Result<Option<SecretString>, SecretError> {
        match entry(id)?.get_password() {
            Ok(secret) => Ok(Some(SecretString::from(secret))),
            Err(Error::NoEntry) => Ok(None),
            Err(error) => Err(describe(error)),
        }
    }

    fn set(&self, id: &ServerId, secret: &SecretString) -> Result<(), SecretError> {
        entry(id)?
            .set_password(secret.expose_secret())
            .map_err(describe)
    }

    fn delete(&self, id: &ServerId) -> Result<(), SecretError> {
        match entry(id)?.delete_credential() {
            Ok(()) | Err(Error::NoEntry) => Ok(()),
            Err(error) => Err(describe(error)),
        }
    }
}
