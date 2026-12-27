//! The two columns: which is which, and what passes between them.

use std::{path::PathBuf, rc::Rc};

use gpui_kit::{Pixels, Point, SharedString};
use sluice_core::{Entry, RemotePath, ServerId};

use crate::{model::Place, strings};

/// Which of the two columns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Side {
    Local,
    Remote,
}

impl Side {
    pub(super) fn other(self) -> Self {
        match self {
            Self::Local => Self::Remote,
            Self::Remote => Self::Local,
        }
    }

    pub(super) fn of(place: &Place) -> Self {
        match place {
            Place::Local(_) => Self::Local,
            Place::Remote(_) => Self::Remote,
        }
    }

    /// What the column is called: this PC, or the server it shows.
    pub(crate) fn name_or(self, server: &SharedString) -> SharedString {
        match self {
            Self::Local => strings::THIS_PC.into(),
            Self::Remote => server.clone(),
        }
    }

    pub(super) fn list_id(self) -> &'static str {
        match self {
            Self::Local => "local-files",
            Self::Remote => "remote-files",
        }
    }

    /// The id of one of the column's parts.
    pub(super) fn id(self, local: &'static str, remote: &'static str) -> &'static str {
        match self {
            Self::Local => local,
            Self::Remote => remote,
        }
    }
}

/// What is dragged out of a column.
#[derive(Debug, Clone)]
pub(super) struct Dragged {
    pub(super) from: Place,
    /// Shared, as every selected row carries all of them.
    pub(super) entries: Rc<Vec<Entry>>,
}

/// Something the user asks for in a column that concerns the whole view.
pub(super) enum Request {
    /// Copy entries of the other column into a folder of this one.
    Copy {
        from: Place,
        entries: Vec<Entry>,
        into: Place,
    },
    /// Open the selected server file in the editor.
    Edit,
    /// Give an entry of `folder` another name.
    Rename {
        folder: Place,
        from: String,
        to: String,
    },
    /// Create a folder in `folder`.
    CreateFolder { folder: Place, name: String },
    /// Upload files that came from the Explorer.
    Upload {
        paths: Vec<PathBuf>,
        into: RemotePath,
    },
    /// Menus and keys apply to this column from now on.
    Activate(Side),
    /// Show the menu of the right mouse button here.
    Menu(Point<Pixels>),
    /// Show the menu of the star of this column here.
    Star(Side, Point<Pixels>),
    /// There is no server yet: create the first one.
    NewServer,
    /// Open the form of this server.
    Manage(ServerId),
    /// Open this server.
    Connect(ServerId),
}
