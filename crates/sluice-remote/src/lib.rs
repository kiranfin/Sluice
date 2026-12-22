//! Remote access of Sluice.
//!
//! So far this holds the SSH foundation: a connection that checks the host key before
//! anything secret is sent, with SFTP and terminal channels on top.

pub mod ssh;

pub use russh_sftp;
