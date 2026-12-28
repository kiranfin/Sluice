//! Browsing when the connection closes or falls silent.

use std::time::Duration;

use sluice_remote::RemoteError;
use tokio::time::timeout;

use crate::{
    support::{Proxy, Sandbox},
    test_server,
};

/// The keepalive gives a silent connection up after about two minutes.
const PATIENCE: Duration = Duration::from_secs(180);

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn a_silent_network_ends_the_wait_and_the_next_listing_goes_on() {
    let proxy = Proxy::before(test_server::SSH_PORT, usize::MAX).await;
    let sandbox = Sandbox::new(proxy.port).await;
    proxy.silence();

    let listed = timeout(PATIENCE, sandbox.files.list(sandbox.folder.clone())).await;
    assert!(matches!(listed, Ok(Err(RemoteError::Disconnected))));

    let again = sandbox.files.list(sandbox.folder.clone()).await;
    assert!(again.is_ok(), "a new connection, through the same proxy");
}
