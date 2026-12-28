//! The copy a restored version is uploaded from. The version itself may go while the upload
//! runs, when what it replaces is kept and needs the room.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use super::edits::Workspace;

/// A copy of one version, held until its upload is through. One that is left when the app
/// closes is removed at the next start.
pub struct Restoring {
    folder: Workspace,
    file: PathBuf,
}

impl Restoring {
    /// Copies `content` into a folder of its own in `data`, with its time.
    ///
    /// # Errors
    ///
    /// Fails if the version is gone or the data folder cannot be written.
    pub fn copy(data: &Path, content: &Path) -> io::Result<Self> {
        let folder = Workspace::create(data)?;
        let file = folder.path("version");
        if let Err(error) = fs::copy(content, &file) {
            folder.remove();
            return Err(error);
        }
        Ok(Self { folder, file })
    }

    /// The file to upload.
    #[must_use]
    pub fn file(&self) -> &Path {
        &self.file
    }

    /// Removes the copy, once nothing reads it any more.
    pub fn done(self) {
        self.folder.remove();
    }
}
