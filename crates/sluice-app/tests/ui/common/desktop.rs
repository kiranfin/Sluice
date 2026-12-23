//! What stands in for the programs of this PC: a recycle bin and an editor that only take
//! notes.

use std::{
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
};

use sluice_app::services::{Editor, RecycleBin};
use sluice_core::Launch;

/// Remembers what was thrown away and removes it from the test's folder.
#[derive(Default)]
pub struct FakeBin(pub Mutex<Vec<PathBuf>>);

impl RecycleBin for FakeBin {
    fn discard(&self, path: &Path) -> Result<(), String> {
        self.0.lock().unwrap().push(path.to_owned());
        fs::remove_file(path).map_err(|error| error.to_string())
    }
}

/// Starts nothing and remembers what it was asked to open.
#[derive(Default)]
pub struct FakeEditor(pub Mutex<Vec<(PathBuf, Launch)>>);

impl Editor for FakeEditor {
    fn open(&self, file: &Path, launch: &Launch) -> Result<(), String> {
        let mut opened = self.0.lock().unwrap();
        opened.push((file.to_owned(), launch.clone()));
        Ok(())
    }
}
