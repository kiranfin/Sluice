//! Addresses and throwaway credentials of the Docker test servers, shared by the
//! integration tests and risk tests. They must match `compose.yaml`.

// Every user of this file needs a different part of it.
#![allow(dead_code)]

pub const HOST: &str = "127.0.0.1";
pub const SSH_PORT: u16 = 2222;
pub const CODES_PORT: u16 = 2223;
/// The server whose programs are the ones of `BusyBox`.
pub const BUSYBOX_PORT: u16 = 2224;
pub const VSFTPD_PORT: u16 = 2121;
pub const PROFTPD_PORT: u16 = 2122;
pub const PUREFTPD_PORT: u16 = 2123;
pub const USER: &str = "sluice";
pub const PASSWORD: &str = "sluice-test-password-7f3a";
/// The account of the `openssh` server that may not forward connections.
pub const CLOSED_USER: &str = "sluice-closed";
/// The account of the `openssh` server that transfers files and runs no commands.
pub const FILES_USER: &str = "sluice-files";
/// The account of the `openssh` server that may use `sudo` with its password.
pub const SUDO_USER: &str = "sluice-sudo";
/// The same with `sudo-rs` in place of `sudo`.
pub const SUDO_RS_USER: &str = "sluice-rs";
/// The account of the `openssh` server whose `sudo` asks for no password.
pub const FREE_SUDO_USER: &str = "sluice-free";
/// The server behind `openssh`, by the name it has there.
pub const INNER_HOST: &str = "inner";
/// The account of the `codes` server that logs in with a key and a code.
pub const KEY_USER: &str = "sluice-key";
/// Where the one-time codes of the `codes` server come from, in base32.
pub const TOTP_SECRET: &str = "SLUICETESTSECRET234567AAAA";
