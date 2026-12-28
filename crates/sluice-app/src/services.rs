//! Everything outside the app that it needs, so that tests can swap it.

#[cfg(feature = "driver")]
mod local_releases;
mod updates;
mod watcher;

use std::{
    ffi::OsString,
    io,
    os::windows::process::CommandExt as _,
    path::{Path, PathBuf},
    process::Command,
    sync::Arc,
    thread,
};

use sluice_core::{Launch, Store, UiLanguage};
use sluice_remote::{Connector, NetworkConnector};

use crate::secrets::{SecretStore, WindowsSecrets};

pub use updates::{Installer, UpdateServices, WindowsInstaller};
pub use watcher::{Changes, DiskWatcher, FolderWatcher, Noticed};

/// The outside world of the app.
#[derive(Clone)]
pub struct Services {
    /// Opens server connections.
    pub connector: Arc<dyn Connector>,
    /// Keeps passwords.
    pub secrets: Arc<dyn SecretStore>,
    /// Takes files that are deleted on this PC.
    pub bin: Arc<dyn RecycleBin>,
    /// Opens files that are edited.
    pub editor: Arc<dyn Editor>,
    /// Reports what is saved in linked folders.
    pub watcher: Arc<dyn FolderWatcher>,
    /// The data folder.
    pub store: Store,
    /// Where `FileZilla` keeps its server list.
    pub filezilla: Option<PathBuf>,
    /// The user's SSH configuration, to take servers over from it.
    pub ssh_config: Option<PathBuf>,
    /// The name of the Windows account, which `ssh` uses where no other is named.
    pub user: String,
    /// The folder of this PC that opens when a server has none.
    pub home: PathBuf,
    /// Sluice itself, which draws vector graphics in a process of its own.
    pub draw_program: PathBuf,
    /// The language of Windows, which Sluice speaks unless the settings say otherwise.
    pub system_language: UiLanguage,
    /// Finds newer versions of Sluice and sets them up.
    pub updates: UpdateServices,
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

/// Opens a file in the program it is edited with.
pub trait Editor: Send + Sync {
    /// Starts the program as `launch` says, without waiting for it to end.
    ///
    /// # Errors
    ///
    /// Says why it did not start.
    fn open(&self, file: &Path, launch: &Launch) -> Result<(), String>;
}

/// Programs of this PC.
pub struct WindowsEditor;

impl Editor for WindowsEditor {
    fn open(&self, file: &Path, launch: &Launch) -> Result<(), String> {
        let windows =
            std::env::var_os("SystemRoot").map_or_else(|| r"C:\Windows".into(), PathBuf::from);
        let mut command = match launch {
            Launch::Program(program) => Command::new(program),
            Launch::Notepad => Command::new(windows.join("System32").join("notepad.exe")),
            // Opens it like a double click, and asks for a program if Windows knows none.
            Launch::Association => Command::new(windows.join("explorer.exe")),
        };
        if *launch == Launch::Association {
            // The Explorer splits unquoted arguments at commas. A path holds no quotes.
            let mut quoted = OsString::from("\"");
            quoted.push(file);
            quoted.push("\"");
            command.raw_arg(quoted);
        } else {
            command.arg(file);
        }
        command.spawn().map(drop).map_err(|error| error.to_string())
    }
}

/// GitHub, or for a script a folder that stands in for it.
fn update_services() -> UpdateServices {
    let updates = UpdateServices::system();
    #[cfg(feature = "driver")]
    if let Some(folder) = std::env::var_os("SLUICE_RELEASES") {
        let local = local_releases::LocalReleases(folder.into());
        return UpdateServices {
            key: local.key(),
            releases: Arc::new(local),
            ..updates
        };
    }
    updates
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
            connector: Arc::new(NetworkConnector::new()?),
            secrets: Arc::new(WindowsSecrets),
            bin: Arc::new(WindowsBin),
            editor: Arc::new(WindowsEditor),
            watcher: Arc::new(DiskWatcher),
            store: Store::new(data_folder()),
            filezilla: folder("APPDATA")
                .map(|roaming| roaming.join("FileZilla").join("sitemanager.xml")),
            ssh_config: folder("USERPROFILE").map(|home| home.join(".ssh").join("config")),
            user: std::env::var("USERNAME").unwrap_or_default(),
            home: folder("USERPROFILE").unwrap_or_else(|| PathBuf::from(r"C:\")),
            draw_program: std::env::current_exe()?,
            system_language: UiLanguage::of_locale(&sys_locale::get_locale().unwrap_or_default()),
            updates: update_services(),
        })
    }
}
