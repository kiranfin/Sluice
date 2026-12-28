//! What the user has trusted and what Windows vouched for. A key that changes, or a valid
//! certificate that is gone, blocks the connection.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::ServerProfile;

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

/// All trusted keys and certified servers, by address. A server is in one of the two.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct KnownHosts {
    hosts: BTreeMap<String, KnownHost>,
    /// Since when a server has had a valid certificate.
    #[serde(default)]
    certified: BTreeMap<String, i64>,
}

/// Where a server is, as keys are remembered for it: host and port, and behind jump hosts
/// theirs too, because the same address means another machine from somewhere else.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostAddress(String);

impl HostAddress {
    /// A server that is reached directly.
    #[must_use]
    pub fn new(host: &str, port: u16) -> Self {
        Self(format!("[{}]:{port}", host.to_lowercase()))
    }

    /// The server `host` and `port` as seen from this one, its jump host.
    #[must_use]
    pub fn beyond(&self, host: &str, port: u16) -> Self {
        Self(format!("{} via {}", Self::new(host, port).0, self.0))
    }

    /// The last server of a route, which starts at the first jump host. `None` for an empty
    /// one.
    #[must_use]
    pub fn of<'a>(way: impl IntoIterator<Item = &'a ServerProfile>) -> Option<Self> {
        way.into_iter().fold(None, |before, server| {
            let (host, port) = (server.host.as_str(), server.port);
            let direct = || Self::new(host, port);
            Some(before.map_or_else(direct, |jump: Self| jump.beyond(host, port)))
        })
    }
}

impl KnownHosts {
    /// The trusted key of a server, if there is one.
    #[must_use]
    pub fn get(&self, at: &HostAddress) -> Option<&KnownHost> {
        self.hosts.get(&at.0)
    }

    /// Compares the presented key with the trusted one.
    #[must_use]
    pub fn check(&self, at: &HostAddress, key: &HostKey) -> Trust {
        match self.get(at) {
            Some(known) if known.key.fingerprint == key.fingerprint => Trust::Trusted,
            Some(known) => Trust::Changed(Previous::Key(known.clone())),
            None => match self.certified.get(&at.0) {
                Some(&since) if key.is_certificate() => {
                    Trust::Changed(Previous::Certificate { since })
                }
                _ => Trust::Unknown,
            },
        }
    }

    /// Remembers `key` for the server, replacing an older one.
    pub fn trust(&mut self, at: &HostAddress, key: HostKey, now: i64) {
        let known = KnownHost { key, since: now };
        self.certified.remove(&at.0);
        self.hosts.insert(at.0.clone(), known);
    }

    /// Remembers that the server has a valid certificate. False if that was known.
    pub fn certify(&mut self, at: &HostAddress, now: i64) -> bool {
        let pinned = self.hosts.remove(&at.0).is_some();
        let new = !self.certified.contains_key(&at.0);
        self.certified.entry(at.0.clone()).or_insert(now);
        pinned || new
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::tests::profile;

    fn at(host: &str, port: u16) -> HostAddress {
        HostAddress::new(host, port)
    }

    fn key(fingerprint: &str) -> HostKey {
        HostKey {
            algorithm: "ssh-ed25519".into(),
            fingerprint: fingerprint.into(),
        }
    }

    #[test]
    fn a_new_server_is_unknown_and_a_trusted_one_passes() {
        let mut hosts = KnownHosts::default();
        assert_eq!(hosts.check(&at("web", 22), &key("a")), Trust::Unknown);
        hosts.trust(&at("Web", 22), key("a"), 7);
        assert_eq!(hosts.check(&at("web", 22), &key("a")), Trust::Trusted);
    }

    #[test]
    fn another_key_is_reported_with_the_old_one() {
        let mut hosts = KnownHosts::default();
        hosts.trust(&at("web", 22), key("a"), 7);
        let changed = Trust::Changed(Previous::Key(KnownHost {
            key: key("a"),
            since: 7,
        }));
        assert_eq!(hosts.check(&at("web", 22), &key("b")), changed);
    }

    #[test]
    fn a_server_that_had_a_valid_certificate_may_not_just_show_another() {
        let certificate = HostKey {
            algorithm: HostKey::CERTIFICATE.into(),
            fingerprint: "AB".into(),
        };
        let mut hosts = KnownHosts::default();
        assert!(hosts.certify(&at("web", 21), 7));
        assert!(!hosts.certify(&at("web", 21), 9), "the first day stays");

        let lost = Trust::Changed(Previous::Certificate { since: 7 });
        assert_eq!(hosts.check(&at("web", 21), &certificate), lost);
        hosts.trust(&at("web", 21), certificate.clone(), 10);
        assert_eq!(hosts.check(&at("web", 21), &certificate), Trust::Trusted);
        assert!(hosts.certify(&at("web", 21), 11), "the pin goes");
        assert_eq!(hosts.get(&at("web", 21)), None);
    }

    #[test]
    fn a_file_of_an_earlier_version_still_loads() {
        let hosts: KnownHosts = serde_json::from_str(r#"{"hosts":{}}"#).unwrap();
        assert_eq!(hosts, KnownHosts::default());
    }

    #[test]
    fn the_port_is_part_of_the_server() {
        let mut hosts = KnownHosts::default();
        hosts.trust(&at("web", 22), key("a"), 7);
        assert_eq!(hosts.check(&at("web", 2222), &key("b")), Trust::Unknown);
    }

    #[test]
    fn the_same_address_behind_a_jump_host_is_another_server() {
        let door = at("door.test", 22);
        let behind = door.beyond("localhost", 22);
        let mut hosts = KnownHosts::default();
        hosts.trust(&at("localhost", 22), key("a"), 7);

        assert_eq!(hosts.check(&behind, &key("a")), Trust::Unknown);
        hosts.trust(&behind, key("b"), 8);

        assert_eq!(hosts.check(&behind, &key("b")), Trust::Trusted);
        assert_eq!(hosts.check(&at("localhost", 22), &key("a")), Trust::Trusted);
        let other = at("other.test", 22).beyond("localhost", 22);
        assert_eq!(hosts.check(&other, &key("b")), Trust::Unknown);
    }

    #[test]
    fn a_route_gives_the_address_of_its_end() {
        let mut door = profile("Door.test");
        door.port = 2222;
        let db = profile("localhost");

        let end = HostAddress::of([&door, &db]);

        assert_eq!(end, Some(at("door.test", 2222).beyond("localhost", 22)));
        assert_eq!(HostAddress::of([&db]), Some(at("localhost", 22)));
        assert_eq!(HostAddress::of([]), None);
    }
}
