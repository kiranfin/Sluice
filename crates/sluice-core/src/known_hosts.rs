//! The host keys the user has trusted. A key that changes blocks the connection.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// The public key a server identifies itself with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostKey {
    /// For example `ssh-ed25519`.
    pub algorithm: String,
    /// SHA-256 fingerprint as OpenSSH writes it.
    pub fingerprint: String,
}

impl HostKey {
    /// The [`HostKey::algorithm`] of a TLS certificate, which the user judges like a key.
    pub const CERTIFICATE: &str = "x509";

    /// Whether this is the certificate of an FTPS server rather than an SSH key.
    #[must_use]
    pub fn is_certificate(&self) -> bool {
        self.algorithm == Self::CERTIFICATE
    }
}

/// A trusted key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KnownHost {
    /// The key.
    pub key: HostKey,
    /// When it was trusted, in seconds since 1970.
    pub since: i64,
}

/// What Sluice thinks of the key a server presents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Trust {
    /// Never seen: the user has to decide.
    Unknown,
    /// Exactly the trusted key.
    Trusted,
    /// Another key than the trusted one.
    Changed(KnownHost),
}

/// All trusted keys, by host and port.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct KnownHosts {
    hosts: BTreeMap<String, KnownHost>,
}

fn address(host: &str, port: u16) -> String {
    format!("[{}]:{port}", host.to_lowercase())
}

impl KnownHosts {
    /// The trusted key of a server, if there is one.
    #[must_use]
    pub fn get(&self, host: &str, port: u16) -> Option<&KnownHost> {
        self.hosts.get(&address(host, port))
    }

    /// Compares the presented key with the trusted one.
    #[must_use]
    pub fn check(&self, host: &str, port: u16, key: &HostKey) -> Trust {
        match self.get(host, port) {
            None => Trust::Unknown,
            Some(known) if known.key.fingerprint == key.fingerprint => Trust::Trusted,
            Some(known) => Trust::Changed(known.clone()),
        }
    }

    /// Remembers `key` for the server, replacing an older one.
    pub fn trust(&mut self, host: &str, port: u16, key: HostKey, now: i64) {
        let known = KnownHost { key, since: now };
        self.hosts.insert(address(host, port), known);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(fingerprint: &str) -> HostKey {
        HostKey {
            algorithm: "ssh-ed25519".into(),
            fingerprint: fingerprint.into(),
        }
    }

    #[test]
    fn a_new_server_is_unknown_and_a_trusted_one_passes() {
        let mut hosts = KnownHosts::default();
        assert_eq!(hosts.check("web", 22, &key("a")), Trust::Unknown);
        hosts.trust("Web", 22, key("a"), 7);
        assert_eq!(hosts.check("web", 22, &key("a")), Trust::Trusted);
    }

    #[test]
    fn another_key_is_reported_with_the_old_one() {
        let mut hosts = KnownHosts::default();
        hosts.trust("web", 22, key("a"), 7);
        let changed = Trust::Changed(KnownHost {
            key: key("a"),
            since: 7,
        });
        assert_eq!(hosts.check("web", 22, &key("b")), changed);
    }

    #[test]
    fn the_port_is_part_of_the_server() {
        let mut hosts = KnownHosts::default();
        hosts.trust("web", 22, key("a"), 7);
        assert_eq!(hosts.check("web", 2222, &key("b")), Trust::Unknown);
    }
}
