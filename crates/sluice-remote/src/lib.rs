//! Remote access of Sluice.
//!
//! The app talks to [`Connector`] and [`RemoteFs`] and never learns how a protocol works.
//! SFTP, FTPS and FTP are behind it. SFTP and FTPS check who the server is before anything
//! secret is sent.

mod archive;
mod browse;
mod chmod;
mod error;
mod execution;
mod files;
mod fs;
mod ftp;
mod gate;
mod network;
mod ops;
mod plan;
mod questions;
mod releases;
mod search;
mod sftp;
mod shell;
pub mod ssh;
mod target;
mod transfer;
mod wire;

#[cfg(test)]
mod tests;

pub use archive::{
    ArchiveEvent, ArchiveEvents, ArchiveFailure, ArchiveStop, Archiving, ArchivingPeer, Listed,
    PackJob, UnpackJob,
};
pub use chmod::{Inside, Miss, Missed, ModeJob, ModeReport, ModeRun};
pub use error::{DirectWrite, NoRoot, RemoteError};
pub use execution::{
    Execution, ExecutionEvent, ExecutionEvents, ExecutionPeer, Finish, Input, Stop, Stopper,
};
pub use fs::{Connector, Identity, Pending, RemoteFs};
pub use gate::{Gate, Passage, Stream};
pub use network::NetworkConnector;
pub use plan::{
    Comparison, Folder, Plan, PlannedFile, Scan, Skip, compare_tree, plan_download, plan_upload,
};
pub use questions::{Asked, Prompt, Question, Questions, Reply};
pub use releases::{
    Fetching, GitHubReleases, Progress, PublicKey, Releases, UpdateError, load_installer,
};
pub use search::{SearchEnd, SearchEvent, SearchReport, Searching};
pub use shell::{Shell, ShellInput, ShellOutput, ShellPeer, ShellRequest};
pub use target::Target;
pub use transfer::{Control, Job, Keep, Phase, Receipt, Replace, Unkept, Writing, is_temporary};

pub use russh_sftp;

#[cfg(test)]
#[path = "../../../tests/servers/test_server.rs"]
mod test_server;
