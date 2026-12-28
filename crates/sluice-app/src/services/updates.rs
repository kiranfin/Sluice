//! What updating needs of the outside: where releases are, the key they are signed with, and
//! Setup, which replaces the program once Sluice has ended.

use std::{
    io,
    path::{Path, PathBuf},
    process::Command,
    sync::{Arc, Mutex, PoisonError},
};

use sluice_remote::{GitHubReleases, PublicKey, Releases};

/// The public half of the key that every release is signed with. `release.yml` checks each
/// signature against the same file.
const UPDATE_KEY: &str = include_str!("../../../../installer/update-key.pub");

/// Without these Setup would ask for an answer, or restart things that are not its own.
/// Without `/NOCLOSEAPPLICATIONS` it would close a second Sluice on its own, and with it
/// what was open there. `/SLUICEUPDATE` makes it open Sluice again.
const SETUP_SWITCHES: [&str; 4] = [
    "/SILENT",
    "/NORESTART",
    "/NOCLOSEAPPLICATIONS",
    "/SLUICEUPDATE=1",
];

/// Starts Setup, which replaces the installed Sluice.
pub trait Installer: Send + Sync {
    /// Whether this Sluice was set up by Setup, and is not the portable program, which
    /// cannot replace itself.
    fn is_installed(&self) -> bool;

    /// Starts Setup without waiting for it.
    ///
    /// # Errors
    ///
    /// Fails if it cannot be started.
    fn start(&self, setup: &Path) -> io::Result<()>;
}

/// Inno Setup on this PC.
pub struct WindowsInstaller;

impl Installer for WindowsInstaller {
    fn is_installed(&self) -> bool {
        // Setup puts its uninstaller beside the program, the portable program has none.
        let program = std::env::current_exe().ok();
        let folder = program.as_deref().and_then(Path::parent);
        folder.is_some_and(|folder| folder.join("unins000.exe").is_file())
    }

    fn start(&self, setup: &Path) -> io::Result<()> {
        let mut command = Command::new(setup);
        command.args(SETUP_SWITCHES);
        // Not in the program's folder, which Setup is about to replace.
        if let Some(folder) = setup.parent() {
            command.current_dir(folder);
        }
        command.spawn().map(drop)
    }
}

/// What updating needs.
#[derive(Clone)]
pub struct UpdateServices {
    /// Where newer versions are.
    pub releases: Arc<dyn Releases>,
    /// Sets them up.
    pub installer: Arc<dyn Installer>,
    /// What releases are signed with.
    pub key: PublicKey,
    /// The installer to start once Sluice has ended.
    pub pending: Arc<Mutex<Option<PathBuf>>>,
}

impl UpdateServices {
    /// The releases of the project on GitHub and Setup on this PC.
    pub(super) fn system() -> Self {
        Self {
            releases: Arc::new(GitHubReleases),
            installer: Arc::new(WindowsInstaller),
            key: PublicKey::from_pem(UPDATE_KEY),
            pending: Arc::default(),
        }
    }

    /// Remembers the installer that is started once Sluice has ended.
    pub(crate) fn start_at_the_end(&self, setup: PathBuf) {
        let mut pending = self.pending.lock().unwrap_or_else(PoisonError::into_inner);
        *pending = Some(setup);
    }

    /// Starts that installer, if there is one. Called when nothing of Sluice is open any
    /// more, so that the program file is free.
    pub(crate) fn start_pending(&self) {
        let pending = self
            .pending
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        if let Some(setup) = pending
            && let Err(error) = self.installer.start(&setup)
        {
            tracing::error!(%error, "Setup did not start");
        }
    }
}
