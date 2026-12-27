//! Where a file list looks, and reading what is there.

use std::{io, path::PathBuf, sync::Arc};

use gpui_kit::SharedString;
use sluice_core::{Entry, RemotePath, list_folder};
use sluice_remote::{RemoteError, RemoteFs};

use crate::strings;

/// A folder of this PC or of the server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Place {
    /// On this PC.
    Local(PathBuf),
    /// On the server.
    Remote(RemotePath),
}

impl Place {
    /// The folder `name` inside this one.
    #[must_use]
    pub fn child(&self, name: &str) -> Option<Self> {
        match self {
            Self::Local(folder) => Some(Self::Local(folder.join(name))),
            Self::Remote(folder) => folder.join(name).map(Self::Remote),
        }
    }

    /// As a person writes it.
    #[must_use]
    pub fn text(&self) -> String {
        match self {
            Self::Local(path) => path.display().to_string(),
            Self::Remote(path) => path.as_str().to_owned(),
        }
    }

    /// The folder above.
    #[must_use]
    pub fn parent(&self) -> Option<Self> {
        match self {
            Self::Local(folder) => folder.parent().map(|up| Self::Local(up.to_owned())),
            Self::Remote(folder) => folder.parent().map(Self::Remote),
        }
    }
}

/// Where a column reads from.
#[derive(Clone)]
pub enum Source {
    /// The disks of this PC.
    Local,
    /// A connected server.
    Remote(Arc<dyn RemoteFs>),
}

/// State of the listing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Listing {
    /// Nothing to show, for example before a connection.
    Idle,
    /// Asked, not yet answered.
    Loading,
    /// The entries are current.
    Ready,
    /// There is no such folder (yet).
    Missing,
    /// The folder could not be read; the text is for the user.
    Failed(SharedString),
    /// It could not be read because the connection is gone.
    Lost(SharedString),
}

/// What reading a folder gave: its entries, or the state the list is in instead.
pub(super) type Found = Result<Vec<Entry>, Listing>;

/// Reads `place` from `source`. Blocks for local folders, so it belongs in the background.
pub(super) async fn read(source: Source, place: Place) -> Found {
    match (source, place) {
        (Source::Local, Place::Local(folder)) => {
            list_folder(&folder).map_err(|error| match error.kind() {
                io::ErrorKind::NotFound => Listing::Missing,
                _ => Listing::Failed(strings::local_error(&error)),
            })
        }
        (Source::Remote(files), Place::Remote(folder)) => {
            files.list(folder).await.map_err(|error| match error {
                RemoteError::NotFound => Listing::Missing,
                gone @ RemoteError::Disconnected => Listing::Lost(strings::remote_error(&gone)),
                other => Listing::Failed(strings::remote_error(&other)),
            })
        }
        _ => Err(Listing::Failed(strings::FOLDER_FAILED.into())),
    }
}
