//! Remote access of Sluice.
//!
//! The app talks to [`Connector`] and [`RemoteFs`] and never learns how a protocol works.
//! SFTP is the first one; its connection checks the host key before anything secret is sent.

mod error;
mod fs;
mod sftp;
pub mod ssh;

pub use error::RemoteError;
pub use fs::{Connector, Pending, RemoteFs};
pub use sftp::SftpConnector;

pub use russh_sftp;
