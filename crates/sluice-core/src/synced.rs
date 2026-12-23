//! What was last transferred to servers that do not keep file times. Without it, everything
//! would look changed after an upload.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{RemotePath, ServerId, Stamp};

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

    /// Whether both files are still as the last transfer left them.
    #[must_use]
    pub fn unchanged(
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

        assert!(synced.unchanged(&server, &path, stamp(100), stamp(900)));
        assert!(!synced.unchanged(&server, &path, stamp(101), stamp(900)));
        assert!(!synced.unchanged(&server, &path, stamp(100), stamp(901)));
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
