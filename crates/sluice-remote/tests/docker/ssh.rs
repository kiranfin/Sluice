//! Integration tests against the Docker OpenSSH server.
//!
//! Start it with `docker compose -f tests/servers/compose.yaml up -d`, then run
//! `cargo nextest run --workspace --run-ignored all`.

use crate::test_server;
use std::path::PathBuf;
use std::sync::Arc;

use secrecy::SecretString;
use sluice_core::{EntryKind, HostKey, Protocol, RemotePath};
use sluice_remote::ssh::Credential;
use sluice_remote::{
    Connector, Identity, NetworkConnector, Questions, RemoteError, RemoteFs, Target,
};

fn target() -> Target {
    Target {
        protocol: Protocol::Sftp,
        host: test_server::HOST.into(),
        port: test_server::SSH_PORT,
        user: test_server::USER.into(),
        via: None,
    }
}

fn password(value: &str) -> Credential {
    Credential::Password(SecretString::from(value.to_owned()))
}

/// The login key that `tests/servers/README.md` creates.
fn key_file() -> Credential {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/servers/generated/id_ed25519");
    Credential::KeyFile {
        path,
        passphrase: None,
    }
}

fn connector() -> NetworkConnector {
    NetworkConnector::new().expect("network threads")
}

async fn host_key(connector: &NetworkConnector) -> Identity {
    connector
        .identify(target(), None)
        .await
        .expect("test server is running")
}

async fn connect(connector: &NetworkConnector, credential: Credential) -> Arc<dyn RemoteFs> {
    let key = host_key(connector).await;
    connector
        .connect(target(), key, credential, Questions::nobody())
        .await
        .expect("login")
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn lists_the_home_folder_after_a_password_login() {
    let connector = connector();
    let files = connect(&connector, password(test_server::PASSWORD)).await;

    let home = files.home().await.expect("home folder");

    assert_eq!(
        home,
        RemotePath::parse(&format!("/home/{}", test_server::USER))
    );
    files.list(home).await.expect("listing");
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn a_key_file_logs_in() {
    let connector = connector();
    let files = connect(&connector, key_file()).await;

    let entries = files.list(RemotePath::root()).await.expect("listing");

    let home = entries.iter().find(|entry| entry.name == "home");
    assert_eq!(home.map(|entry| entry.kind), Some(EntryKind::Folder));
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn a_missing_folder_is_reported_as_such() {
    let connector = connector();
    let files = connect(&connector, password(test_server::PASSWORD)).await;

    let result = files.list(RemotePath::parse("/no/such/folder")).await;

    assert!(matches!(result, Err(RemoteError::NotFound)));
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn a_server_with_several_keys_shows_the_kind_that_is_known() {
    let connector = connector();
    for algorithm in ["ssh-rsa", "ecdsa-sha2-nistp256", "ssh-ed25519"] {
        let known = HostKey {
            algorithm: algorithm.into(),
            fingerprint: "SHA256:from-earlier".into(),
        };

        let shown = connector.identify(target(), Some(known)).await;

        let Ok(Identity::Key(key)) = shown else {
            panic!("{shown:?}");
        };
        assert_eq!(key.algorithm, algorithm);
        let trusted = Identity::Key(key);
        connector
            .connect(
                target(),
                trusted,
                password(test_server::PASSWORD),
                Questions::nobody(),
            )
            .await
            .expect("login with that key");
    }
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn a_changed_host_key_blocks_the_login() {
    let other = Identity::Key(HostKey {
        algorithm: "ssh-ed25519".into(),
        fingerprint: "SHA256:another-key".into(),
    });
    // A wrong password as well: had it been sent, the error would be `AuthRejected`.
    let result = connector()
        .connect(target(), other, password("wrong"), Questions::nobody())
        .await;

    assert!(matches!(result, Err(RemoteError::HostKeyChanged { .. })));
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn a_wrong_password_is_rejected() {
    let connector = connector();
    let key = host_key(&connector).await;

    let result = connector
        .connect(target(), key, password("wrong"), Questions::nobody())
        .await;

    assert!(matches!(result, Err(RemoteError::AuthRejected)));
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn an_unused_port_is_unreachable() {
    let unused = Target {
        port: 1,
        ..target()
    };

    let result = connector().identify(unused, None).await;

    assert!(matches!(result, Err(RemoteError::Unreachable(_))));
}
