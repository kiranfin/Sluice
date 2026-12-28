//! A folder watcher that only reports what a test says was saved.

use std::{
    any::Any,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, Weak},
};

use sluice_app::services::{Changes, FolderWatcher};

struct Watch {
    folders: Vec<PathBuf>,
    changes: Changes,
    /// Gone once the app has dropped the guard.
    held: Weak<()>,
}

/// Remembers what is watched.
#[derive(Default)]
pub struct FakeWatcher(Mutex<Vec<Watch>>);

impl FakeWatcher {
    /// The folders that are watched right now.
    pub fn watching(&self) -> Vec<PathBuf> {
        let watches = self.0.lock().unwrap();
        let held = watches.iter().filter(|watch| watch.held.strong_count() > 0);
        held.flat_map(|watch| watch.folders.clone()).collect()
    }

    fn report(&self, path: &Path, say: impl Fn(&Changes)) {
        for watch in &*self.0.lock().unwrap() {
            let covers = watch.folders.iter().any(|one| path.starts_with(one));
            if covers && watch.held.strong_count() > 0 {
                say(&watch.changes);
            }
        }
    }

    /// Reports a written file, as Windows does.
    pub fn saved(&self, path: &Path) {
        self.report(path, |changes| changes.touched(path.to_owned(), false));
    }

    /// Reports a file or folder that was created or moved there.
    pub fn appeared(&self, path: &Path) {
        self.report(path, |changes| changes.touched(path.to_owned(), true));
    }

    /// Reports that reports were dropped.
    pub fn lost(&self, folder: &Path) {
        self.report(folder, Changes::lost);
    }
}

impl FolderWatcher for FakeWatcher {
    fn watch(&self, folders: &[PathBuf], changes: Changes) -> Result<Box<dyn Any + Send>, String> {
        let guard = Arc::new(());
        self.0.lock().unwrap().push(Watch {
            folders: folders.to_vec(),
            changes,
            held: Arc::downgrade(&guard),
        });
        Ok(Box::new(guard))
    }
}
