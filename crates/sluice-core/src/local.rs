//! Listing a folder of this PC.

use std::{
    fs::{self, DirEntry, Metadata},
    io,
    path::Path,
    time::UNIX_EPOCH,
};

use crate::{Entry, EntryKind};

/// Windows marks hidden files with this attribute bit.
#[cfg(windows)]
const HIDDEN_ATTRIBUTE: u32 = 0x2;

/// Everything directly inside `folder`, in no particular order.
///
/// # Errors
///
/// Fails if the folder does not exist or may not be read. Single entries that vanish or
/// cannot be inspected are left out.
pub fn list_folder(folder: &Path) -> io::Result<Vec<Entry>> {
    Ok(fs::read_dir(folder)?
        .filter_map(Result::ok)
        .filter_map(|item| entry(&item))
        .collect())
}

fn entry(item: &DirEntry) -> Option<Entry> {
    let own = item.metadata().ok()?;
    // A link counts as what it points to; a broken one stays a file.
    let target = if own.is_symlink() {
        fs::metadata(item.path()).ok()
    } else {
        None
    };
    let shown = target.as_ref().unwrap_or(&own);
    let name = item.file_name().to_string_lossy().into_owned();
    Some(Entry {
        kind: if shown.is_dir() {
            EntryKind::Folder
        } else {
            EntryKind::File
        },
        size: shown.len(),
        modified: modified(shown),
        hidden: name.starts_with('.') || has_hidden_attribute(&own),
        link: own.is_symlink(),
        permissions: None,
        name,
    })
}

fn modified(metadata: &Metadata) -> Option<i64> {
    let since_epoch = metadata.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
    i64::try_from(since_epoch.as_secs()).ok()
}

#[cfg(windows)]
fn has_hidden_attribute(metadata: &Metadata) -> bool {
    use std::os::windows::fs::MetadataExt as _;
    metadata.file_attributes() & HIDDEN_ATTRIBUTE != 0
}

#[cfg(not(windows))]
fn has_hidden_attribute(_: &Metadata) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::tests::TempFolder;

    #[test]
    fn lists_files_and_folders_with_their_details() {
        let folder = TempFolder::new("listing");
        fs::create_dir(folder.path().join("assets")).unwrap();
        fs::write(folder.path().join("index.html"), "hello").unwrap();
        fs::write(folder.path().join(".env"), "").unwrap();

        let mut entries = list_folder(folder.path()).unwrap();
        entries.sort_by(|a, b| a.name.cmp(&b.name));

        let summary: Vec<_> = entries
            .iter()
            .map(|e| (e.name.as_str(), e.kind, e.hidden))
            .collect();
        assert_eq!(
            summary,
            [
                (".env", EntryKind::File, true),
                ("assets", EntryKind::Folder, false),
                ("index.html", EntryKind::File, false),
            ]
        );
        assert_eq!(entries[2].size, 5);
        assert!(entries[2].modified.is_some());
    }

    #[test]
    fn a_missing_folder_is_an_error() {
        let folder = TempFolder::new("missing");
        assert!(list_folder(&folder.path().join("nope")).is_err());
    }
}
