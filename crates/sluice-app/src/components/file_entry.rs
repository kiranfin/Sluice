//! What a row of a file list is about, and what a screen reader says for it.

use std::ops::Range;

use gpui_kit::SharedString;
use sluice_core::FileKind;

use super::{Status, spoken::spoken};
use crate::strings;

/// Whether the keys of the list are on a row, which need not be selected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cursor {
    /// They are on another one.
    Away,
    /// They are on this one, which a screen reader reads while the list has the keyboard.
    Here,
    /// The same, and the keyboard is in use, so that the row also shows it.
    Ringed,
}

/// What a row shows about one file or folder, already formatted.
#[derive(Debug, Clone)]
pub struct FileEntry {
    /// File name.
    pub name: SharedString,
    /// Parts of the name a filter found, as ranges of bytes.
    pub marked: Vec<Range<usize>>,
    /// Decides the icon.
    pub kind: FileKind,
    /// Size; empty for folders.
    pub size: SharedString,
    /// Last change.
    pub date: SharedString,
    /// How it differs from the server, if the list has that column.
    pub status: Option<Status>,
    /// Something going on with it, said behind the name.
    pub note: Option<SharedString>,
    /// Normally hidden, and therefore dimmed.
    pub hidden: bool,
}

impl FileEntry {
    /// What a screen reader says for the row: the name, then what stands behind it.
    pub(super) fn said(&self) -> SharedString {
        let folder = (self.kind == FileKind::Folder).then(|| strings::SPOKEN_FOLDER.get());
        let status = self.status.map(|status| status.word().get());
        let hidden = self.hidden.then(|| strings::SPOKEN_HIDDEN.get());
        let name = sluice_core::shown_name(&self.name);
        spoken([
            name.as_ref(),
            folder.unwrap_or_default(),
            &self.size,
            &self.date,
            status.unwrap_or_default(),
            self.note.as_deref().unwrap_or_default(),
            hidden.unwrap_or_default(),
        ])
    }
}
