//! Keys that an SSH agent holds, as a profile names them. Nothing here is secret: the key
//! itself never leaves the agent.

use serde::{Deserialize, Serialize};

/// Characters of a fingerprint that are shown at its start and its end.
const SHOWN: usize = 4;

/// One key of an agent, as a profile remembers it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentKey {
    /// `SHA256:…`, which tells the key from all others.
    pub fingerprint: String,
    /// What the agent calls it, so that it can still be named while it is not there.
    pub comment: String,
}

impl AgentKey {
    /// The start and the end of the fingerprint, enough to tell keys apart by eye.
    #[must_use]
    pub fn short_fingerprint(&self) -> String {
        let (kind, digest) = match self.fingerprint.split_once(':') {
            Some((kind, digest)) => (format!("{kind}:"), digest),
            None => (String::new(), self.fingerprint.as_str()),
        };
        let length = digest.chars().count();
        if length <= 2 * SHOWN {
            return self.fingerprint.clone();
        }
        let start: String = digest.chars().take(SHOWN).collect();
        let end: String = digest.chars().skip(length - SHOWN).collect();
        format!("{kind}{start}…{end}")
    }
}

/// The kind of a key as people call it, for the name SSH gives it.
#[must_use]
pub fn key_kind(algorithm: &str) -> &str {
    match algorithm {
        "ssh-ed25519" => "ED25519",
        "sk-ssh-ed25519@openssh.com" => "ED25519-SK",
        "ssh-rsa" => "RSA",
        "ssh-dss" => "DSA",
        "sk-ecdsa-sha2-nistp256@openssh.com" => "ECDSA-SK",
        other if other.starts_with("ecdsa-sha2-") => "ECDSA",
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fingerprint_is_shortened_at_both_ends() {
        let short = |fingerprint: &str| {
            let key = AgentKey {
                fingerprint: fingerprint.into(),
                comment: String::new(),
            };
            key.short_fingerprint()
        };
        assert_eq!(short("SHA256:8Qw0abcdefp3Ks"), "SHA256:8Qw0…p3Ks");
        assert_eq!(short("SHA256:short"), "SHA256:short");
        assert_eq!(short("abcdefghijkl"), "abcd…ijkl");
    }

    #[test]
    fn kinds_have_their_usual_names() {
        assert_eq!(key_kind("ssh-ed25519"), "ED25519");
        assert_eq!(key_kind("sk-ssh-ed25519@openssh.com"), "ED25519-SK");
        assert_eq!(key_kind("ecdsa-sha2-nistp521"), "ECDSA");
        assert_eq!(key_kind("ssh-future"), "ssh-future");
    }
}
