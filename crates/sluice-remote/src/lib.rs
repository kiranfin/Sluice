//! Remote access of Sluice.
//!
//! The app talks to [`Connector`] and [`RemoteFs`] and never learns how a protocol works.
//! SFTP is the first one; its connection checks the host key before anything secret is sent.

mod error;
mod files;
mod fs;
mod ops;
mod plan;
mod sftp;
mod shell;
pub mod ssh;
mod transfer;
mod wire;

#[cfg(test)]
mod tests;

pub use error::RemoteError;
pub use fs::{Connector, Pending, RemoteFs};
pub use plan::{Folder, Plan, PlannedFile, Skip, plan_download, plan_upload};
pub use sftp::SftpConnector;
pub use shell::{Shell, ShellInput, ShellOutput, ShellPeer, ShellRequest};
pub use transfer::{Control, Job, Phase, Receipt, Replace};

pub use russh_sftp;
