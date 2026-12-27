//! Where the copies lie: one folder per edit, holding the file, a record of where it came
//! from and a lock that a running Sluice keeps, so that a second one leaves it alone.

use std::{
    fs::{self, File, TryLockError},
    io,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};
use sluice_core::{FileState, Stamp, Store, StoreError, check_name, unique_id};

/// Folder of all edits inside the data folder.
const EDITS: &str = "edits";
const RECORD: &str = "edit.json";
const LOCK: &str = "lock";
/// The copy has a folder of its own, so that no server file can collide with the two above.
const COPY: &str = "file";
/// A save or a draft on its way to its place.
const NEW: &str = "new";
/// Text typed into the built-in editor but not saved. It is UTF-8 whatever the copy is, so
/// that it can hold every character, and it is never sent.
const DRAFT: &str = "draft";
/// The copy as an upload of the built-in editor reads it, so that the next save can be
/// written meanwhile.
const SENDING: &str = "sending";

/// What is written down about one edit, so that it survives a crash.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Record {
    /// Id of the server.
    pub(super) server: String,
    /// Its name, for when it has been removed.
    pub(super) server_name: String,
    /// The file on the server.
    pub(super) remote: String,
    /// Name of the copy.
    pub(super) copy: String,
    /// The server file as last seen; `None` if it was gone.
    pub(super) expected: Option<Stamp>,
    /// The copy as it last was on the server; `None` until it was downloaded.
    pub(super) uploaded: Option<FileState>,
    /// Whether the editor inside Sluice has it.
    pub(super) built_in: bool,
    /// Whether it is read and written with `sudo`: a later run must not replace it without,
    /// which could take the file away from its owner.
    pub(super) root: bool,
}

/// The folder of one edit, held as long as this value lives.
pub(crate) struct Workspace {
    folder: PathBuf,
    lock: File,
}

impl Workspace {
    /// A new folder below `data`.
    pub(crate) fn create(data: &Path) -> io::Result<Self> {
        let folder = data.join(EDITS).join(unique_id());
        fs::create_dir_all(folder.join(COPY))?;
        Self::claim(folder)?.ok_or_else(|| io::Error::from(io::ErrorKind::AlreadyExists))
    }

    /// Takes the folder, unless a running Sluice has it.
    fn claim(folder: PathBuf) -> io::Result<Option<Self>> {
        let mut options = File::options();
        options.create(true).truncate(false).write(true);
        let lock = options.open(folder.join(LOCK))?;
        match lock.try_lock() {
            Ok(()) => Ok(Some(Self { folder, lock })),
            Err(TryLockError::WouldBlock) => Ok(None),
            Err(TryLockError::Error(error)) => Err(error),
        }
    }

    /// Where the copy named `name` lies.
    pub(crate) fn path(&self, name: &str) -> PathBuf {
        self.folder.join(COPY).join(name)
    }

    /// Replaces the copy `name` in one step, so that a crash never leaves half of it.
    pub(super) fn write(&self, name: &str, content: &[u8]) -> io::Result<()> {
        self.put(&self.path(name), content)
    }

    fn put(&self, target: &Path, content: &[u8]) -> io::Result<()> {
        let new = self.folder.join(NEW);
        fs::write(&new, content)?;
        fs::rename(new, target)
    }

    /// Takes the copy `name` as it is now aside, for an upload to read.
    pub(super) fn snapshot(&self, name: &str) -> io::Result<PathBuf> {
        let sending = self.folder.join(SENDING);
        fs::copy(self.path(name), &sending)?;
        Ok(sending)
    }

    /// Where the draft lies, if there is one.
    pub(super) fn draft_path(&self) -> PathBuf {
        self.folder.join(DRAFT)
    }

    pub(super) fn has_draft(&self) -> bool {
        self.draft_path().is_file()
    }

    pub(super) fn draft(&self) -> io::Result<Option<String>> {
        match fs::read_to_string(self.draft_path()) {
            Ok(text) => Ok(Some(text)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }

    pub(super) fn keep_draft(&self, text: &str) -> io::Result<()> {
        self.put(&self.draft_path(), text.as_bytes())
    }

    pub(super) fn drop_draft(&self) {
        match fs::remove_file(self.draft_path()) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => {
                // It is only offered once more at the next start.
                tracing::warn!(%error, "a draft was not removed");
            }
            _ => {}
        }
    }

    pub(super) fn save(&self, record: &Record) -> Result<(), StoreError> {
        Store::new(self.folder.clone()).save(RECORD, record)
    }

    fn load(&self) -> Result<Record, StoreError> {
        Store::new(self.folder.clone()).load(RECORD)
    }

    /// Deletes the folder with the copy.
    pub(crate) fn remove(self) {
        // Windows does not delete a file that is still open.
        drop(self.lock);
        if let Err(error) = fs::remove_dir_all(&self.folder) {
            // The next start tries again.
            tracing::warn!(%error, path = %self.folder.display(), "copy not removed");
        }
    }
}

/// The edits an earlier run left with changes that are not on their server. Copies without
/// such changes are removed; what cannot be understood is left alone.
pub(super) fn leftovers(data: &Path) -> Vec<(Workspace, Record)> {
    let Ok(folders) = fs::read_dir(data.join(EDITS)) else {
        return Vec::new();
    };
    let mut left = Vec::new();
    for folder in folders.filter_map(Result::ok) {
        let workspace = match Workspace::claim(folder.path()) {
            Ok(Some(workspace)) => workspace,
            Ok(None) => continue,
            Err(error) => {
                tracing::warn!(%error, "an edit folder cannot be opened");
                continue;
            }
        };
        match workspace.load() {
            Ok(record) if holds_changes(&workspace, &record) => left.push((workspace, record)),
            Ok(_) => workspace.remove(),
            Err(error) => tracing::error!(%error, "an edit record cannot be read"),
        }
    }
    left
}

fn holds_changes(workspace: &Workspace, record: &Record) -> bool {
    // The name becomes part of a path, so a record that was tampered with is not followed.
    if check_name(&record.copy).is_err() || record.uploaded.is_none() {
        return false;
    }
    let now = FileState::read(&workspace.path(&record.copy));
    now.is_some() && (now != record.uploaded || workspace.has_draft())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data() -> PathBuf {
        std::env::temp_dir().join(format!("sluice-edits-{}", unique_id()))
    }

    /// An edit of `name` that was downloaded with `content`.
    fn edit(data: &Path, content: &str) -> Workspace {
        let workspace = Workspace::create(data).unwrap();
        fs::write(workspace.path("a.txt"), content).unwrap();
        let record = Record {
            copy: "a.txt".into(),
            uploaded: FileState::read(&workspace.path("a.txt")),
            ..Record::default()
        };
        workspace.save(&record).unwrap();
        workspace
    }

    #[test]
    fn only_copies_with_changes_are_left_over() {
        let data = data();
        let changed = edit(&data, "as downloaded");
        fs::write(changed.path("a.txt"), "edited").unwrap();
        let same = edit(&data, "as downloaded").path("a.txt");
        drop(changed);

        let left = leftovers(&data);

        assert_eq!(left.len(), 1);
        assert!(!same.exists(), "nothing to lose, so it is removed");
        drop(left);
        fs::remove_dir_all(data).unwrap();
    }

    #[test]
    fn a_draft_alone_is_left_over() {
        let data = data();
        let drafted = edit(&data, "as downloaded");
        drafted.keep_draft("typed, not saved").unwrap();
        drop(drafted);

        let left = leftovers(&data);

        assert_eq!(left.len(), 1);
        assert_eq!(
            left[0].0.draft().unwrap().as_deref(),
            Some("typed, not saved")
        );
        left[0].0.drop_draft();
        assert!(!left[0].0.has_draft());
        drop(left);
        fs::remove_dir_all(data).unwrap();
    }

    #[test]
    fn a_running_edit_is_left_alone() {
        let data = data();
        let running = edit(&data, "as downloaded");

        assert!(leftovers(&data).is_empty());
        assert!(running.path("a.txt").exists());

        running.remove();
        fs::remove_dir_all(data).unwrap();
    }
}
