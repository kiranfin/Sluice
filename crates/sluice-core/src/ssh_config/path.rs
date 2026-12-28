//! Paths and patterns as the configuration writes them.

use std::path::{Path, PathBuf};

use super::SshFiles;

/// `~` stands for the home folder, and a relative path is meant from `base`.
pub(super) fn expand(text: &str, home: &Path, base: &Path) -> PathBuf {
    let in_home = text
        .strip_prefix('~')
        .filter(|rest| rest.is_empty() || rest.starts_with(['/', '\\']));
    let (mut path, rest) = match in_home {
        Some(rest) => (home.to_owned(), rest),
        None if is_absolute(text) => return PathBuf::from(text),
        None => (base.to_owned(), text),
    };
    path.extend(rest.split(['/', '\\']).filter(|part| !part.is_empty()));
    path
}

fn is_absolute(text: &str) -> bool {
    text.starts_with(['/', '\\']) || text.as_bytes().get(1) == Some(&b':')
}

/// The files a path names whose last part may hold `*` and `?`, in the order of their names.
pub(super) fn glob(path: &Path, files: &dyn SshFiles) -> Vec<PathBuf> {
    let name = path.file_name().and_then(|name| name.to_str());
    let (Some(folder), Some(pattern)) = (path.parent(), name) else {
        return vec![path.to_owned()];
    };
    if !pattern.contains(['*', '?']) {
        return vec![path.to_owned()];
    }
    // A folder that is not there holds nothing.
    let mut names = files.list(folder).unwrap_or_default();
    names
        .retain(|name| fits(pattern, name) && (pattern.starts_with('.') || !name.starts_with('.')));
    names.sort();
    names.into_iter().map(|name| folder.join(name)).collect()
}

/// Whether `text` fits a pattern where `*` stands for anything and `?` for one character.
pub(super) fn fits(pattern: &str, text: &str) -> bool {
    let pattern: Vec<char> = pattern.chars().collect();
    let text: Vec<char> = text.chars().collect();
    let (mut at, mut read) = (0, 0);
    // Where to go on if what follows the last `*` does not fit after all.
    let mut retry = None;
    while read < text.len() {
        match pattern.get(at) {
            Some('*') => {
                retry = Some((at, read));
                at += 1;
            }
            Some(&c) if c == '?' || c == text[read] => {
                at += 1;
                read += 1;
            }
            _ => match retry {
                Some((star, from)) => {
                    retry = Some((star, from + 1));
                    at = star + 1;
                    read = from + 1;
                }
                None => return false,
            },
        }
    }
    pattern[at..].iter().all(|&c| c == '*')
}
