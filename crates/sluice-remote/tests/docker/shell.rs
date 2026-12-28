//! The shell against the Docker OpenSSH server.
//!
//! Start it with `docker compose -f tests/servers/compose.yaml up -d`, then run
//! `cargo nextest run --workspace --run-ignored all`.

use crate::test_server;
use std::time::Duration;

use secrecy::SecretString;
use sluice_core::{Protocol, RemotePath, TerminalSize};
use sluice_remote::ssh::Credential;
use sluice_remote::{Connector, NetworkConnector, Questions, Shell, Target};
use tokio::time::timeout;

/// A shell of the test account, and the connector whose threads carry it. It starts in
/// `folder` below the home folder, which is made first if `make` says so.
async fn shell_in(folder: Option<&str>, make: bool) -> (Shell, NetworkConnector) {
    let connector = NetworkConnector::new().expect("network threads");
    let target = Target {
        protocol: Protocol::Sftp,
        host: test_server::HOST.into(),
        port: test_server::SSH_PORT,
        user: test_server::USER.into(),
        via: None,
    };
    let key = connector
        .identify(target.clone(), None)
        .await
        .expect("test server is running");
    let password = Credential::Password(SecretString::from(test_server::PASSWORD.to_owned()));
    let files = connector
        .connect(target, key, password, Questions::nobody())
        .await
        .expect("login");
    let size = TerminalSize {
        columns: 90,
        rows: 20,
    };
    let folder = folder.map(|name| {
        let home = format!("/home/{}", test_server::USER);
        RemotePath::parse(&home).join(name).expect("name")
    });
    if let Some(folder) = folder.as_ref().filter(|_| make) {
        files.make_folder(folder.clone()).await.expect("folder");
    }
    let shell = files.shell(size, folder).await.expect("shell");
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
    let (mut shell, _connector) = shell_in(None, false).await;

    shell.input.write(b"echo \"$PWD\" $((6 * 7))\r".to_vec());

    let home = format!("/home/{} 42", test_server::USER);
    read_until(&mut shell, &home).await;
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn programs_learn_the_size_of_the_terminal() {
    let (mut shell, _connector) = shell_in(None, false).await;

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
    let (mut shell, _connector) = shell_in(None, false).await;

    shell.input.write(b"exit\r".to_vec());

    timeout(Duration::from_secs(20), async {
        while shell.output.next().await.is_some() {}
    })
    .await
    .expect("the end");
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn starts_in_a_folder_with_quotes_and_spaces() {
    let name = "sluice it's $(here) \\ now!";
    let (mut shell, _connector) = shell_in(Some(name), true).await;

    shell.input.write(b"echo \"at $PWD\" $((6 * 7))\r".to_vec());

    let folder = format!("at /home/{}/{name} 42", test_server::USER);
    read_until(&mut shell, &folder).await;
    assert!(!shell.outside_folder);
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn a_folder_that_is_gone_still_opens_a_shell_and_says_why() {
    let (mut shell, _connector) = shell_in(Some("not-there"), false).await;

    read_until(&mut shell, "cd: can't cd to /home/sluice/not-there").await;
    shell.input.write(b"echo still $((6 * 7))\r".to_vec());

    read_until(&mut shell, "still 42").await;
}
