//! Reads the servers of the SSH configuration of this PC (`~/.ssh/config`), the way `ssh`
//! understands it. The files are never changed.

mod line;
mod load;
mod options;
mod path;
mod servers;

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use crate::ImportedServer;

/// How the reader gets at files, so that its rules are tested without a disk.
pub trait SshFiles {
    /// The text of a file.
    ///
    /// # Errors
    ///
    /// Says why it cannot be read, `NotFound` if there is none.
    fn read(&self, file: &Path) -> io::Result<String>;

    /// The names of the files in a folder.
    ///
    /// # Errors
    ///
    /// Says why it cannot be listed.
    fn list(&self, folder: &Path) -> io::Result<Vec<String>>;

    /// Whether there is such a file, as for a key.
    fn is_file(&self, file: &Path) -> bool;
}

/// The files of this PC.
pub struct DiskFiles;

impl SshFiles for DiskFiles {
    fn read(&self, file: &Path) -> io::Result<String> {
        // A comment in another encoding must not make the whole file unreadable.
        let bytes = fs::read(file)?;
        let text = String::from_utf8_lossy(&bytes);
        Ok(text.trim_start_matches('\u{feff}').to_owned())
    }

    fn list(&self, folder: &Path) -> io::Result<Vec<String>> {
        let mut names = Vec::new();
        for entry in fs::read_dir(folder)? {
            let entry = entry?;
            if entry.path().is_file() {
                names.push(entry.file_name().to_string_lossy().into_owned());
            }
        }
        Ok(names)
    }

    fn is_file(&self, file: &Path) -> bool {
        file.is_file()
    }
}

/// Who `ssh` would be on this PC where the configuration says nothing.
#[derive(Debug, Clone)]
pub struct LocalAccount {
    /// The home folder, for `~` and the usual keys.
    pub home: PathBuf,
    /// The name of the Windows account.
    pub user: String,
}

/// Why an entry is not offered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LeftOutReason {
    /// It connects through a program, which Sluice does not run.
    ProxyCommand,
    /// What it means depends on a `Match` block.
    Match,
    /// The named jump host is left out itself.
    Jump(String),
    /// The jump hosts lead back to one that was passed.
    Circle,
    /// The port is not a number.
    Port,
}

/// An entry that is not offered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeftOut {
    /// The name after `Host`.
    pub name: String,
    /// Why.
    pub reason: LeftOutReason,
}

/// Everything found in the configuration.
#[derive(Debug, Default)]
pub struct SshImport {
    /// Servers Sluice can take over, every jump host before those that go through it.
    pub servers: Vec<ImportedServer>,
    /// Entries it cannot.
    pub left_out: Vec<LeftOut>,
}

/// One server for every name after `Host` that is not a pattern, with the jump hosts it needs.
///
/// # Errors
///
/// Fails if the file or one it includes cannot be read, and if includes are nested too deeply.
pub fn read_ssh_config(
    config: &Path,
    account: &LocalAccount,
    files: &dyn SshFiles,
) -> io::Result<SshImport> {
    let entries = load::load(config, &account.home, files)?;
    Ok(servers::servers(&entries, account, files))
}

#[cfg(test)]
mod tests;
