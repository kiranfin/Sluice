//! Logging in with a private key file.

use std::{fs, path::Path, sync::Arc};

use russh::client::Handle;
use russh::keys::{PrivateKey, PrivateKeyWithHashAlg, decode_secret_key};
use secrecy::{ExposeSecret, SecretString};

use super::{Step, lost};
use crate::{RemoteError, ssh::host_key::HostKeyCheck};

/// Shows the server the key.
pub(super) async fn offer(
    handle: &mut Handle<HostKeyCheck>,
    user: &str,
    key: PrivateKey,
) -> Result<Step, RemoteError> {
    let hash = handle
        .best_supported_rsa_hash()
        .await
        .map_err(lost)?
        .flatten();
    let key = PrivateKeyWithHashAlg::new(Arc::new(key), hash);
    let result = handle.authenticate_publickey(user, key).await;
    Ok(result.map_err(lost)?.into())
}

/// Reads an OpenSSH, PEM or `PuTTY` key file.
pub(super) fn load(
    path: &Path,
    passphrase: Option<&SecretString>,
) -> Result<PrivateKey, RemoteError> {
    let text = fs::read_to_string(path)
        .map(SecretString::from)
        .map_err(|error| RemoteError::KeyUnreadable(error.to_string()))?;
    let given = passphrase.map(ExposeSecret::expose_secret);
    decode_secret_key(text.expose_secret(), given).map_err(|error| {
        match (is_encrypted(text.expose_secret()), passphrase) {
            (true, None) => RemoteError::PassphraseRequired,
            (true, Some(_)) => RemoteError::PassphraseRejected,
            (false, _) => RemoteError::KeyUnreadable(error.to_string()),
        }
    })
}

/// Whether the key file says that it is protected by a passphrase.
fn is_encrypted(text: &str) -> bool {
    if text.starts_with("PuTTY-User-Key-File-") {
        return text
            .lines()
            .any(|line| line.starts_with("Encryption:") && !line.ends_with("none"));
    }
    if text.contains("BEGIN OPENSSH PRIVATE KEY") {
        // The format hides it in binary data, the parser knows.
        return PrivateKey::from_openssh(text).is_ok_and(|key| key.is_encrypted());
    }
    text.contains("ENCRYPTED")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognises_protected_putty_and_pem_keys() {
        let putty = "PuTTY-User-Key-File-3: ssh-ed25519\nEncryption: aes256-cbc\n";
        assert!(is_encrypted(putty));
        assert!(!is_encrypted(
            "PuTTY-User-Key-File-3: ssh-ed25519\nEncryption: none\n"
        ));
        assert!(is_encrypted("-----BEGIN ENCRYPTED PRIVATE KEY-----"));
        assert!(!is_encrypted("-----BEGIN PRIVATE KEY-----"));
    }

    #[test]
    fn a_missing_key_file_is_unreadable() {
        let result = load(Path::new("no-such-key"), None);
        assert!(matches!(result, Err(RemoteError::KeyUnreadable(_))));
    }
}
