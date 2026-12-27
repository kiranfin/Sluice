//! Tests against the Docker servers, built as one program to keep `target` small.

#![allow(clippy::expect_used, reason = "a failing helper fails the test")]

#[path = "../../../../tests/servers/test_server.rs"]
mod test_server;

mod account;
mod support;

mod archive;
mod codes;
mod commands;
mod compare;
mod ftp;
mod jump;
mod logs;
mod lost;
mod permissions;
mod relogin;
mod search;
mod secrets;
mod shell;
mod ssh;
mod sudo;
mod transfer;
mod versions;
