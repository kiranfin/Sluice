//! The shell against the Docker OpenSSH server.
//!
//! Start it with `docker compose -f tests/servers/compose.yaml up -d`, then run
//! `cargo nextest run --workspace --run-ignored all`.

#![allow(clippy::expect_used, reason = "a failing helper fails the test")]

#[path = "../../../tests/servers/test_server.rs"]
mod test_server;

use std::time::Duration;

use secrecy::SecretString;
use sluice_core::{Protocol, TerminalSize};
use sluice_remote::ssh::Credential;
use sluice_remote::{Connector, NetworkConnector, Shell, Target};
use tokio::time::timeout;

/// A shell of the test account, and the connector whose threads carry it.
async fn shell() -> (Shell, NetworkConnector) {
    let connector = NetworkConnector::new().expect("network threads");
    let target = Target {
        protocol: Protocol::Sftp,
        host: test_server::HOST.into(),
        port: test_server::SSH_PORT,
        user: test_server::USER.into(),
    };
    let key = connector
        .identify(target.clone())
        .await
        .expect("test server is running");
    let password = Credential::Password(SecretString::from(test_server::PASSWORD.to_owned()));
    let files = connector
        .connect(target, key, password)
        .await
        .expect("login");
    let size = TerminalSize {
        columns: 90,
        rows: 20,
    };
    let shell = files.shell(size).await.expect("shell");
    (shell, connector)
}

/// Reads until `wanted` has appeared.
async fn read_until(shell: &mut Shell, wanted: &str) -> String {
    let mut seen = Vec::new();
    timeout(Duration::from_secs(20), async {
        while let Some(bytes) = shell.output.next().await {
            seen.extend(bytes);
            if String::from_utf8_lossy(&seen).contains(wanted) {
                return;
            }
        }
        panic!("the shell ended before showing {wanted:?}");
    })
    .await
    .expect("output in time");
    String::from_utf8_lossy(&seen).into_owned()
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn runs_what_is_typed_in_the_home_folder() {
    let (mut shell, _connector) = shell().await;

    shell.input.write(b"echo \"$PWD\" $((6 * 7))\r".to_vec());

    let home = format!("/home/{} 42", test_server::USER);
    read_until(&mut shell, &home).await;
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn programs_learn_the_size_of_the_terminal() {
    let (mut shell, _connector) = shell().await;

    shell.input.write(b"stty size\r".to_vec());
    read_until(&mut shell, "20 90").await;
    shell.input.resize(TerminalSize {
        columns: 100,
        rows: 30,
    });
    shell.input.write(b"stty size\r".to_vec());

    read_until(&mut shell, "30 100").await;
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn the_output_ends_with_the_shell() {
    let (mut shell, _connector) = shell().await;

    shell.input.write(b"exit\r".to_vec());

    timeout(Duration::from_secs(20), async {
        while shell.output.next().await.is_some() {}
    })
    .await
    .expect("the end");
}
