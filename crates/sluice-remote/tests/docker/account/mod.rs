//! A connected account on one of the Docker FTP servers.

use std::{path::Path, process::Command, sync::Arc};

use secrecy::SecretString;
use sluice_core::{Entry, Protocol, RemotePath};
use sluice_remote::ssh::Credential;
use sluice_remote::{
    Connector, Control, Job, NetworkConnector, Questions, Receipt, RemoteError, RemoteFs, Target,
};

use crate::{
    support::{Sandbox, TempFolder},
    test_server,
};

/// One way to one of the servers, and how `docker compose` calls it.
#[derive(Clone, Copy)]
pub struct Server {
    pub protocol: Protocol,
    pub port: u16,
    pub service: &'static str,
}

/// Lists with `LIST` and requires resumed TLS sessions.
pub const VSFTPD: Server = Server {
    protocol: Protocol::Ftps,
    port: test_server::VSFTPD_PORT,
    service: "vsftpd",
};
/// Lists with `MLSD`.
pub const PROFTPD: Server = Server {
    protocol: Protocol::Ftps,
    port: test_server::PROFTPD_PORT,
    service: "proftpd",
};
pub const PLAIN: Server = Server {
    protocol: Protocol::Ftp,
    ..VSFTPD
};
/// Shows links to folders as folders.
pub const PUREFTPD: Server = Server {
    protocol: Protocol::Ftp,
    port: test_server::PUREFTPD_PORT,
    service: "pureftpd",
};
pub const ALL: [Server; 3] = [VSFTPD, PROFTPD, PLAIN];

impl Server {
    pub fn target(self) -> Target {
        Target {
            protocol: self.protocol,
            host: test_server::HOST.into(),
            port: self.port,
            user: test_server::USER.into(),
            via: None,
        }
    }
}

pub fn password(value: &str) -> Credential {
    Credential::Password(SecretString::from(value.to_owned()))
}

/// A connected account with an empty folder of its own on both sides.
pub struct Account {
    pub server: Server,
    pub files: Arc<dyn RemoteFs>,
    pub folder: RemotePath,
    pub local: TempFolder,
    // The connections run on its threads.
    _connector: NetworkConnector,
}

impl Account {
    pub async fn new(server: Server) -> Self {
        let connector = NetworkConnector::new().expect("network threads");
        let identity = connector
            .identify(server.target(), None)
            .await
            .expect("test server is running");
        let files = connector
            .connect(
                server.target(),
                identity,
                password(test_server::PASSWORD),
                Questions::nobody(),
            )
            .await
            .expect("login");
        let home = files.home().await.expect("home");
        let name = format!("sluice-it-{}", sluice_core::unique_id());
        let folder = home.join(&name).expect("name");
        files.make_folder(folder.clone()).await.expect("folder");
        Self {
            server,
            files,
            folder,
            local: TempFolder::new(),
            _connector: connector,
        }
    }

    pub fn path(&self, name: &str) -> RemotePath {
        self.folder.join(name).expect("name")
    }

    pub async fn run(&self, job: Job) -> Result<Receipt, RemoteError> {
        self.files.transfer(job, Arc::new(Control::default())).await
    }

    pub async fn upload(&self, from: &Path, to: &RemotePath) -> Result<Receipt, RemoteError> {
        self.run(Sandbox::upload(from, to)).await
    }

    pub async fn entries(&self, folder: &RemotePath) -> Vec<Entry> {
        let mut entries = self.files.list(folder.clone()).await.expect("listing");
        entries.sort_by(|a, b| a.name.cmp(&b.name));
        entries
    }

    pub async fn names(&self, folder: &RemotePath) -> Vec<String> {
        let entries = self.entries(folder).await;
        entries.into_iter().map(|entry| entry.name).collect()
    }

    /// Runs `script` inside the own folder, for what FTP cannot do. The servers lock the
    /// account into its home, which the container knows by its full path.
    pub fn shell(&self, script: &str) -> String {
        let name = self.folder.name();
        let script = format!("cd /home/{}/{name} && {script}", test_server::USER);
        let compose = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/servers/compose.yaml"
        );
        let output = Command::new("docker")
            .args(["compose", "-f", compose, "exec", "-T", "-u"])
            .args([test_server::USER, self.server.service, "sh", "-c", &script])
            .output()
            .expect("docker");
        assert!(output.status.success(), "{output:?}");
        String::from_utf8_lossy(&output.stdout).trim().to_owned()
    }
}
