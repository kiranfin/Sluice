//! The files behind the versions: `versions.json` and the folder `versions` beside it.
//! Several instances share them, so the list only changes under its lock.

use std::{
    collections::HashSet,
    fs::{self, File},
    io::{self, Read as _},
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use super::{KeptVersion, VersionList, VersionRules};
use crate::{ServerId, Store, unique_id};

const LIST: &str = "versions.json";
const FOLDER: &str = "versions";
/// The ending of a content that is still being written.
const UNFINISHED: &str = "part";
/// After this a content that was never finished is nobody's any more.
const ABANDONED: Duration = Duration::from_hours(24);
const COMPARED: usize = 64 * 1024;

/// The earlier versions in the data folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Vault {
    store: Store,
}

/// A content that is being written. It goes away unless it is kept.
pub struct Draft {
    path: PathBuf,
}

impl Draft {
    /// Where to write it.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for Draft {
    fn drop(&mut self) {
        // Kept drafts have moved away; what cannot be removed is removed later.
        let _ = fs::remove_file(&self.path);
    }
}

/// What a written content was, before an upload replaced it.
#[derive(Debug, Clone, Copy)]
pub struct Replaced<'a> {
    /// The server it was on.
    pub server: &'a ServerId,
    /// Where it was there.
    pub path: &'a str,
    /// When the server said it was last changed.
    pub modified: Option<i64>,
}

impl Vault {
    /// The versions of the data folder of `store`.
    #[must_use]
    pub fn new(store: Store) -> Self {
        Self { store }
    }

    fn folder(&self) -> PathBuf {
        self.store.folder().join(FOLDER)
    }

    /// Room for a new content.
    ///
    /// # Errors
    ///
    /// Fails if the folder cannot be made.
    pub fn draft(&self) -> io::Result<Draft> {
        fs::create_dir_all(self.folder())?;
        let name = format!("{}.{UNFINISHED}", unique_id());
        Ok(Draft {
            path: self.folder().join(name),
        })
    }

    /// Takes a finished draft into the list and drops what no longer fits `rules`. A content
    /// the newest version already holds is not kept twice.
    ///
    /// # Errors
    ///
    /// Fails if the content or the list cannot be written.
    pub fn keep(&self, draft: &Draft, old: Replaced<'_>, rules: VersionRules) -> io::Result<()> {
        let size = fs::metadata(&draft.path)?.len();
        let list = self.list()?;
        let newest = list.of(old.server, old.path).next();
        let double = newest
            .filter(|one| one.size == size && same_content(&draft.path, &self.content(one)))
            .map(|one| one.file.clone());
        // So that restoring brings back the time the server had, too.
        if let Some(time) = old.modified.and_then(moment) {
            File::options()
                .write(true)
                .open(&draft.path)?
                .set_modified(time)?;
        }
        let version = KeptVersion {
            file: unique_id(),
            server: old.server.clone(),
            path: old.path.to_owned(),
            size,
            modified: old.modified,
            replaced: now(),
        };
        self.add(draft, version, double.as_deref(), rules)
    }

    fn add(
        &self,
        draft: &Draft,
        version: KeptVersion,
        double: Option<&str>,
        rules: VersionRules,
    ) -> io::Result<()> {
        let mut moved = Ok(());
        let mut dropped = Vec::new();
        let target = self.folder().join(&version.file);
        self.store
            .update(LIST, |list: &mut VersionList| {
                // Under the lock, so that tidying never takes it for a stray file.
                moved = fs::rename(&draft.path, &target);
                if moved.is_ok() {
                    dropped.extend(double.and_then(|file| list.take(file)));
                    dropped.extend(list.add(version, rules));
                }
            })
            .map_err(io::Error::other)?;
        moved?;
        for one in dropped {
            // What cannot be removed now is a stray, which tidying takes at the next start.
            let _ = fs::remove_file(self.content(&one));
        }
        Ok(())
    }

    /// What is kept.
    ///
    /// # Errors
    ///
    /// Fails if the list cannot be read or understood.
    pub fn list(&self) -> io::Result<VersionList> {
        self.store.load(LIST).map_err(io::Error::other)
    }

    /// Where the content of a version lies.
    #[must_use]
    pub fn content(&self, version: &KeptVersion) -> PathBuf {
        self.folder().join(&version.file)
    }

    /// Forgets all versions, also where the list is damaged.
    ///
    /// # Errors
    ///
    /// Fails if the list or a content cannot be removed.
    pub fn clear(&self) -> io::Result<()> {
        self.store
            .save(LIST, &VersionList::default())
            .map_err(io::Error::other)?;
        let Ok(found) = fs::read_dir(self.folder()) else {
            return Ok(());
        };
        for file in found {
            let file = file?.path();
            // One that is being written belongs to a running upload.
            if file.extension().is_none_or(|end| end != UNFINISHED) {
                fs::remove_file(file)?;
            }
        }
        Ok(())
    }

    /// Removes contents the list does not know, which a crash can leave behind.
    ///
    /// # Errors
    ///
    /// Fails if the list cannot be read. Nothing is removed then.
    pub fn tidy(&self) -> io::Result<()> {
        if !self.folder().is_dir() {
            return Ok(());
        }
        self.store
            .update(LIST, |list: &mut VersionList| self.remove_strays(list))
            .map(drop)
            .map_err(io::Error::other)
    }

    fn remove_strays(&self, list: &VersionList) {
        let Ok(found) = fs::read_dir(self.folder()) else {
            return;
        };
        let strays: HashSet<PathBuf> = found
            .filter_map(Result::ok)
            .filter(|file| {
                let name = file.file_name();
                let unfinished = Path::new(&name)
                    .extension()
                    .is_some_and(|end| end == UNFINISHED);
                if unfinished {
                    let age = file.metadata().and_then(|about| about.modified());
                    age.is_ok_and(|at| at.elapsed().is_ok_and(|age| age > ABANDONED))
                } else {
                    name.to_str().is_none_or(|name| !list.contains(name))
                }
            })
            .map(|file| file.path())
            .collect();
        for stray in strays {
            // What stays is tried again at the next start.
            let _ = fs::remove_file(stray);
        }
    }
}

fn moment(seconds: i64) -> Option<SystemTime> {
    let seconds = u64::try_from(seconds).ok()?;
    UNIX_EPOCH.checked_add(Duration::from_secs(seconds))
}

fn now() -> i64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.map_or(0, |since| {
        i64::try_from(since.as_secs()).unwrap_or(i64::MAX)
    })
}

/// Whether two files of the same size hold the same. A file that cannot be read is not the
/// same, so that the new content is kept.
fn same_content(one: &Path, other: &Path) -> bool {
    let compare = || -> io::Result<bool> {
        let (mut one, mut other) = (File::open(one)?, File::open(other)?);
        let (mut left, mut right) = (vec![0; COMPARED], vec![0; COMPARED]);
        loop {
            let read = one.read(&mut left)?;
            if read == 0 {
                return Ok(other.read(&mut right)? == 0);
            }
            other.read_exact(&mut right[..read])?;
            if left[..read] != right[..read] {
                return Ok(false);
            }
        }
    };
    compare().unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::tests::TempFolder;

    fn vault(folder: &TempFolder) -> Vault {
        Vault::new(Store::new(folder.path().to_owned()))
    }

    fn keep(vault: &Vault, content: &str, rules: VersionRules) {
        let draft = vault.draft().unwrap();
        fs::write(draft.path(), content).unwrap();
        let server = ServerId("web".into());
        let old = Replaced {
            server: &server,
            path: "/index.html",
            modified: Some(1_700_000_000),
        };
        vault.keep(&draft, old, rules).unwrap();
    }

    /// The contents of the versions of the file, the newest first.
    fn contents(vault: &Vault) -> Vec<String> {
        let server = ServerId("web".into());
        let list = vault.list().unwrap();
        list.of(&server, "/index.html")
            .map(|one| fs::read_to_string(vault.content(one)).unwrap())
            .collect()
    }

    fn files(vault: &Vault) -> usize {
        fs::read_dir(vault.folder()).map_or(0, Iterator::count)
    }

    #[test]
    fn a_kept_content_is_listed_with_the_time_the_server_had() {
        let folder = TempFolder::new("vault-keep");
        let vault = vault(&folder);

        keep(&vault, "first", VersionRules::default());

        assert_eq!(contents(&vault), ["first"]);
        let list = vault.list().unwrap();
        let server = ServerId("web".into());
        let one = list.of(&server, "/index.html").next().unwrap();
        let time = fs::metadata(vault.content(one)).unwrap().modified();
        assert_eq!(time.unwrap(), moment(1_700_000_000).unwrap());
        assert_eq!(files(&vault), 1, "the draft has moved");
    }

    #[test]
    fn the_same_content_is_not_kept_twice_in_a_row() {
        let folder = TempFolder::new("vault-twice");
        let vault = vault(&folder);
        let rules = VersionRules::default();

        keep(&vault, "first", rules);
        keep(&vault, "first", rules);
        keep(&vault, "other", rules);
        keep(&vault, "first", rules);

        assert_eq!(contents(&vault), ["first", "other", "first"]);
        assert_eq!(files(&vault), 3);
    }

    #[test]
    fn a_dropped_version_takes_its_content_along() {
        let folder = TempFolder::new("vault-drop");
        let vault = vault(&folder);
        let rules = VersionRules {
            per_file: 1,
            ..VersionRules::default()
        };

        keep(&vault, "first", rules);
        keep(&vault, "second", rules);

        assert_eq!(contents(&vault), ["second"]);
        assert_eq!(files(&vault), 1);
    }

    #[test]
    fn a_draft_that_is_not_kept_leaves_nothing() {
        let folder = TempFolder::new("vault-draft");
        let vault = vault(&folder);

        let draft = vault.draft().unwrap();
        fs::write(draft.path(), "half").unwrap();
        drop(draft);

        assert_eq!(files(&vault), 0);
    }

    #[test]
    fn clearing_forgets_everything_also_with_a_damaged_list() {
        let folder = TempFolder::new("vault-clear");
        let vault = vault(&folder);
        keep(&vault, "first", VersionRules::default());
        fs::write(folder.path().join(LIST), "{oops").unwrap();
        assert!(vault.list().is_err());

        vault.clear().unwrap();

        assert!(vault.list().unwrap().is_empty());
        assert_eq!(files(&vault), 0);
    }

    #[test]
    fn tidying_removes_strays_but_not_what_is_being_written() {
        let folder = TempFolder::new("vault-tidy");
        let vault = vault(&folder);
        keep(&vault, "first", VersionRules::default());
        fs::write(vault.folder().join("stray"), "x").unwrap();
        let running = vault.draft().unwrap();
        fs::write(running.path(), "half").unwrap();

        vault.tidy().unwrap();

        assert_eq!(contents(&vault), ["first"]);
        assert_eq!(files(&vault), 2);
    }
}
