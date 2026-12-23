//! Addresses and throwaway credentials of the Docker test servers, shared by the
//! integration tests and risk tests. They must match `compose.yaml`.

// Every user of this file needs a different part of it.
#![allow(dead_code)]

pub const HOST: &str = "127.0.0.1";
pub const SSH_PORT: u16 = 2222;
pub const VSFTPD_PORT: u16 = 2121;
pub const PROFTPD_PORT: u16 = 2122;
pub const PUREFTPD_PORT: u16 = 2123;
pub const USER: &str = "sluice";
pub const PASSWORD: &str = "sluice-test-password-7f3a";
