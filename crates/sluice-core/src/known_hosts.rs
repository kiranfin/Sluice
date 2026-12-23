//! What the user has trusted and what Windows vouched for. A key that changes, or a valid
//! certificate that is gone, blocks the connection.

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
    /// Something else than the server showed before.
    Changed(Previous),
}

/// How a server proved who it is before.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Previous {
    /// A key or certificate the user has trusted.
    Key(KnownHost),
    /// A certificate Windows trusts, seen since then in seconds since 1970.
    Certificate {
        /// When it was first seen.
        since: i64,
    },
}

/// All trusted keys and certified servers, by host and port. A server is in one of the two.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct KnownHosts {
    hosts: BTreeMap<String, KnownHost>,
    /// Since when a server has had a valid certificate.
    #[serde(default)]
    certified: BTreeMap<String, i64>,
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
            Some(known) if known.key.fingerprint == key.fingerprint => Trust::Trusted,
            Some(known) => Trust::Changed(Previous::Key(known.clone())),
            None => match self.certified.get(&address(host, port)) {
                Some(&since) if key.is_certificate() => {
                    Trust::Changed(Previous::Certificate { since })
                }
                _ => Trust::Unknown,
            },
        }
    }

    /// Remembers `key` for the server, replacing an older one.
    pub fn trust(&mut self, host: &str, port: u16, key: HostKey, now: i64) {
        let known = KnownHost { key, since: now };
        self.certified.remove(&address(host, port));
        self.hosts.insert(address(host, port), known);
    }

    /// Remembers that the server has a valid certificate. False if that was known.
    pub fn certify(&mut self, host: &str, port: u16, now: i64) -> bool {
        let address = address(host, port);
        let pinned = self.hosts.remove(&address).is_some();
        let new = !self.certified.contains_key(&address);
        self.certified.entry(address).or_insert(now);
        pinned || new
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
        let changed = Trust::Changed(Previous::Key(KnownHost {
            key: key("a"),
            since: 7,
        }));
        assert_eq!(hosts.check("web", 22, &key("b")), changed);
    }

    #[test]
    fn a_server_that_had_a_valid_certificate_may_not_just_show_another() {
        let certificate = HostKey {
            algorithm: HostKey::CERTIFICATE.into(),
            fingerprint: "AB".into(),
        };
        let mut hosts = KnownHosts::default();
        assert!(hosts.certify("web", 21, 7));
        assert!(!hosts.certify("web", 21, 9), "the first day stays");

        let lost = Trust::Changed(Previous::Certificate { since: 7 });
        assert_eq!(hosts.check("web", 21, &certificate), lost);
        hosts.trust("web", 21, certificate.clone(), 10);
        assert_eq!(hosts.check("web", 21, &certificate), Trust::Trusted);
        assert!(hosts.certify("web", 21, 11), "the pin goes");
        assert_eq!(hosts.get("web", 21), None);
    }

    #[test]
    fn a_file_of_an_earlier_version_still_loads() {
        let hosts: KnownHosts = serde_json::from_str(r#"{"hosts":{}}"#).unwrap();
        assert_eq!(hosts, KnownHosts::default());
    }

    #[test]
    fn the_port_is_part_of_the_server() {
        let mut hosts = KnownHosts::default();
        hosts.trust("web", 22, key("a"), 7);
        assert_eq!(hosts.check("web", 2222, &key("b")), Trust::Unknown);
    }
}
