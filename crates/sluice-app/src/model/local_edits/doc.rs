//! A file in the editor, whether it is one of a server or one of this PC.

use std::path::Path;

use sluice_core::ServerId;

use super::{
    super::edits::{Edit, EditState, Edits, Page},
    LocalEdit, Outside,
};
use crate::{format, strings};

/// What the tabs, pages and questions of the editor read about one of its files.
#[derive(Clone, Copy)]
pub enum Doc<'a> {
    /// A server file with its copy.
    Server(&'a Edit),
    /// A file of this PC.
    Local(&'a LocalEdit),
}

impl<'a> Doc<'a> {
    /// Unique among all files of the editor.
    #[must_use]
    pub fn id(self) -> u64 {
        match self {
            Self::Server(edit) => edit.id,
            Self::Local(edit) => edit.id,
        }
    }

    /// The file name.
    #[must_use]
    pub fn name(self) -> &'a str {
        match self {
            Self::Server(edit) => edit.name(),
            Self::Local(edit) => edit.name(),
        }
    }

    /// The folder the file lies in.
    #[must_use]
    pub fn folder(self) -> String {
        match self {
            Self::Server(edit) => {
                let folder = edit.remote.parent();
                folder.map_or_else(|| "/".to_owned(), |folder| folder.as_str().to_owned())
            }
            Self::Local(edit) => format::local_path(edit.folder()),
        }
    }

    /// Where it is: the name of its server, or this PC.
    #[must_use]
    pub fn origin(self) -> &'a str {
        match self {
            Self::Server(edit) => &edit.server_name,
            Self::Local(_) => strings::THIS_PC.get(),
        }
    }

    /// Where it is and the folder it lies in.
    #[must_use]
    pub fn place(self) -> String {
        format!("{}, {}", self.origin(), self.folder())
    }

    /// The server it is on.
    #[must_use]
    pub fn server(self) -> Option<&'a ServerId> {
        match self {
            Self::Server(edit) => Some(&edit.server),
            Self::Local(_) => None,
        }
    }

    /// The file on this PC, if that is what is edited.
    #[must_use]
    pub fn local_path(self) -> Option<&'a Path> {
        match self {
            Self::Server(_) => None,
            Self::Local(edit) => Some(&edit.path),
        }
    }

    /// What the editor shows for it.
    #[must_use]
    pub fn page(self) -> Option<&'a Page> {
        match self {
            Self::Server(edit) => edit.page(),
            Self::Local(edit) => edit.page(),
        }
    }

    /// Whether the editor has it on screen, or could.
    #[must_use]
    pub fn is_shown(self) -> bool {
        match self {
            Self::Server(edit) => edit.is_shown(),
            Self::Local(edit) => edit.is_shown(),
        }
    }

    /// Whether text is kept that was typed but not saved.
    #[must_use]
    pub fn has_draft(self) -> bool {
        match self {
            Self::Server(edit) => edit.has_draft(),
            Self::Local(edit) => edit.has_draft(),
        }
    }

    /// That text.
    #[must_use]
    pub fn draft(self) -> Option<String> {
        match self {
            Self::Server(edit) => edit.draft(),
            Self::Local(edit) => edit.draft(),
        }
    }

    /// Changes whenever a text shown before was replaced from outside.
    #[must_use]
    pub fn version(self) -> u32 {
        match self {
            Self::Server(_) => 0,
            Self::Local(edit) => edit.version(),
        }
    }

    /// Whether a save is on its way.
    #[must_use]
    pub fn is_sending(self) -> bool {
        match self {
            Self::Server(edit) => edit.state == EditState::Uploading,
            Self::Local(edit) => edit.is_writing(),
        }
    }

    /// Whether saving has something to do although nothing was typed: a save that did not
    /// arrive, or a file that is gone.
    #[must_use]
    pub fn is_stuck(self) -> bool {
        match self {
            Self::Server(edit) => matches!(edit.state, EditState::Failed(_) | EditState::Held),
            Self::Local(edit) => {
                edit.failed().is_some() || matches!(edit.outside(), Some(Outside::Gone))
            }
        }
    }
}

impl Edits {
    /// A file of the editor, of a server or of this PC.
    #[must_use]
    pub fn doc(&self, id: u64) -> Option<Doc<'_>> {
        let server = self.item(id).map(Doc::Server);
        server.or_else(|| self.local(id).map(Doc::Local))
    }

    /// The files the editor has, in the order they were opened.
    #[must_use]
    pub fn shown(&self) -> Vec<Doc<'_>> {
        let server = self.items().iter().map(Doc::Server);
        let local = self.locals().iter().map(Doc::Local);
        let mut shown: Vec<Doc> = server.chain(local).filter(|doc| doc.is_shown()).collect();
        shown.sort_by_key(|doc| doc.id());
        shown
    }
}
