//! What uploads keep of the files they replace.

use sluice_core::{ServerId, Vault};
use sluice_remote::Keep;

use super::Catalog;

impl Catalog {
    /// The versions in the data folder.
    #[must_use]
    pub fn vault(&self) -> Vault {
        Vault::new(self.store.clone())
    }

    /// What an upload to `server` saves first, or `None` where nothing is kept.
    #[must_use]
    pub fn keeper(&self, server: &ServerId) -> Option<Keep> {
        let rules = self.settings.versions;
        let off = self.server(server).is_some_and(|server| server.no_versions);
        (rules.keep && !off).then(|| Keep {
            vault: self.vault(),
            server: server.clone(),
            rules,
        })
    }

    /// Whether replacing a server file of this size keeps it, for what the user is told.
    #[must_use]
    pub fn keeps(&self, server: &ServerId, size: u64) -> bool {
        let keeper = self.keeper(server);
        keeper.is_some_and(|keep| size <= keep.rules.largest())
    }
}
