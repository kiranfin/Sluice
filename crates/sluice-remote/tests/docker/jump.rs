//! A server that is only reached through another one: `inner` behind `openssh`.

use std::{sync::Arc, time::Duration};

use secrecy::SecretString;
use sluice_core::{HostKey, Protocol, TerminalSize};
use sluice_remote::ssh::Credential;
use sluice_remote::{
    Connector, Control, Gate, Identity, NetworkConnector, Questions, RemoteError, RemoteFs, Target,
};
use tokio::time::timeout;

use crate::{
    commands,
    support::{Proxy, Sandbox, TempFolder, pattern},
    test_server,
};

const MEGABYTE: usize = 1024 * 1024;

fn password() -> Credential {
    Credential::Password(SecretString::from(test_server::PASSWORD.to_owned()))
}

fn target(host: &str, port: u16, user: &str, via: Option<Gate>) -> Target {
    Target {
        protocol: Protocol::Sftp,
        host: host.into(),
        port,
        user: user.into(),
        via,
    }
}

async fn key_of(connector: &NetworkConnector, target: Target) -> Result<HostKey, RemoteError> {
    match connector.identify(target, None).await? {
        Identity::Key(key) => Ok(key),
        _ => Err(RemoteError::NoHostKey),
    }
}

/// Logs in to `openssh` as a jump host, on `port`.
async fn jump_host(connector: &NetworkConnector, port: u16, user: &str) -> Gate {
    let openssh = target(test_server::HOST, port, user, None);
    let key = key_of(connector, openssh.clone()).await;
    let key = key.expect("test server is running");
    let entering = connector.enter(openssh, key, password(), Questions::nobody());
    entering.await.expect("the jump host lets us in")
}

fn inner(gate: &Gate) -> Target {
    let gate = Some(gate.clone());
    target(test_server::INNER_HOST, 22, test_server::USER, gate)
}

async fn connect(connector: &NetworkConnector, to: Target) -> Arc<dyn RemoteFs> {
    let key = key_of(connector, to.clone()).await.expect("its key");
    let connecting = connector.connect(to, Identity::Key(key), password(), Questions::nobody());
    connecting.await.expect("login")
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn files_transfers_the_shell_and_commands_go_through_the_jump_host() {
    let connector = NetworkConnector::new().expect("network threads");
    let gate = jump_host(&connector, test_server::SSH_PORT, test_server::USER).await;
    let files = connect(&connector, inner(&gate)).await;
    let home = files.home().await.expect("home");
    let folder = home
        .join(&format!("sluice-it-{}", sluice_core::unique_id()))
        .expect("name");
    files.make_folder(folder.clone()).await.expect("folder");
    let local = TempFolder::new();
    let source = local.file("a.bin", &pattern(MEGABYTE));
    let to = folder.join("a.bin").expect("name");

    let job = Sandbox::upload(&source, &to);
    let sent = files.transfer(job, Arc::new(Control::default())).await;
    sent.expect("upload");

    let listed = files.list(folder.clone()).await.expect("list");
    assert_eq!(listed[0].size, MEGABYTE as u64);
    let size = TerminalSize {
        columns: 80,
        rows: 24,
    };
    let mut shell = files
        .shell(size, Some(folder.clone()))
        .await
        .expect("shell");
    shell.input.write(b"ls; exit\r".to_vec());
    let mut seen = Vec::new();
    let reading = async {
        while let Some(bytes) = shell.output.next().await {
            seen.extend(bytes);
        }
    };
    timeout(Duration::from_secs(20), reading)
        .await
        .expect("the shell ends");
    assert!(String::from_utf8_lossy(&seen).contains("a.bin"));
    let ran = commands::ran(&files, "hostname; ls", Some(folder.clone())).await;
    assert!(ran.output.ends_with("a.bin\n"), "{}", ran.output);
    files.delete(folder).await.expect("tidied up");
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn a_changed_key_behind_the_jump_host_blocks_the_login() {
    let connector = NetworkConnector::new().expect("network threads");
    let gate = jump_host(&connector, test_server::SSH_PORT, test_server::USER).await;
    let other = HostKey {
        algorithm: "ssh-ed25519".into(),
        fingerprint: "SHA256:made-up".into(),
    };

    let outcome = connector
        .connect(
            inner(&gate),
            Identity::Key(other),
            password(),
            Questions::nobody(),
        )
        .await;

    assert!(matches!(outcome, Err(RemoteError::HostKeyChanged { .. })));
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn a_jump_host_that_forwards_nothing_says_so() {
    let connector = NetworkConnector::new().expect("network threads");
    let gate = jump_host(&connector, test_server::SSH_PORT, test_server::CLOSED_USER).await;

    let outcome = key_of(&connector, inner(&gate)).await;

    assert!(matches!(outcome, Err(RemoteError::NoForwarding)));
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn a_server_the_jump_host_cannot_reach_says_so() {
    let connector = NetworkConnector::new().expect("network threads");
    let gate = jump_host(&connector, test_server::SSH_PORT, test_server::USER).await;
    let closed = target(test_server::INNER_HOST, 1, test_server::USER, Some(gate));

    let outcome = key_of(&connector, closed).await;

    assert!(matches!(outcome, Err(RemoteError::JumpUnreachable)));
}

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn a_lost_jump_host_is_logged_in_to_again_and_the_upload_resumes() {
    // Well beyond the 8 MiB that a resumed upload writes again, so that resuming shows.
    let proxy = Proxy::cutting_after(32 * MEGABYTE).await;
    let connector = NetworkConnector::new().expect("network threads");
    let gate = jump_host(&connector, proxy.port, test_server::USER).await;
    let files = connect(&connector, inner(&gate)).await;
    let home = files.home().await.expect("home");
    let name = format!("sluice-it-{}.bin", sluice_core::unique_id());
    let to = home.join(&name).expect("name");
    let local = TempFolder::new();
    let content = pattern(48 * MEGABYTE);
    let source = local.file("big.bin", &content);
    let control = Arc::new(Control::default());

    let job = Sandbox::upload(&source, &to);
    let upload = files.transfer(job, Arc::clone(&control));
    let sent = timeout(Duration::from_secs(120), upload).await;
    sent.expect("in time").expect("upload");

    assert!(proxy.has_cut() && !files.login_is_lost());
    assert!(control.moved() < 88 * MEGABYTE as u64, "resumed");
    // The connection for browsing was on the old one, so look with a new one.
    let again = connect(&connector, inner(&gate)).await;
    let listed = again.list(home).await.expect("list");
    let uploaded = listed.iter().find(|entry| entry.name == name);
    assert_eq!(uploaded.map(|entry| entry.size), Some(content.len() as u64));
    again.delete(to).await.expect("tidied up");
}
