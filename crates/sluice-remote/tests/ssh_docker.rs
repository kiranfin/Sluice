//! Integration tests against the Docker OpenSSH server.
//!
//! Start it with `docker compose -f tests/servers/compose.yaml up -d`, then run
//! `cargo nextest run --workspace --run-ignored all`.

#![allow(clippy::expect_used, reason = "a failing helper fails the test")]

#[path = "../../../tests/servers/test_server.rs"]
mod test_server;

use secrecy::SecretString;
use sluice_remote::ssh::{Connection, Credential, Error, Target, probe_fingerprint};

fn target() -> Target {
    Target {
        host: test_server::HOST.into(),
        port: test_server::SSH_PORT,
        user: test_server::USER.into(),
    }
}

fn password(value: &str) -> Credential {
    Credential::Password(SecretString::from(value.to_owned()))
}

async fn fingerprint() -> String {
    probe_fingerprint(test_server::HOST, test_server::SSH_PORT)
        .await
        .expect("test server is running")
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn lists_the_home_folder_over_sftp() {
    let connection = Connection::open(
        &target(),
        &fingerprint().await,
        &password(test_server::PASSWORD),
    )
    .await
    .expect("login");
    let sftp = connection.sftp().await.expect("sftp subsystem");

    let home = sftp.canonicalize(".").await.expect("home folder");

    assert_eq!(home, format!("/home/{}", test_server::USER));
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn a_changed_host_key_blocks_the_login() {
    // A wrong password as well: had it been sent, the error would be `AuthRejected`.
    let result = Connection::open(&target(), "SHA256:another-key", &password("wrong")).await;

    assert!(matches!(result, Err(Error::HostKeyMismatch { .. })));
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn a_wrong_password_is_rejected() {
    let result = Connection::open(&target(), &fingerprint().await, &password("wrong")).await;

    assert!(matches!(result, Err(Error::AuthRejected)));
}
