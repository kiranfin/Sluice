//! Earlier versions of server files that uploads have replaced: which of them are kept on this
//! PC, and which go when there are too many.

mod vault;

use serde::{Deserialize, Serialize};

use crate::ServerId;

pub use vault::{Draft, Replaced, Vault};

const MEGABYTE: u64 = 1024 * 1024;

/// What the user allows the kept versions to take.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct VersionRules {
    /// Whether anything is kept at all.
    pub keep: bool,
    /// Versions of one file.
    pub per_file: u32,
    /// Larger files are replaced without a version.
    pub largest_mb: u32,
    /// All versions together.
    pub total_mb: u32,
}

impl Default for VersionRules {
    fn default() -> Self {
        Self {
            keep: true,
            per_file: 10,
            largest_mb: 20,
            total_mb: 1024,
        }
    }
}

impl VersionRules {
    /// The largest file a version is kept of, in bytes.
    #[must_use]
    pub fn largest(&self) -> u64 {
        u64::from(self.largest_mb) * MEGABYTE
    }

    fn total(self) -> u64 {
        u64::from(self.total_mb) * MEGABYTE
    }
}

/// One kept version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeptVersion {
    /// Name of its content in the folder of the versions, never a name of the server.
    pub file: String,
    /// The server the file is on.
    pub server: ServerId,
    /// Where it is there.
    pub path: String,
    /// Size of the content.
    pub size: u64,
    /// When the server said this content was last changed.
    pub modified: Option<i64>,
    /// When an upload replaced it, in seconds since 1970.
    pub replaced: i64,
}

impl KeptVersion {
    fn is_of(&self, server: &ServerId, path: &str) -> bool {
        self.server == *server && self.path == path
    }
}

/// Everything in `versions.json`, the oldest first.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct VersionList {
    versions: Vec<KeptVersion>,
}

impl VersionList {
    /// The versions of one file, the newest first.
    pub fn of<'a>(
        &'a self,
        server: &'a ServerId,
        path: &'a str,
    ) -> impl Iterator<Item = &'a KeptVersion> {
        let fits = move |one: &&KeptVersion| one.is_of(server, path);
        self.versions.iter().rev().filter(fits)
    }

    /// How many versions there are.
    #[must_use]
    pub fn len(&self) -> usize {
        self.versions.len()
    }

    /// Whether nothing is kept.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.versions.is_empty()
    }

    /// The bytes of all of them.
    #[must_use]
    pub fn size(&self) -> u64 {
        self.versions.iter().map(|one| one.size).sum()
    }

    fn contains(&self, file: &str) -> bool {
        self.versions.iter().any(|one| one.file == file)
    }

    fn take(&mut self, file: &str) -> Option<KeptVersion> {
        let place = self.versions.iter().position(|one| one.file == file)?;
        Some(self.versions.remove(place))
    }

    /// Adds the newest version and gives back those that no longer fit, the oldest first.
    fn add(&mut self, version: KeptVersion, rules: VersionRules) -> Vec<KeptVersion> {
        let (server, path) = (version.server.clone(), version.path.clone());
        let newest = version.file.clone();
        self.versions.push(version);
        let mut dropped = Vec::new();
        let per_file = usize::try_from(rules.per_file.max(1)).unwrap_or(usize::MAX);
        let mut spare = self.of(&server, &path).count().saturating_sub(per_file);
        self.versions.retain(|one| {
            let goes = spare > 0 && one.is_of(&server, &path);
            if goes {
                spare -= 1;
                dropped.push(one.clone());
            }
            !goes
        });
        let mut size = self.size();
        while size > rules.total() {
            let Some(oldest) = self.versions.first().filter(|one| one.file != newest) else {
                break;
            };
            size -= oldest.size;
            dropped.push(self.versions.remove(0));
        }
        dropped
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn version(file: &str, path: &str, megabytes: u64) -> KeptVersion {
        KeptVersion {
            file: file.into(),
            server: ServerId("web".into()),
            path: path.into(),
            size: megabytes * MEGABYTE,
            modified: Some(1),
            replaced: 2,
        }
    }

    fn files(versions: &[KeptVersion]) -> Vec<&str> {
        versions.iter().map(|one| one.file.as_str()).collect()
    }

    #[test]
    fn the_oldest_of_a_file_go_when_there_are_too_many() {
        let rules = VersionRules {
            per_file: 2,
            ..VersionRules::default()
        };
        let mut list = VersionList::default();
        assert_eq!(list.add(version("a", "/one", 1), rules), []);
        assert_eq!(list.add(version("x", "/other", 1), rules), []);
        assert_eq!(list.add(version("b", "/one", 1), rules), []);

        let dropped = list.add(version("c", "/one", 1), rules);

        assert_eq!(files(&dropped), ["a"]);
        let web = ServerId("web".into());
        let kept: Vec<&str> = list.of(&web, "/one").map(|one| one.file.as_str()).collect();
        assert_eq!(kept, ["c", "b"], "the newest first");
        assert_eq!(list.len(), 3);
    }

    #[test]
    fn the_oldest_of_all_go_when_they_take_too_much_room() {
        let rules = VersionRules {
            total_mb: 10,
            ..VersionRules::default()
        };
        let mut list = VersionList::default();
        list.add(version("a", "/one", 4), rules);
        list.add(version("b", "/two", 4), rules);

        let dropped = list.add(version("c", "/three", 8), rules);

        assert_eq!(files(&dropped), ["a", "b"]);
        assert_eq!(list.size(), 8 * MEGABYTE);
    }

    #[test]
    fn the_newest_stays_even_if_it_alone_is_too_much() {
        let rules = VersionRules {
            total_mb: 1,
            ..VersionRules::default()
        };
        let mut list = VersionList::default();

        assert_eq!(list.add(version("a", "/one", 5), rules), []);
        assert_eq!(list.len(), 1);
    }

    #[test]
    fn the_same_path_on_another_server_is_another_file() {
        let mut list = VersionList::default();
        list.add(version("a", "/one", 1), VersionRules::default());

        assert_eq!(list.of(&ServerId("db".into()), "/one").count(), 0);
    }
}
