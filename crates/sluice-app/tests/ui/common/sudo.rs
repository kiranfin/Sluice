//! The `sudo` of an invented server: which files only root may touch, which password it asks
//! for and whom it refuses.

use std::{
    collections::HashSet,
    sync::{Arc, Mutex},
};

use sluice_remote::{Job, NoRoot, RemoteError, Writing};

/// The password one connection keeps.
pub type Word = Arc<Mutex<Option<String>>>;

#[derive(Default)]
pub struct Sudo {
    /// Paths the account may not read.
    pub unreadable: Mutex<HashSet<String>>,
    /// Paths the account may not write.
    pub unwritable: Mutex<HashSet<String>>,
    /// What it asks for; `None` runs without a password.
    pub password: Mutex<Option<String>>,
    /// It runs nothing, for this reason.
    pub refuses: Mutex<Option<NoRoot>>,
}

impl Sudo {
    /// Only root may read and write `path`, which `sudo` does for `password`.
    pub fn lock(&self, path: &str, password: &str) {
        self.unreadable.lock().unwrap().insert(path.to_owned());
        self.unwritable.lock().unwrap().insert(path.to_owned());
        *self.password.lock().unwrap() = Some(password.to_owned());
    }

    /// Whether a transfer may go on: as the account, or as root if it asks for that.
    pub fn check(&self, job: &Job, word: &Word) -> Result<(), RemoteError> {
        let (path, closed, root) = match job {
            Job::Upload { to, writing, .. } => (to, &self.unwritable, *writing == Writing::Root),
            Job::Download { from, root, .. } => (from, &self.unreadable, *root),
        };
        if root {
            return self.enter(word);
        }
        if closed.lock().unwrap().contains(path.as_str()) {
            return Err(RemoteError::PermissionDenied);
        }
        Ok(())
    }

    /// Runs something as root, or says why not. A wrong password is forgotten.
    pub fn enter(&self, word: &Word) -> Result<(), RemoteError> {
        if let Some(reason) = *self.refuses.lock().unwrap() {
            return Err(RemoteError::NoRoot(reason));
        }
        let Some(asked) = self.password.lock().unwrap().clone() else {
            return Ok(());
        };
        let mut word = word.lock().unwrap();
        match word.as_deref() {
            None => Err(RemoteError::NeedsRootPassword { rejected: false }),
            Some(given) if given == asked => Ok(()),
            Some(_) => {
                *word = None;
                Err(RemoteError::NeedsRootPassword { rejected: true })
            }
        }
    }
}
