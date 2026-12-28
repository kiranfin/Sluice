//! Whether the entries of an archive may be unpacked, and what they add up to.

use std::collections::HashSet;

use super::{ArchiveContents, ArchiveEntry, EntryType, ListingFormat, NAMED_ENTRIES, Refusal};

/// The parts of a path, without the empty ones and `.`.
fn parts(path: &str) -> impl Iterator<Item = &str> {
    path.split('/')
        .filter(|part| !part.is_empty() && *part != ".")
}

/// Whether a path says to go somewhere else than below the folder it is unpacked in.
fn leaves(path: &str, format: ListingFormat) -> bool {
    // Zip files made on Windows may separate with a backslash, which `unzip` follows.
    let zip = matches!(format, ListingFormat::InfoZip | ListingFormat::BusyZip);
    let separates = |letter: char| letter == '/' || (zip && letter == '\\');
    path.starts_with(separates) || path.split(separates).any(|part| part == "..")
}

/// A name with its control characters made visible, so that it can be shown.
pub(super) fn visible(name: &str) -> String {
    name.chars()
        .map(|letter| match letter {
            '\n' => '␊',
            letter if letter.is_control() => '?',
            letter => letter,
        })
        .collect()
}

/// Checks every entry and counts what there is.
pub(super) fn judge(
    entries: &[ArchiveEntry],
    format: ListingFormat,
) -> Result<ArchiveContents, Refusal> {
    for entry in entries {
        if entry.path.chars().any(char::is_control) || format.shows_control(&entry.path) {
            return Err(Refusal::ControlName(visible(&entry.path)));
        }
        if leaves(&entry.path, format) {
            return Err(Refusal::Outside(entry.path.clone()));
        }
        if entry.encrypted {
            return Err(Refusal::Encrypted);
        }
    }
    let folders = folders_of(entries)?;
    let only_folder = only_folder(entries, &folders);
    // A link is judged from where it will be, which is one folder less deep if everything
    // is in one.
    let hoisted = usize::from(only_folder.is_some());
    for entry in entries {
        check_link(entry, hoisted)?;
    }
    Ok(contents(entries, folders.len(), only_folder))
}

/// Every folder of the archive, listed or only named on the way to an entry. An entry below
/// something that is no folder is refused.
fn folders_of(entries: &[ArchiveEntry]) -> Result<HashSet<String>, Refusal> {
    let joined = |path: &str| parts(path).collect::<Vec<_>>().join("/");
    let others: HashSet<String> = entries
        .iter()
        .filter(|entry| entry.what != EntryType::Folder)
        .map(|entry| joined(&entry.path))
        .collect();
    let mut folders = HashSet::new();
    for entry in entries {
        let path = joined(&entry.path);
        let ends = path.match_indices('/').map(|(at, _)| at);
        for end in ends {
            if others.contains(&path[..end]) {
                return Err(Refusal::BelowNonFolder(entry.path.clone()));
            }
            folders.insert(path[..end].to_owned());
        }
        if entry.what == EntryType::Folder && !path.is_empty() {
            folders.insert(path);
        }
    }
    Ok(folders)
}

/// The one folder that holds everything, if there is one.
fn only_folder(entries: &[ArchiveEntry], folders: &HashSet<String>) -> Option<String> {
    let mut tops = entries.iter().filter_map(|entry| parts(&entry.path).next());
    let top = tops.next()?;
    (folders.contains(top) && tops.all(|other| other == top)).then(|| top.to_owned())
}

/// Refuses a link that leads out of the folder the entries end up in.
fn check_link(entry: &ArchiveEntry, hoisted: usize) -> Result<(), Refusal> {
    let (target, depth) = match &entry.what {
        // From the folder the link is in.
        EntryType::Link(target) => {
            let parent = parts(&entry.path).count().saturating_sub(1);
            (target, parent.saturating_sub(hoisted))
        }
        // From the top of the archive.
        EntryType::HardLink(target) => (target, 0),
        EntryType::File | EntryType::Folder => return Ok(()),
    };
    let stays = !target.starts_with('/')
        && parts(target)
            .try_fold(depth, |depth, part| {
                if part == ".." {
                    depth.checked_sub(1)
                } else {
                    Some(depth + 1)
                }
            })
            .is_some();
    if stays {
        Ok(())
    } else {
        Err(Refusal::LinkOutside {
            link: entry.path.clone(),
            target: visible(target),
        })
    }
}

fn contents(
    entries: &[ArchiveEntry],
    folders: usize,
    only_folder: Option<String>,
) -> ArchiveContents {
    let files = entries
        .iter()
        .filter(|entry| entry.what != EntryType::Folder);
    let named = entries.iter().filter_map(|entry| {
        let path = parts(&entry.path).collect::<Vec<_>>().join("/");
        let slash = if entry.what == EntryType::Folder {
            "/"
        } else {
            ""
        };
        (!path.is_empty()).then(|| format!("{path}{slash}"))
    });
    ArchiveContents {
        files: files.clone().count(),
        folders,
        bytes: files.map(|entry| entry.size).fold(0, u64::saturating_add),
        first: named.clone().take(NAMED_ENTRIES).collect(),
        entries: named.count(),
        only_folder,
    }
}
