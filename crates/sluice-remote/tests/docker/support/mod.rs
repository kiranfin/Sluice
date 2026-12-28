//! A throwaway folder on the test server and on this PC, and a proxy that cuts the line.

use std::{
    fs,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
};

use secrecy::SecretString;
use sluice_core::{HostKey, Protocol, RemotePath};
use sluice_remote::russh_sftp::client::SftpSession;
use sluice_remote::russh_sftp::protocol::FileAttributes;
use sluice_remote::ssh::{Connection, Credential, probe_host_key};
use sluice_remote::{
    Connector, Identity, Job, NetworkConnector, Questions, RemoteFs, Replace, Target, Writing,
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
};

use crate::test_server;

/// Content that shows when bytes end up in the wrong place.
pub fn pattern(length: usize) -> Vec<u8> {
    (0..length)
        .map(|index| u8::try_from(index % 251).unwrap_or(0))
        .collect()
}

/// A folder below the system temp folder, removed when dropped.
pub struct TempFolder(pub PathBuf);

impl TempFolder {
    pub fn new() -> Self {
        let path = std::env::temp_dir().join(format!("sluice-it-{}", sluice_core::unique_id()));
        fs::create_dir_all(&path).expect("temp folder");
        Self(path)
    }

    pub fn file(&self, name: &str, content: &[u8]) -> PathBuf {
        let path = self.0.join(name);
        fs::write(&path, content).expect("file");
        path
    }
}

impl Drop for TempFolder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A connected account with an empty folder of its own on both sides.
pub struct Sandbox {
    pub files: Arc<dyn RemoteFs>,
    pub folder: RemotePath,
    pub local: TempFolder,
    target: Target,
    key: HostKey,
    // The connections run on its threads.
    _connector: NetworkConnector,
}

fn password() -> Credential {
    Credential::Password(SecretString::from(test_server::PASSWORD.to_owned()))
}

impl Sandbox {
    pub async fn new(port: u16) -> Self {
        Self::for_user(port, test_server::USER).await
    }

    /// The same for another account with the same password.
    pub async fn for_user(port: u16, user: &str) -> Self {
        let connector = NetworkConnector::new().expect("network threads");
        let target = Target {
            protocol: Protocol::Sftp,
            host: test_server::HOST.into(),
            port,
            user: user.into(),
            via: None,
        };
        let key = probe_host_key(&target, None)
            .await
            .expect("test server is running");
        let files = connector
            .connect(
                target.clone(),
                Identity::Key(key.clone()),
                password(),
                Questions::nobody(),
            )
            .await
            .expect("login");
        let home = files.home().await.expect("home");
        let folder = home
            .join(&format!("sluice-it-{}", sluice_core::unique_id()))
            .expect("name");
        files.make_folder(folder.clone()).await.expect("folder");
        Self {
            files,
            folder,
            local: TempFolder::new(),
            target,
            key,
            _connector: connector,
        }
    }

    pub fn upload(from: &Path, to: &RemotePath) -> Job {
        Job::Upload {
            from: from.to_owned(),
            to: to.clone(),
            writing: Writing::Beside,
            replace: Replace::Any,
            keep: None,
        }
    }

    /// A plain SFTP session, for what the app cannot do.
    pub async fn session(&self) -> SftpSession {
        let connection = Connection::open(&self.target, &self.key, &password())
            .await
            .expect("login");
        let session = connection.sftp().await.expect("sftp");
        // The test process ends the connection.
        std::mem::forget(connection);
        session
    }

    pub async fn chmod(&self, path: &RemotePath, mode: u32) {
        let attributes = FileAttributes {
            permissions: Some(mode),
            ..FileAttributes::empty()
        };
        let session = self.session().await;
        session
            .set_metadata(path.as_str(), attributes)
            .await
            .expect("chmod");
    }

    /// Creates `link` pointing at `to`. OpenSSH reads the two the other way round than the
    /// protocol says.
    pub async fn link(&self, link: &RemotePath, to: &RemotePath) {
        let session = self.session().await;
        session
            .symlink(to.as_str(), link.as_str())
            .await
            .expect("symlink");
    }
}

/// Forwards to the test server and drops one connection after it has sent enough.
pub struct Proxy {
    pub port: u16,
    cut: Arc<AtomicBool>,
    silences: Arc<AtomicUsize>,
}

impl Proxy {
    pub async fn cutting_after(limit: usize) -> Self {
        Self::before(test_server::SSH_PORT, limit).await
    }

    /// The same before the server on `target`.
    pub async fn before(target: u16, limit: usize) -> Self {
        let listener = TcpListener::bind((test_server::HOST, 0))
            .await
            .expect("port");
        let port = listener.local_addr().expect("address").port();
        let cut = Arc::new(AtomicBool::new(false));
        let silences = Arc::new(AtomicUsize::new(0));
        let (flag, quiet) = (Arc::clone(&cut), Arc::clone(&silences));
        tokio::spawn(async move {
            while let Ok((client, _)) = listener.accept().await {
                let silence = Silence::since(&quiet);
                tokio::spawn(forward(client, target, limit, Arc::clone(&flag), silence));
            }
        });
        Self {
            port,
            cut,
            silences,
        }
    }

    /// Lets every connection there is say nothing more in either direction without closing
    /// it, as a router does that forgot it. Later connections work again.
    pub fn silence(&self) {
        self.silences.fetch_add(1, Ordering::SeqCst);
    }

    pub fn has_cut(&self) -> bool {
        self.cut.load(Ordering::Relaxed)
    }
}

/// Whether a connection has been told to say nothing more.
#[derive(Clone)]
struct Silence {
    silences: Arc<AtomicUsize>,
    born: usize,
}

impl Silence {
    fn since(silences: &Arc<AtomicUsize>) -> Self {
        Self {
            silences: Arc::clone(silences),
            born: silences.load(Ordering::SeqCst),
        }
    }

    fn is_on(&self) -> bool {
        self.silences.load(Ordering::SeqCst) > self.born
    }
}

async fn forward(
    client: TcpStream,
    target: u16,
    limit: usize,
    cut: Arc<AtomicBool>,
    silence: Silence,
) {
    let server = TcpStream::connect((test_server::HOST, target))
        .await
        .expect("test server is running");
    let (mut from_client, mut to_client) = client.into_split();
    let (mut from_server, mut to_server) = server.into_split();
    let quiet = silence.clone();
    let back = tokio::spawn(async move {
        let mut buffer = vec![0; 64 * 1024];
        while let Ok(count @ 1..) = from_server.read(&mut buffer).await {
            if !quiet.is_on() && to_client.write_all(&buffer[..count]).await.is_err() {
                break;
            }
        }
    });
    let mut sent = 0;
    let mut buffer = vec![0; 64 * 1024];
    while let Ok(count @ 1..) = from_client.read(&mut buffer).await {
        if silence.is_on() {
            continue;
        }
        sent += count;
        if sent > limit && !cut.swap(true, Ordering::Relaxed) {
            break;
        }
        if to_server.write_all(&buffer[..count]).await.is_err() {
            break;
        }
    }
    back.abort();
}
