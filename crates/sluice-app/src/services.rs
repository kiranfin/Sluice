//! Everything outside the app that it needs, so that tests can swap it.

use std::{
    io,
    path::{Path, PathBuf},
    sync::Arc,
    thread,
};

use sluice_core::Store;
use sluice_remote::{Connector, SftpConnector};

use crate::secrets::{SecretStore, WindowsSecrets};

/// The outside world of the app.
#[derive(Clone)]
pub struct Services {
    /// Opens server connections.
    pub connector: Arc<dyn Connector>,
    /// Keeps passwords.
    pub secrets: Arc<dyn SecretStore>,
    /// Takes files that are deleted on this PC.
    pub bin: Arc<dyn RecycleBin>,
    /// The data folder.
    pub store: Store,
    /// Where `FileZilla` keeps its server list.
    pub filezilla: Option<PathBuf>,
    /// The folder of this PC that opens when a server has none.
    pub home: PathBuf,
}

/// Where deleted files of this PC go, so that nothing is lost by one click.
pub trait RecycleBin: Send + Sync {
    /// Moves a file or folder there. Blocks until done.
    ///
    /// # Errors
    ///
    /// Says why it did not work.
    fn discard(&self, path: &Path) -> Result<(), String>;
}

/// The recycle bin of Windows.
pub struct WindowsBin;

impl RecycleBin for WindowsBin {
    fn discard(&self, path: &Path) -> Result<(), String> {
        // On a thread of its own: the Windows shell wants to set up COM for it.
        thread::scope(|scope| {
            scope
                .spawn(|| trash::delete(path).map_err(|error| error.to_string()))
                .join()
                .unwrap_or_else(|_| Err("the recycle bin failed".into()))
        })
    }
}

/// The data folder: `SLUICE_DATA_DIR` if set, otherwise `%APPDATA%\Sluice`.
#[must_use]
pub fn data_folder() -> PathBuf {
    let from_variable = |name: &str| std::env::var_os(name).map(PathBuf::from);
    from_variable("SLUICE_DATA_DIR")
        .or_else(|| from_variable("APPDATA").map(|folder| folder.join("Sluice")))
        .unwrap_or_else(|| PathBuf::from(".sluice-data"))
}

impl Services {
    /// The real network, the real Credential Manager and the user's folders.
    ///
    /// # Errors
    ///
    /// Fails if the network threads cannot be started.
    pub fn system() -> io::Result<Self> {
        let folder = |name: &str| std::env::var_os(name).map(PathBuf::from);
        Ok(Self {
            connector: Arc::new(SftpConnector::new()?),
            secrets: Arc::new(WindowsSecrets),
            bin: Arc::new(WindowsBin),
            store: Store::new(data_folder()),
            filezilla: folder("APPDATA")
                .map(|roaming| roaming.join("FileZilla").join("sitemanager.xml")),
            home: folder("USERPROFILE").unwrap_or_else(|| PathBuf::from(r"C:\")),
        })
    }
}
