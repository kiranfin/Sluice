//! What was last transferred to servers that do not keep file times. Without it, everything
//! would look changed after an upload.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{Entry, Mark, RemotePath, ServerId, Stamp, compare};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
struct Pairing {
    local: Stamp,
    server: Stamp,
}

/// Everything in `synced.json`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Synced {
    files: BTreeMap<String, Pairing>,
}

fn key(server: &ServerId, path: &RemotePath) -> String {
    format!("{}:{}", server.0, path.as_str())
}

impl Synced {
    /// Records a finished transfer. Where the server kept the time, nothing is needed and
    /// an older record goes away. Returns whether anything changed.
    pub fn record(
        &mut self,
        server: &ServerId,
        path: &RemotePath,
        local: Stamp,
        remote: Stamp,
    ) -> bool {
        let key = key(server, path);
        if local.same_as(remote) {
            return self.files.remove(&key).is_some();
        }
        let pairing = Pairing {
            local,
            server: remote,
        };
        self.files.insert(key, pairing) != Some(pairing)
    }

    /// How `local` differs from `there`, the server entry at `path`: like [`compare`], but
    /// what the last transfer left counts as equal, whatever times the server shows.
    #[must_use]
    pub fn compare(
        &self,
        server: &ServerId,
        path: &RemotePath,
        local: &Entry,
        there: Option<&Entry>,
    ) -> Option<Mark> {
        let mark = compare(local, there)?;
        let unchanged = there
            .is_some_and(|there| self.paired(server, path, Stamp::of(local), Stamp::of(there)));
        (!unchanged).then_some(mark)
    }

    /// Whether the server file at `path` is still the one the last transfer left there, on a
    /// server that does not keep file times.
    #[must_use]
    pub fn left(&self, server: &ServerId, path: &RemotePath, remote: Stamp) -> bool {
        let known = self.files.get(&key(server, path));
        known.is_some_and(|known| known.server == remote)
    }

    /// Whether both files are still as the last transfer left them.
    #[must_use]
    pub fn paired(
        &self,
        server: &ServerId,
        path: &RemotePath,
        local: Stamp,
        remote: Stamp,
    ) -> bool {
        self.files
            .get(&key(server, path))
            .is_some_and(|known| known.local == local && known.server == remote)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stamp(modified: i64) -> Stamp {
        Stamp {
            size: 3,
            modified: Some(modified),
        }
    }

    #[test]
    fn remembers_a_transfer_whose_time_the_server_did_not_keep() {
        let (server, path) = (ServerId("a".into()), RemotePath::parse("/x"));
        let mut synced = Synced::default();

        assert!(synced.record(&server, &path, stamp(100), stamp(900)));

        assert!(synced.paired(&server, &path, stamp(100), stamp(900)));
        assert!(!synced.paired(&server, &path, stamp(101), stamp(900)));
        assert!(!synced.paired(&server, &path, stamp(100), stamp(901)));
    }

    #[test]
    fn what_the_last_transfer_left_is_not_a_difference() {
        let (server, path) = (ServerId("a".into()), RemotePath::parse("/x"));
        let local = Entry::file("x", 3, Some(100));
        let there = Entry::file("x", 3, Some(900));
        let mut synced = Synced::default();
        let mark = synced.compare(&server, &path, &local, Some(&there));
        assert_eq!(mark, Some(Mark::ServerNewer));

        synced.record(&server, &path, stamp(100), stamp(900));

        assert_eq!(synced.compare(&server, &path, &local, Some(&there)), None);
        let new = synced.compare(&server, &path, &local, None);
        assert_eq!(new, Some(Mark::New));
    }

    #[test]
    fn a_kept_time_needs_no_record_and_removes_an_old_one() {
        let (server, path) = (ServerId("a".into()), RemotePath::parse("/x"));
        let mut synced = Synced::default();
        assert!(!synced.record(&server, &path, stamp(100), stamp(100)));
        synced.record(&server, &path, stamp(100), stamp(900));

        assert!(synced.record(&server, &path, stamp(200), stamp(200)));

        assert_eq!(synced, Synced::default());
    }
}
