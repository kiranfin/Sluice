//! What the libraries write to the log while passwords are used. The app never logs below
//! info, as the FTP library writes the password at trace level; this listens one step
//! closer, at debug.

use std::{
    fs::{self, File},
    sync::{Arc, Mutex},
};

use secrecy::SecretString;
use sluice_core::RemotePath;
use sluice_remote::{Connector, Job, NetworkConnector, Questions};

use crate::{
    account::{ALL, Account, password},
    support::{Sandbox, TempFolder},
    test_server,
};

/// A wrong password, which is as secret as the right one.
const WRONG: &str = "made-up-wrong-word-91b2";

#[tokio::test]
#[ignore = "needs the Docker test servers"]
async fn no_password_reaches_the_log() {
    let folder = TempFolder::new();
    let log = folder.0.join("log");
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::DEBUG)
        .with_ansi(false)
        .with_writer(Mutex::new(File::create(&log).expect("log")))
        .init();

    // Over SSH, and then with the same password for sudo.
    let sudo = Sandbox::for_user(test_server::SSH_PORT, test_server::SUDO_USER).await;
    let root = SecretString::from(test_server::PASSWORD.to_owned());
    assert!(sudo.files.root_password(Some(root)));
    let download = Job::Download {
        from: RemotePath::parse("/etc/shadow"),
        to: sudo.local.0.join("shadow"),
        root: true,
    };
    let control = Arc::default();
    sudo.files.transfer(download, control).await.expect("read");

    for server in ALL {
        let _logged_in = Account::new(server).await;
        let connector = NetworkConnector::new().expect("network threads");
        let identity = connector.identify(server.target(), None).await;
        let refused = connector
            .connect(
                server.target(),
                identity.expect("test server is running"),
                password(WRONG),
                Questions::nobody(),
            )
            .await;
        assert!(refused.is_err(), "{}", server.service);
    }

    let said = fs::read_to_string(&log).expect("log");
    assert!(said.contains("russh") && said.contains("suppaftp"), "heard");
    assert!(!said.contains(test_server::PASSWORD));
    assert!(!said.contains(WRONG));
}
