//! Where to connect.

use sluice_core::Protocol;

use crate::Gate;

/// A server and the account on it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    /// How files travel.
    pub protocol: Protocol,
    /// Host name or IP address.
    pub host: String,
    /// TCP port.
    pub port: u16,
    /// Login name.
    pub user: String,
    /// The jump host it is reached through, seen from which `host` and `port` are meant.
    pub via: Option<Gate>,
}
