//! Comparing two whole folders: asking the server for its side of every folder.

mod walk;

use std::{
    collections::VecDeque,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

use sluice_core::{CompareRules, Difference, Entry, RemotePath};

use self::walk::{Sides, Visit, Walk};
use super::Skip;
use crate::{Control, Pending, RemoteError, RemoteFs};

/// How many server folders are asked for at once: enough to hide the way to the server,
/// few enough not to flood it.
const AT_ONCE: usize = 8;

/// How far a comparison has got, and the way to stop it.
#[derive(Debug, Default)]
pub struct Scan {
    folders: AtomicUsize,
    files: AtomicUsize,
    control: Control,
}

impl Scan {
    /// Stops the comparison, also while it waits for the server.
    pub fn cancel(&self) {
        self.control.cancel();
    }

    /// Folders and files looked at so far.
    #[must_use]
    pub fn seen(&self) -> (usize, usize) {
        (
            self.folders.load(Ordering::Relaxed),
            self.files.load(Ordering::Relaxed),
        )
    }
}

/// What comparing two folders found.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Comparison {
    /// What differs, ordered by path, so that a folder's content stays together.
    pub differences: Vec<Difference>,
    /// Paths that were not compared, and why.
    pub left_out: Vec<(String, Skip)>,
}

/// Compares the folder `local` of this PC with the server folder `remote`, folders in them
/// included. A missing server folder counts as empty. Links to folders are never entered.
///
/// # Errors
///
/// Fails if one of the two folders cannot be read, if the connection is lost, or with
/// [`RemoteError::Cancelled`]. A folder further down that cannot be read is left out.
pub async fn compare_tree(
    files: &dyn RemoteFs,
    local: PathBuf,
    remote: RemotePath,
    rules: &CompareRules,
    scan: &Scan,
) -> Result<Comparison, RemoteError> {
    let mut walk = Walk::new(rules, scan, local, remote);
    let mut asked = VecDeque::new();
    loop {
        while asked.len() < AT_ONCE
            && let Some(visit) = walk.next()
        {
            asked.push_back(Asked::new(files, visit));
        }
        // Answers are taken in the order of the questions; the others arrive meanwhile.
        let Some(next) = asked.pop_front() else {
            break;
        };
        let (visit, answer) = scan.control.guard(next.answer()).await??;
        walk.visit(visit, answer)?;
    }
    Ok(walk.finish())
}

/// The questions about one folder that are under way.
struct Asked {
    visit: Visit,
    linked: Option<Pending<bool>>,
    entries: Option<Pending<Vec<Entry>>>,
}

/// The server's side of one folder.
enum Answer {
    Linked,
    Unreadable,
    Entries(Vec<Entry>),
}

impl Asked {
    fn new(files: &dyn RemoteFs, visit: Visit) -> Self {
        let (folder, list) = match &visit.on {
            Sides::Both(_, folder) => (Some(folder), true),
            // Its content is not needed: it is one line, or nothing if it is a link.
            Sides::Server(folder, _) => (Some(folder), false),
            Sides::Local(_) => (None, false),
        };
        // The compared folder itself is the user's choice, wherever it leads.
        let linked = folder
            .filter(|_| !visit.is_top())
            .map(|folder| files.is_linked_folder(folder.clone()));
        let entries = folder
            .filter(|_| list)
            .map(|folder| files.list(folder.clone()));
        Self {
            visit,
            linked,
            entries,
        }
    }

    async fn answer(self) -> Result<(Visit, Answer), RemoteError> {
        let linked = match self.linked {
            Some(linked) => linked.await,
            None => Ok(false),
        };
        let entries = match (linked, self.entries) {
            (Ok(true), _) => return Ok((self.visit, Answer::Linked)),
            (Ok(false), Some(entries)) => entries.await,
            (Ok(false), None) => Ok(Vec::new()),
            (Err(error), _) => Err(error),
        };
        let top = self.visit.is_top();
        let answer = match entries {
            Ok(entries) => Answer::Entries(entries),
            Err(RemoteError::NotFound) if top => Answer::Entries(Vec::new()),
            Err(RemoteError::NotFound | RemoteError::PermissionDenied) if !top => {
                Answer::Unreadable
            }
            Err(error) => return Err(error),
        };
        Ok((self.visit, answer))
    }
}
