//! JSON files in the data folder. Several running instances may share it, so every file is
//! read and written under a lock of its own.

use std::{
    fs::{self, File, TryLockError},
    io::{self, Write as _},
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant},
};

use serde::{Serialize, de::DeserializeOwned};

/// How long another instance may take to read or write a file.
const LOCK_LIMIT: Duration = Duration::from_secs(2);
const LOCK_PAUSE: Duration = Duration::from_millis(10);

/// Why a data file could not be used.
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    /// Reading failed.
    #[error("{file} could not be read: {source}")]
    Read {
        /// File name.
        file: &'static str,
        /// Cause.
        source: io::Error,
    },
    /// The content is not what Sluice wrote.
    #[error("{file} is damaged: {source}")]
    Damaged {
        /// File name.
        file: &'static str,
        /// Cause.
        source: serde_json::Error,
    },
    /// Another instance did not let go of the file.
    #[error("{file} is in use")]
    Busy {
        /// File name.
        file: &'static str,
    },
    /// Writing failed.
    #[error("{file} could not be saved: {source}")]
    Write {
        /// File name.
        file: &'static str,
        /// Cause.
        source: io::Error,
    },
}

/// The data folder of Sluice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Store {
    folder: PathBuf,
}

impl Store {
    /// A store in `folder`, which is created with the first save.
    #[must_use]
    pub fn new(folder: PathBuf) -> Self {
        Self { folder }
    }

    /// The folder itself.
    #[must_use]
    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// Reads `file`; a file that does not exist yet yields the default value.
    ///
    /// # Errors
    ///
    /// Fails for a file that exists but cannot be read or understood. The caller must not
    /// overwrite it then.
    pub fn load<T: DeserializeOwned + Default>(&self, file: &'static str) -> Result<T, StoreError> {
        // Without the folder there is nothing to read and nobody to wait for.
        if !self.folder.is_dir() {
            return Ok(T::default());
        }
        let _lock = self.lock(file)?;
        self.read(file)
    }

    /// Replaces `file` as a whole, so that a crash never leaves half of it.
    ///
    /// # Errors
    ///
    /// Fails if the folder or the file cannot be written.
    pub fn save<T: Serialize>(&self, file: &'static str, value: &T) -> Result<(), StoreError> {
        let _lock = self.lock(file)?;
        self.write(file, value)
    }

    /// Changes `file` as it is on disk now, so that what another instance wrote is kept.
    /// Returns what the file holds afterwards.
    ///
    /// # Errors
    ///
    /// Fails like [`Self::load`] and [`Self::save`]. A file that cannot be understood stays
    /// as it is.
    pub fn update<T>(
        &self,
        file: &'static str,
        change: impl FnOnce(&mut T),
    ) -> Result<T, StoreError>
    where
        T: Serialize + DeserializeOwned + Default + Clone + PartialEq,
    {
        let _lock = self.lock(file)?;
        let before: T = self.read(file)?;
        let mut after = before.clone();
        change(&mut after);
        if after != before {
            self.write(file, &after)?;
        }
        Ok(after)
    }

    /// Holds `file` for this instance until the returned handle is dropped.
    fn lock(&self, file: &'static str) -> Result<File, StoreError> {
        let open = || -> io::Result<File> {
            fs::create_dir_all(&self.folder)?;
            let mut options = File::options();
            options.create(true).truncate(false).write(true);
            options.open(self.folder.join(format!("{file}.lock")))
        };
        let lock = open().map_err(|source| StoreError::Write { file, source })?;
        let started = Instant::now();
        loop {
            match lock.try_lock() {
                Ok(()) => return Ok(lock),
                Err(TryLockError::WouldBlock) if started.elapsed() < LOCK_LIMIT => {
                    thread::sleep(LOCK_PAUSE);
                }
                Err(TryLockError::WouldBlock) => return Err(StoreError::Busy { file }),
                Err(TryLockError::Error(source)) => {
                    return Err(StoreError::Write { file, source });
                }
            }
        }
    }

    fn read<T: DeserializeOwned + Default>(&self, file: &'static str) -> Result<T, StoreError> {
        let text = match fs::read_to_string(self.folder.join(file)) {
            Ok(text) => text,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(T::default()),
            Err(source) => return Err(StoreError::Read { file, source }),
        };
        serde_json::from_str(&text).map_err(|source| StoreError::Damaged { file, source })
    }

    fn write<T: Serialize>(&self, file: &'static str, value: &T) -> Result<(), StoreError> {
        let write = || -> io::Result<()> {
            let text = serde_json::to_string_pretty(value)?;
            let temporary = self.folder.join(format!("{file}.new"));
            let mut handle = File::create(&temporary)?;
            handle.write_all(text.as_bytes())?;
            // Without this a power cut can leave an empty file under the real name.
            handle.sync_all()?;
            drop(handle);
            fs::rename(&temporary, self.folder.join(file))
        };
        write().map_err(|source| StoreError::Write { file, source })
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::Settings;

    /// A folder below the system temp folder, removed when dropped.
    pub(crate) struct TempFolder(PathBuf);

    impl TempFolder {
        pub(crate) fn new(label: &str) -> Self {
            let id = crate::ServerId::new().0;
            let path = std::env::temp_dir().join(format!("sluice-{label}-{id}"));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        pub(crate) fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempFolder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_missing_file_is_the_default() {
        let folder = TempFolder::new("store-missing");
        let store = Store::new(folder.path().join("not-yet"));
        let settings: Settings = store.load("settings.json").unwrap();
        assert_eq!(settings, Settings::default());
    }

    #[test]
    fn what_was_saved_comes_back() {
        let folder = TempFolder::new("store-roundtrip");
        let store = Store::new(folder.path().to_owned());
        let settings = Settings {
            show_hidden: true,
            ..Settings::default()
        };
        store.save("settings.json", &settings).unwrap();
        assert_eq!(store.load::<Settings>("settings.json").unwrap(), settings);
    }

    #[test]
    fn a_damaged_file_is_reported_and_left_alone() {
        let folder = TempFolder::new("store-damaged");
        fs::write(folder.path().join("settings.json"), "{oops").unwrap();
        let store = Store::new(folder.path().to_owned());

        let result = store.load::<Settings>("settings.json");

        assert!(matches!(result, Err(StoreError::Damaged { .. })));
        let kept = fs::read_to_string(folder.path().join("settings.json")).unwrap();
        assert_eq!(kept, "{oops");
    }

    #[test]
    fn a_change_is_made_to_what_is_on_disk_now() {
        let folder = TempFolder::new("store-update");
        let ours = Store::new(folder.path().to_owned());
        let theirs = ours.clone();
        theirs
            .update::<Settings>("settings.json", |settings| settings.show_hidden = true)
            .unwrap();

        let both = ours
            .update::<Settings>("settings.json", |settings| {
                settings.layout.sidebar_narrow = true;
            })
            .unwrap();

        assert!(both.show_hidden && both.layout.sidebar_narrow);
        assert_eq!(ours.load::<Settings>("settings.json").unwrap(), both);
    }

    #[test]
    fn a_damaged_file_is_not_changed() {
        let folder = TempFolder::new("store-update-damaged");
        fs::write(folder.path().join("settings.json"), "{oops").unwrap();
        let store = Store::new(folder.path().to_owned());

        let result = store.update::<Settings>("settings.json", |settings| {
            settings.show_hidden = true;
        });

        assert!(matches!(result, Err(StoreError::Damaged { .. })));
        let kept = fs::read_to_string(folder.path().join("settings.json")).unwrap();
        assert_eq!(kept, "{oops");
    }

    #[test]
    fn a_save_that_was_cut_off_leaves_the_file_as_it_was() {
        let folder = TempFolder::new("store-cut-off");
        let store = Store::new(folder.path().to_owned());
        let mut settings = Settings {
            show_hidden: true,
            ..Settings::default()
        };
        store.save("settings.json", &settings).unwrap();
        // What a killed Sluice leaves behind: half of the new content, not yet renamed.
        fs::write(folder.path().join("settings.json.new"), "{\"show_h").unwrap();

        assert_eq!(store.load::<Settings>("settings.json").unwrap(), settings);
        settings.show_hidden = false;
        store.save("settings.json", &settings).unwrap();
        assert_eq!(store.load::<Settings>("settings.json").unwrap(), settings);
    }

    #[test]
    fn a_file_held_by_another_instance_is_waited_for_and_then_given_up() {
        let folder = TempFolder::new("store-busy");
        let store = Store::new(folder.path().to_owned());
        let held = store.lock("settings.json").unwrap();

        let result = store.load::<Settings>("settings.json");

        assert!(matches!(result, Err(StoreError::Busy { .. })));
        drop(held);
        assert!(store.load::<Settings>("settings.json").is_ok());
    }
}
