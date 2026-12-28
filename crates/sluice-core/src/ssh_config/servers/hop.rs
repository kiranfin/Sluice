//! The jump hosts that `ProxyJump` names.

use super::{Builder, LeftOutReason, ServerId};

/// One server on the way: a name of the configuration or an address, maybe with its account.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Hop {
    pub(super) host: String,
    pub(super) user: Option<String>,
    pub(super) port: Option<String>,
}

impl Hop {
    pub(super) fn named(host: &str) -> Self {
        Self {
            host: host.to_owned(),
            user: None,
            port: None,
        }
    }

    /// `[user@]host[:port]`, also as `ssh://` address and with an IPv6 address in brackets.
    fn parse(text: &str) -> Self {
        let text = text.trim();
        let text = text.strip_prefix("ssh://").unwrap_or(text);
        let text = text.trim_end_matches('/');
        let (user, address) = match text.rsplit_once('@') {
            Some((user, address)) => (Some(user.to_owned()), address),
            None => (None, text),
        };
        let (host, port) = match address.strip_prefix('[').and_then(|a| a.split_once(']')) {
            Some((host, rest)) => (host, rest.strip_prefix(':')),
            // More than one colon is an IPv6 address without a port.
            None => match address.split_once(':') {
                Some((host, port)) if !port.contains(':') => (host, Some(port)),
                _ => (address, None),
            },
        };
        Self {
            host: host.to_owned(),
            user,
            port: port.map(str::to_owned),
        }
    }
}

impl Builder<'_> {
    /// The jump hosts of a `ProxyJump` value, linked to each other. Gives the last one, which
    /// the server itself goes through.
    pub(super) fn jumps(&mut self, list: &str) -> Result<ServerId, LeftOutReason> {
        let mut before = None;
        for text in list.split(',') {
            let hop = Hop::parse(text);
            let id = self
                .jump(&hop, before.as_ref())
                .map_err(|reason| match reason {
                    LeftOutReason::Circle => LeftOutReason::Circle,
                    _ => LeftOutReason::Jump(hop.host.clone()),
                })?;
            before = Some(id);
        }
        // `split` gives at least one part.
        before.ok_or(LeftOutReason::Circle)
    }

    /// The server for one jump host. It is the entry of that name where nothing differs, and
    /// a further server otherwise.
    fn jump(&mut self, hop: &Hop, before: Option<&ServerId>) -> Result<ServerId, LeftOutReason> {
        let entry = if self.names.contains(&hop.host) {
            if self.passing.contains(&hop.host) {
                return Err(LeftOutReason::Circle);
            }
            Some(self.entry(&hop.host)?)
        } else {
            None
        };
        let fits_entry = hop.user.is_none() && hop.port.is_none() && before.is_none();
        if let Some(entry) = entry.filter(|_| fits_entry) {
            return Ok(entry);
        }
        let profile = self.follow(hop, before)?;
        let known = self.import.servers.iter();
        let known = known.map(|server| &server.profile);
        match known.into_iter().find(|one| one.same_account(&profile)) {
            Some(one) => Ok(one.id.clone()),
            None => Ok(self.add(profile)),
        }
    }
}
