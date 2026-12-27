//! Where a file list looks, and reading what is there.

use std::{io, path::PathBuf, sync::Arc};

use gpui_kit::SharedString;
use sluice_core::{Entry, RemotePath, list_folder};
use sluice_remote::{RemoteError, RemoteFs};

use crate::{format, strings};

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
            Self::Local(path) => format::local_path(path),
            Self::Remote(path) => path.as_str().to_owned(),
        }
    }

    /// What the folder is called: its name, or the whole of it at the top.
    #[must_use]
    pub fn name(&self) -> String {
        match self {
            Self::Local(path) => path
                .file_name()
                .map_or_else(|| self.text(), |name| name.to_string_lossy().into_owned()),
            Self::Remote(path) if path.name().is_empty() => self.text(),
            Self::Remote(path) => path.name().to_owned(),
        }
    }

    /// Whether this folder is `folder` or lies inside it.
    #[must_use]
    pub fn lies_in(&self, folder: &Place) -> bool {
        match (self, folder) {
            // Windows does not tell upper from lower case.
            (Self::Local(path), Self::Local(folder)) => {
                let small = |path: &PathBuf| PathBuf::from(path.to_string_lossy().to_lowercase());
                small(path).starts_with(small(folder))
            }
            (Self::Remote(path), Self::Remote(folder)) => path.moved(folder, folder).is_some(),
            _ => false,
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
        (Source::Local, Place::Local(folder)) => list_folder(&folder).map_err(|error| {
            if error.kind() == io::ErrorKind::NotFound {
                return Listing::Missing;
            }
            tracing::warn!(%error, "a folder of this PC cannot be read");
            Listing::Failed(strings::local_error(&error))
        }),
        (Source::Remote(files), Place::Remote(folder)) => {
            files.list(folder).await.map_err(|error| match error {
                RemoteError::NotFound => Listing::Missing,
                gone if gone.is_connection_lost() => Listing::Lost(strings::remote_error(&gone)),
                other => Listing::Failed(strings::remote_error(&other)),
            })
        }
        _ => Err(Listing::Failed(strings::FOLDER_FAILED.into())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn here(path: &str) -> Place {
        Place::Local(PathBuf::from(path))
    }

    fn there(path: &str) -> Place {
        Place::Remote(RemotePath::parse(path))
    }

    #[test]
    fn a_folder_is_called_by_its_name_and_the_top_by_itself() {
        assert_eq!(here(r"C:\site\img").name(), "img");
        assert_eq!(here(r"C:\").name(), r"C:\");
        assert_eq!(there("/srv/img").name(), "img");
        assert_eq!(there("/").name(), "/");
    }

    #[test]
    fn a_folder_lies_in_itself_and_in_those_above_but_not_in_a_namesake() {
        assert!(here(r"C:\Site\img").lies_in(&here(r"c:\site")));
        assert!(here(r"C:\site").lies_in(&here(r"C:\site")));
        assert!(!here(r"C:\site-old").lies_in(&here(r"C:\site")));
        assert!(there("/srv/img").lies_in(&there("/srv")));
        assert!(!there("/srv/img").lies_in(&there("/Srv")));
        assert!(!there("/srv").lies_in(&here("/srv")));
    }
}
