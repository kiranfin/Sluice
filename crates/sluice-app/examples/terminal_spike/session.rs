//! The SSH side: runs a program on the test server and passes its output on.

use secrecy::SecretString;
use sluice_remote::RemoteError;
use sluice_remote::ssh::{Connection, Credential, Target, probe_host_key};
use tokio::sync::mpsc;

use crate::test_server;

/// Starts `command` on a thread of its own, so that the window never waits for the network.
pub(crate) fn start(command: &'static str, columns: u16, rows: u16) -> mpsc::Receiver<Vec<u8>> {
    let (sender, receiver) = mpsc::channel(64);
    std::thread::spawn(move || {
        let result = tokio::runtime::Runtime::new()
            .map(|runtime| runtime.block_on(forward(command, columns, rows, sender)));
        match result {
            Ok(Ok(())) => {}
            Ok(Err(error)) => eprintln!("terminal session failed: {error}"),
            Err(error) => eprintln!("no runtime: {error}"),
        }
    });
    receiver
}

async fn forward(
    command: &str,
    columns: u16,
    rows: u16,
    sender: mpsc::Sender<Vec<u8>>,
) -> Result<(), RemoteError> {
    let (host, port) = (test_server::HOST, test_server::SSH_PORT);
    let host_key = probe_host_key(host, port).await?;
    let target = Target {
        host: host.into(),
        port,
        user: test_server::USER.into(),
    };
    let password = Credential::Password(SecretString::from(test_server::PASSWORD.to_owned()));
    let connection = Connection::open(&target, &host_key, &password).await?;
    let mut terminal = connection.run_in_terminal(command, columns, rows).await?;
    while let Some(bytes) = terminal.next_output().await {
        if sender.send(bytes).await.is_err() {
            break;
        }
    }
    Ok(())
}
