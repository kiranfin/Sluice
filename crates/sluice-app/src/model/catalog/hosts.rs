//! The trusted keys. They are read from the file for every question, so that what another
//! instance has trusted or replaced counts at once.

use gpui_kit::Context;
use sluice_core::{HostAddress, HostKey, KnownHosts, Trust};

use super::{Catalog, KNOWN_HOSTS};

impl Catalog {
    /// What to think of the key a server presents, or `None` if the trusted keys cannot be
    /// read and therefore nothing can be checked.
    #[must_use]
    pub fn check_key(&self, at: &HostAddress, key: &HostKey) -> Option<Trust> {
        Some(self.known_hosts()?.check(at, key))
    }

    /// The key trusted for a server, to ask for the same one again.
    #[must_use]
    pub fn known_key(&self, at: &HostAddress) -> Option<HostKey> {
        let hosts = self.known_hosts()?;
        hosts.get(at).map(|known| known.key.clone())
    }

    /// Remembers the key of a server.
    pub fn trust(&mut self, at: &HostAddress, key: HostKey, now: i64, cx: &mut Context<Self>) {
        self.update(KNOWN_HOSTS, |hosts: &mut KnownHosts| {
            hosts.trust(at, key, now);
        });
        cx.notify();
    }

    /// Remembers that a server has a certificate Windows trusts.
    pub fn certify(&mut self, at: &HostAddress, now: i64, cx: &mut Context<Self>) {
        self.update(KNOWN_HOSTS, |hosts: &mut KnownHosts| {
            hosts.certify(at, now);
        });
        cx.notify();
    }

    fn known_hosts(&self) -> Option<KnownHosts> {
        self.store
            .load(KNOWN_HOSTS)
            .inspect_err(|error| tracing::error!(%error, "loading failed"))
            .ok()
    }
}
