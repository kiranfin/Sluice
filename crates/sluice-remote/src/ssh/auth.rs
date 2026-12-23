//! Proving who we are.

use std::{fs, path::Path, path::PathBuf, sync::Arc};

use russh::client::{Handle, KeyboardInteractiveAuthResponse};
use russh::keys::{PrivateKey, PrivateKeyWithHashAlg, decode_secret_key};
use russh::{MethodKind, MethodSet, client::AuthResult};
use secrecy::{ExposeSecret, SecretString};

use super::host_key::HostKeyCheck;
use crate::RemoteError;

/// How to prove who we are.
#[derive(Debug, Clone)]
pub enum Credential {
    /// A password.
    Password(SecretString),
    /// A private key file, optionally protected by a passphrase.
    KeyFile {
        /// Path of the key file. The key stays there, it is never copied.
        path: PathBuf,
        /// Passphrase of the key, if it has one.
        passphrase: Option<SecretString>,
    },
}

pub(super) async fn authenticate(
    handle: &mut Handle<HostKeyCheck>,
    user: &str,
    credential: &Credential,
) -> Result<(), RemoteError> {
    let accepted = match credential {
        Credential::Password(password) => by_password(handle, user, password).await?,
        Credential::KeyFile { path, passphrase } => {
            let key = load_key(path, passphrase.as_ref())?;
            let hash = handle
                .best_supported_rsa_hash()
                .await
                .map_err(lost)?
                .flatten();
            let key = PrivateKeyWithHashAlg::new(Arc::new(key), hash);
            handle
                .authenticate_publickey(user, key)
                .await
                .map_err(lost)?
                .success()
        }
    };
    if accepted {
        Ok(())
    } else {
        Err(RemoteError::AuthRejected)
    }
}

/// Password login, or keyboard-interactive for servers that only take that.
async fn by_password(
    handle: &mut Handle<HostKeyCheck>,
    user: &str,
    password: &SecretString,
) -> Result<bool, RemoteError> {
    let result = handle
        .authenticate_password(user, password.expose_secret())
        .await
        .map_err(lost)?;
    match result {
        AuthResult::Success => Ok(true),
        AuthResult::Failure {
            remaining_methods, ..
        } if keyboard_instead(&remaining_methods) => by_keyboard(handle, user, password).await,
        AuthResult::Failure { .. } => Ok(false),
    }
}

/// Whether the server wants the password typed in instead. Where it still takes passwords,
/// the password was wrong, and a second try would only count twice against a lock-out.
fn keyboard_instead(remaining: &MethodSet) -> bool {
    remaining.contains(&MethodKind::KeyboardInteractive)
        && !remaining.contains(&MethodKind::Password)
}

/// Answers a single hidden prompt with the password. Anything more, such as a one-time
/// code, needs the user and counts as refused.
async fn by_keyboard(
    handle: &mut Handle<HostKeyCheck>,
    user: &str,
    password: &SecretString,
) -> Result<bool, RemoteError> {
    let mut reply = handle
        .authenticate_keyboard_interactive_start(user, None::<String>)
        .await
        .map_err(lost)?;
    let mut answered = false;
    loop {
        let answers = match reply {
            KeyboardInteractiveAuthResponse::Success => return Ok(true),
            KeyboardInteractiveAuthResponse::Failure { .. } => return Ok(false),
            KeyboardInteractiveAuthResponse::InfoRequest { prompts, .. } => {
                match prompts.as_slice() {
                    [] => Vec::new(),
                    [prompt] if !prompt.echo && !answered => {
                        answered = true;
                        vec![password.expose_secret().to_owned()]
                    }
                    _ => return Ok(false),
                }
            }
        };
        reply = handle
            .authenticate_keyboard_interactive_respond(answers)
            .await
            .map_err(lost)?;
    }
}

/// Reads an OpenSSH, PEM or `PuTTY` key file.
fn load_key(path: &Path, passphrase: Option<&SecretString>) -> Result<PrivateKey, RemoteError> {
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

fn lost(error: impl std::fmt::Display) -> RemoteError {
    RemoteError::Protocol(error.to_string())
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
    fn a_wrong_password_is_one_attempt() {
        let both = [MethodKind::Password, MethodKind::KeyboardInteractive];
        assert!(!keyboard_instead(&MethodSet::from(&both[..])));
        let typed = [MethodKind::PublicKey, MethodKind::KeyboardInteractive];
        assert!(keyboard_instead(&MethodSet::from(&typed[..])));
    }

    #[test]
    fn a_missing_key_file_is_unreadable() {
        let result = load_key(Path::new("no-such-key"), None);
        assert!(matches!(result, Err(RemoteError::KeyUnreadable(_))));
    }
}
