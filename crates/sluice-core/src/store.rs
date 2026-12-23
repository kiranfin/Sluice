//! JSON files in the data folder.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use serde::{Serialize, de::DeserializeOwned};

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
#[derive(Debug, Clone)]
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
        let text = match fs::read_to_string(self.folder.join(file)) {
            Ok(text) => text,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(T::default()),
            Err(source) => return Err(StoreError::Read { file, source }),
        };
        serde_json::from_str(&text).map_err(|source| StoreError::Damaged { file, source })
    }

    /// Replaces `file` as a whole, so that a crash never leaves half of it.
    ///
    /// # Errors
    ///
    /// Fails if the folder or the file cannot be written.
    pub fn save<T: Serialize>(&self, file: &'static str, value: &T) -> Result<(), StoreError> {
        let write = || -> io::Result<()> {
            fs::create_dir_all(&self.folder)?;
            let text = serde_json::to_string_pretty(value)?;
            let temporary = self.folder.join(format!("{file}.new"));
            fs::write(&temporary, text)?;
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
}
