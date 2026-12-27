//! What is done with the disk, away from the window: a network drive can take half a minute
//! to answer.

use std::{
    io,
    path::{Path, PathBuf},
};

use sluice_core::{
    Content, FileState, Probe, Unwritten, name_beside, probe, read_content, write_into, write_new,
};

/// Beyond this a name beside the file is not looked for.
const MOST_BESIDE: u32 = 99;

/// Why a save did not end in the file.
pub(super) enum Refused {
    /// The file is not what was last seen; this is what stands there now.
    Changed(Content, FileState),
    Unwritten(Unwritten),
}

impl From<Unwritten> for Refused {
    fn from(error: Unwritten) -> Self {
        Self::Unwritten(error)
    }
}

/// Writes `bytes` into the file, unless it is no longer what was last `seen`. A file that is
/// gone is made again.
pub(super) fn save(
    path: PathBuf,
    bytes: &[u8],
    seen: Option<FileState>,
) -> Result<(PathBuf, FileState), Refused> {
    let state = match probe(&path) {
        Probe::Gone => match write_new(&path, bytes) {
            Err(Unwritten::Exists) => return Err(changed(&path)),
            // A missing file can also be a missing folder.
            result => result?,
        },
        Probe::There(now) if Some(now) != seen => return Err(changed(&path)),
        _ => write_into(&path, bytes)?,
    };
    Ok((path, state))
}

fn changed(path: &Path) -> Refused {
    match read_content(path) {
        Ok((content, state)) => Refused::Changed(content, state),
        Err(error) => Refused::Unwritten(error.into()),
    }
}

/// Writes `bytes` into a new file beside `path`, under the first name that is free.
pub(super) fn save_beside(path: &Path, bytes: &[u8]) -> Result<(PathBuf, FileState), Refused> {
    let name = path.file_name().and_then(|name| name.to_str());
    let name = name.unwrap_or_default();
    for number in 2..=MOST_BESIDE {
        let beside = path.with_file_name(name_beside(name, number));
        match write_new(&beside, bytes) {
            Err(Unwritten::Exists) => {}
            result => return Ok((beside, result?)),
        }
    }
    Err(Unwritten::Failed(io::ErrorKind::AlreadyExists.into()).into())
}

/// What a look found, and the content if it has to be taken.
pub(super) struct Found {
    pub(super) probe: Probe,
    pub(super) content: Option<(Content, FileState)>,
}

/// Looks at the file. It is read only if it differs from both states that are `known`, and
/// stayed that way since the look `before`, so that half a write is not taken.
pub(super) fn look(path: &Path, known: [Option<FileState>; 2], before: Option<Probe>) -> Found {
    let now = probe(path);
    let new = matches!(now, Probe::There(state) if !known.contains(&Some(state)));
    let content = if new && before == Some(now) {
        read_content(path).ok()
    } else {
        None
    };
    Found {
        probe: now,
        content,
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use sluice_core::ServerId;

    use super::*;

    fn file(content: &str) -> (PathBuf, Option<FileState>) {
        let folder = std::env::temp_dir().join(format!("sluice-disk-{}", ServerId::new().0));
        fs::create_dir_all(&folder).unwrap();
        let path = folder.join("a.txt");
        fs::write(&path, content).unwrap();
        let state = FileState::read(&path);
        (path, state)
    }

    fn content(path: &Path) -> String {
        fs::read_to_string(path).unwrap()
    }

    #[test]
    fn a_file_as_it_was_last_seen_is_written() {
        let (path, seen) = file("old");

        assert!(save(path.clone(), b"new", seen).is_ok());

        assert_eq!(content(&path), "new");
    }

    #[test]
    fn a_file_that_another_program_wrote_is_left_alone() {
        let (path, seen) = file("old");
        fs::write(&path, "from outside").unwrap();

        let result = save(path.clone(), b"new", seen);

        assert!(matches!(result, Err(Refused::Changed(..))));
        assert_eq!(content(&path), "from outside");
    }

    #[test]
    fn a_file_that_is_gone_is_made_again() {
        let (path, seen) = file("old");
        fs::remove_file(&path).unwrap();

        assert!(save(path.clone(), b"new", seen).is_ok());

        assert_eq!(content(&path), "new");
    }

    #[test]
    fn a_copy_beside_takes_the_next_free_name() {
        let (path, _) = file("old");
        fs::write(path.with_file_name("a (2).txt"), "taken").unwrap();

        let (beside, _) = save_beside(&path, b"mine").ok().unwrap();

        assert_eq!(beside, path.with_file_name("a (3).txt"));
        assert_eq!(content(&beside), "mine");
        assert_eq!(content(&path), "old");
    }

    #[test]
    fn a_change_is_read_once_two_looks_agree() {
        let (path, seen) = file("old");
        assert!(look(&path, [seen, None], None).content.is_none());
        fs::write(&path, "from outside").unwrap();

        let first = look(&path, [seen, None], None);
        let second = look(&path, [seen, None], Some(first.probe));

        assert!(first.content.is_none(), "it may still be being written");
        assert!(second.content.is_some());
        let known = second.content.map(|(_, state)| state);
        let third = look(&path, [seen, known], Some(first.probe));
        assert!(third.content.is_none(), "read only once");
    }
}
