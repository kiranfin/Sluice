//! What differs between the server file and the copy, for the question about a conflict.

use std::{sync::Arc, time::UNIX_EPOCH};

use sluice_core::{FileState, Stamp};

use super::{EditState, Edits};
use crate::{
    model::{Origin, Version, Versions},
    strings,
};

fn stamp(state: FileState) -> Stamp {
    let since = state.modified.duration_since(UNIX_EPOCH).ok();
    Stamp {
        size: state.size,
        modified: since.and_then(|since| i64::try_from(since.as_secs()).ok()),
    }
}

impl Edits {
    /// The server file as it is now against the text on this PC, while the two are in
    /// conflict.
    #[must_use]
    pub fn conflict_versions(&self, id: u64) -> Option<Versions> {
        let edit = self.item(id)?;
        let EditState::Conflict(Some(found)) = edit.state else {
            return None;
        };
        let files = Arc::clone(edit.files.as_ref()?);
        let folder = edit.remote.parent()?;
        Some(Versions {
            name: edit.name().to_owned(),
            place: folder.as_str().to_owned().into(),
            old: Version {
                title: strings::server_now(&edit.server_name).into(),
                stamp: Some(found),
                source: if edit.uses_root() {
                    Origin::Rooted(files, edit.remote.clone())
                } else {
                    Origin::Server(files, edit.remote.clone())
                },
            },
            new: Version {
                title: strings::YOUR_VERSION.into(),
                stamp: FileState::read(&edit.file()).map(stamp),
                source: Origin::Local(edit.file()),
            },
        })
    }
}
