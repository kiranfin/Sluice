//! A file of this PC that is open in the editor inside Sluice: what stands on disk and how it
//! is written. It has no copy, so nothing may be lost on the way into it.

use std::{
    fs::{self, File, TryLockError},
    io::{self, Read as _, Write as _},
    path::Path,
};

use crate::{FileState, Opening, TextFile};

/// Windows says this when another program does not share the file.
const NOT_SHARED: i32 = 32;
/// And this when another program has locked part of it.
const RANGE_LOCKED: i32 = 33;

/// What one look at a path finds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Probe {
    /// The file is there in this state.
    There(FileState),
    /// There is no file at this path.
    Gone,
    /// It cannot be told, as with a network drive that is not there. Nothing follows from it.
    Unknown,
}

/// Looks at the file at `path`.
#[must_use]
pub fn probe(path: &Path) -> Probe {
    match fs::metadata(path) {
        Ok(metadata) if metadata.is_file() => {
            let modified = metadata.modified();
            modified.map_or(Probe::Unknown, |modified| {
                Probe::There(FileState {
                    size: metadata.len(),
                    modified,
                })
            })
        }
        Ok(_) => Probe::Gone,
        Err(error) if error.kind() == io::ErrorKind::NotFound => Probe::Gone,
        Err(_) => Probe::Unknown,
    }
}

/// What a file holds, as far as the editor takes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Content {
    /// Its text.
    Text(TextFile),
    /// A text editor would damage it.
    NotText,
    /// Above the size the editor opens.
    TooLarge,
}

/// Reads the file at `path`, with the state it had when the reading began, so that a change
/// during it is noticed by the next look.
///
/// # Errors
///
/// Fails if the file cannot be read.
pub fn read_content(path: &Path) -> io::Result<(Content, FileState)> {
    let mut file = File::open(path)?;
    let metadata = file.metadata()?;
    let state = FileState {
        size: metadata.len(),
        modified: metadata.modified()?,
    };
    if Opening::of(state.size) == Opening::Refused {
        return Ok((Content::TooLarge, state));
    }
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    let content = TextFile::decode(&bytes).map_or(Content::NotText, Content::Text);
    Ok((content, state))
}

/// Why a file was not written. Unless it is [`Unwritten::Failed`], nothing of it changed.
#[derive(Debug, thiserror::Error)]
pub enum Unwritten {
    /// It is marked as read-only, or the account may not write it.
    #[error("the file is read-only")]
    ReadOnly,
    /// Another program holds it.
    #[error("the file is in use")]
    InUse,
    /// There is no file to write into.
    #[error("the file is gone")]
    Gone,
    /// A new file was wanted, but one is there.
    #[error("a file is there already")]
    Exists,
    /// Anything else, such as a full disk.
    #[error(transparent)]
    Failed(io::Error),
}

impl From<io::Error> for Unwritten {
    fn from(error: io::Error) -> Self {
        if let Some(NOT_SHARED | RANGE_LOCKED) = error.raw_os_error() {
            return Self::InUse;
        }
        match error.kind() {
            io::ErrorKind::PermissionDenied => Self::ReadOnly,
            io::ErrorKind::NotFound => Self::Gone,
            io::ErrorKind::AlreadyExists => Self::Exists,
            _ => Self::Failed(error),
        }
    }
}

/// Writes `bytes` into the file itself, so that rights, attributes and links stay. It never
/// makes a file that is gone.
///
/// # Errors
///
/// [`Unwritten`] says what stood in the way.
pub fn write_into(path: &Path, bytes: &[u8]) -> Result<FileState, Unwritten> {
    // Not truncated on opening: that would empty a file whose lock then refuses the write.
    let mut file = File::options().write(true).open(path)?;
    match file.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => return Err(Unwritten::InUse),
        Err(TryLockError::Error(error)) => return Err(error.into()),
    }
    // Room for a longer content is taken first: a full disk then leaves the file as it was,
    // not half overwritten.
    if bytes.len() as u64 > file.metadata()?.len() {
        file.set_len(bytes.len() as u64)?;
    }
    file.write_all(bytes)?;
    file.set_len(bytes.len() as u64)?;
    written(&file)
}

/// Writes a file that is not there, never over one.
///
/// # Errors
///
/// [`Unwritten`] says what stood in the way.
pub fn write_new(path: &Path, bytes: &[u8]) -> Result<FileState, Unwritten> {
    let mut file = File::options().write(true).create_new(true).open(path)?;
    file.write_all(bytes)?;
    written(&file)
}

fn written(file: &File) -> Result<FileState, Unwritten> {
    file.sync_all()?;
    let metadata = file.metadata()?;
    Ok(FileState {
        size: metadata.len(),
        modified: metadata.modified()?,
    })
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    fn folder() -> PathBuf {
        let folder = std::env::temp_dir().join(format!("sluice-local-{}", crate::unique_id()));
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    #[test]
    fn a_shorter_text_replaces_a_longer_one_completely() {
        let path = folder().join("a.txt");
        fs::write(&path, "a long line of old text").unwrap();

        let state = write_into(&path, b"new").unwrap();

        assert_eq!(fs::read(&path).unwrap(), b"new");
        assert_eq!(probe(&path), Probe::There(state));
    }

    #[test]
    fn writing_into_it_keeps_the_file_itself() {
        let folder = folder();
        let (path, link) = (folder.join("a.txt"), folder.join("link.txt"));
        fs::write(&path, "old").unwrap();
        fs::hard_link(&path, &link).unwrap();

        write_into(&path, b"new").unwrap();

        assert_eq!(fs::read(&link).unwrap(), b"new");
    }

    #[test]
    fn a_gone_file_is_only_made_on_purpose() {
        let path = folder().join("a.txt");

        assert_eq!(probe(&path), Probe::Gone);
        assert!(matches!(write_into(&path, b"new"), Err(Unwritten::Gone)));
        assert!(!path.exists());
        write_new(&path, b"new").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"new");
        assert!(matches!(write_new(&path, b"x"), Err(Unwritten::Exists)));
        assert_eq!(fs::read(&path).unwrap(), b"new");
    }

    #[test]
    fn a_read_only_file_keeps_its_content() {
        let path = folder().join("a.txt");
        fs::write(&path, "old").unwrap();
        let mut rights = fs::metadata(&path).unwrap().permissions();
        rights.set_readonly(true);
        fs::set_permissions(&path, rights).unwrap();

        let result = write_into(&path, b"new");

        assert!(matches!(result, Err(Unwritten::ReadOnly)), "{result:?}");
        assert_eq!(fs::read(&path).unwrap(), b"old");
    }

    #[test]
    fn a_locked_file_keeps_its_content() {
        let path = folder().join("a.txt");
        fs::write(&path, "old").unwrap();
        let other = File::options().write(true).open(&path).unwrap();
        other.lock().unwrap();

        let result = write_into(&path, b"new");

        assert!(matches!(result, Err(Unwritten::InUse)), "{result:?}");
        other.unlock().unwrap();
        drop(other);
        assert_eq!(fs::read(&path).unwrap(), b"old");
    }

    #[test]
    fn a_file_is_read_as_text_or_refused() {
        let folder = folder();
        let read = |name: &str, bytes: &[u8]| {
            fs::write(folder.join(name), bytes).unwrap();
            read_content(&folder.join(name)).unwrap().0
        };

        assert!(matches!(read("a", b"gr\xfc\xdf\r\n"), Content::Text(_)));
        assert_eq!(read("b", b"\0\x01"), Content::NotText);
        let large = vec![b'x'; 10 * 1024 * 1024 + 1];
        assert_eq!(read("c", &large), Content::TooLarge);
    }
}
