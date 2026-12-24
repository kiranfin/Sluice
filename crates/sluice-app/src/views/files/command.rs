//! Everything that can be done with the files on screen. The toolbar, the menus and the keys
//! all go through here, so that they always agree on what is possible.

use gpui_kit::{App, Context, Entity, Keystroke, SharedString, Window};
use sluice_core::{Binding, Chord, EntryKind, Reach};

use super::{Files, column::ColumnView, side::Side};
use crate::{
    components::{MenuItem, MenuLine},
    model::{Column, Listing, Place},
    strings,
    views::keys,
};

/// Something the user can do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Command {
    UploadAll,
    Compare,
    Upload,
    Download,
    Edit,
    Rename,
    Delete,
    NewFolder,
    ChooseFolder,
    TypePath,
    LinkFolders,
    SelectAll,
    Deselect,
    Refresh,
}

impl Command {
    /// Every command, in the order of the overview of keys.
    pub(crate) const ALL: [Self; 14] = [
        Self::UploadAll,
        Self::Compare,
        Self::Upload,
        Self::Download,
        Self::Edit,
        Self::Rename,
        Self::Delete,
        Self::NewFolder,
        Self::ChooseFolder,
        Self::TypePath,
        Self::LinkFolders,
        Self::SelectAll,
        Self::Deselect,
        Self::Refresh,
    ];

    /// Name of its button for tests and scripts.
    pub(crate) fn id(self) -> &'static str {
        match self {
            Self::UploadAll => "upload-all",
            Self::Compare => "compare",
            Self::Upload => "upload",
            Self::Download => "download",
            Self::Edit => "edit",
            Self::Rename => "rename",
            Self::Delete => "delete",
            Self::NewFolder => "new-folder",
            Self::ChooseFolder => "choose-folder",
            Self::TypePath => "type-path",
            Self::LinkFolders => "link-folders",
            Self::SelectAll => "select-all",
            Self::Deselect => "deselect",
            Self::Refresh => "refresh",
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::UploadAll => strings::UPLOAD_ALL,
            Self::Compare => strings::COMPARE,
            Self::Upload => strings::UPLOAD,
            Self::Download => strings::DOWNLOAD,
            Self::Edit => strings::EDIT,
            Self::Rename => strings::RENAME,
            Self::Delete => strings::DELETE,
            Self::NewFolder => strings::NEW_FOLDER,
            Self::ChooseFolder => strings::CHOOSE_LOCAL_FOLDER,
            Self::TypePath => strings::TYPE_PATH,
            Self::LinkFolders => strings::LINK_FOLDERS,
            Self::SelectAll => strings::SELECT_ALL,
            Self::Deselect => strings::DESELECT,
            Self::Refresh => strings::REFRESH,
        }
    }

    const fn default_keys(self) -> Option<Chord> {
        match self {
            Self::UploadAll => Some(Chord::ctrl_shift("u")),
            Self::Compare => Some(Chord::plain("f6")),
            Self::Upload => Some(Chord::ctrl("u")),
            Self::Download => Some(Chord::ctrl("d")),
            Self::Edit => Some(Chord::plain("f4")),
            Self::Rename => Some(Chord::plain("f2")),
            Self::Delete => Some(Chord::plain("delete")),
            Self::NewFolder => Some(Chord::ctrl_shift("n")),
            Self::TypePath => Some(Chord::ctrl("l")),
            Self::SelectAll => Some(Chord::ctrl("a")),
            Self::Deselect => Some(Chord::plain("escape")),
            Self::Refresh => Some(Chord::plain("f5")),
            Self::ChooseFolder | Self::LinkFolders => None,
        }
    }

    /// Whether its keys stay as they are, because Windows uses them everywhere for this.
    pub(crate) fn has_fixed_keys(self) -> bool {
        matches!(self, Self::SelectAll | Self::Deselect)
    }

    pub(crate) fn binding(self) -> Binding {
        Binding {
            id: self.id(),
            reach: Reach::Files,
            default: self.default_keys(),
        }
    }

    pub(crate) fn keys(self, cx: &App) -> Option<Chord> {
        keys::keys_of(&self.binding(), cx)
    }

    /// Its keys as text, for menus and tooltips.
    pub(crate) fn written(self, cx: &App) -> Option<SharedString> {
        self.keys(cx).map(|chord| keys::label(&chord))
    }

    /// Whether the keystroke asks for it.
    pub(crate) fn takes(self, stroke: &Keystroke, cx: &App) -> bool {
        self.keys(cx)
            .is_some_and(|chord| keys::matches(&chord, stroke))
    }

    /// Whether its keys work wherever the keyboard is. The others belong to the file list,
    /// where Ctrl+A in a text field keeps its own meaning.
    pub(crate) fn works_everywhere(self, cx: &App) -> bool {
        self != Self::SelectAll && self.keys(cx).is_some_and(|chord| chord.control())
    }

    /// The icon in the toolbar and in the search.
    pub(crate) fn icon(self) -> &'static str {
        match self {
            Self::UploadAll => "upload-all",
            Self::Compare => "compare",
            Self::Upload => "upload",
            Self::Download => "download",
            Self::Edit | Self::TypePath => "edit",
            Self::Rename => "rename",
            Self::Delete => "trash",
            Self::NewFolder => "new-folder",
            Self::ChooseFolder => "folder",
            Self::LinkFolders => "transfers",
            Self::SelectAll => "check",
            Self::Deselect => "close",
            Self::Refresh => "retry",
        }
    }

    /// Its line in a menu.
    pub(crate) fn line(self, files: &Entity<Files>, enabled: bool, cx: &App) -> MenuLine {
        let files = files.clone();
        let run = move |window: &mut Window, cx: &mut App| {
            files.update(cx, |files, cx| files.run(self, window, cx));
        };
        let item = MenuItem::new(self.label(), run)
            .shortcut(self.written(cx))
            .enabled(enabled);
        MenuLine::Item(item)
    }
}

impl Files {
    /// Whether a command would do something right now.
    pub(crate) fn can(&self, command: Command, cx: &App) -> bool {
        let column = self.column(self.active, cx).read(cx);
        let selection = self.selection(cx);
        let selected = selection
            .as_ref()
            .map_or(0, |(_, _, entries)| entries.len());
        let from = selection.map(|(side, ..)| side);
        match command {
            Command::Refresh | Command::ChooseFolder => true,
            Command::TypePath => column.place().is_some(),
            Command::SelectAll => !column.shown().is_empty(),
            Command::Deselect => selected > 0,
            Command::Edit => self.editable(cx).is_some(),
            // One change after the other.
            _ if self.busy.is_some() => false,
            Command::UploadAll => self.pending_count(cx) > 0,
            Command::Compare => self.joined(cx).is_some(),
            Command::Upload => from == Some(Side::Local) && self.can_send(Side::Remote, cx),
            Command::Download => from == Some(Side::Remote) && self.can_send(Side::Local, cx),
            Command::Rename => selected == 1,
            Command::Delete => selected > 0,
            Command::NewFolder => {
                matches!(column.listing(), Listing::Ready | Listing::Missing)
            }
            Command::LinkFolders => self.linkable(cx).is_some(),
        }
    }

    fn can_send(&self, to: Side, cx: &App) -> bool {
        self.connection(cx).is_some() && self.place(to, cx).is_some()
    }

    /// How many entries "upload all" would send.
    pub(crate) fn pending_count(&self, cx: &App) -> usize {
        self.joined(cx).map_or(0, |_| self.pending(cx).len())
    }

    /// Does it, unless it is not possible right now.
    pub(crate) fn run(&mut self, command: Command, window: &mut Window, cx: &mut Context<Self>) {
        if !self.can(command, cx) {
            return;
        }
        match command {
            Command::UploadAll => self.upload_all(cx),
            Command::Compare => self.start_comparison(window, cx),
            Command::Upload | Command::Download => self.send_selection(cx),
            Command::Rename => {
                if let Some((side, ..)) = self.selection(cx) {
                    self.view(side)
                        .update(cx, |view, cx| view.start_rename(window, cx));
                }
            }
            Command::Delete => self.ask_delete(cx),
            Command::Edit => self.edit_selection(cx),
            Command::NewFolder => self
                .view(self.active)
                .update(cx, |view, cx| view.start_folder(window, cx)),
            Command::ChooseFolder => self.local.update(cx, |_, cx| ColumnView::choose_folder(cx)),
            Command::TypePath => self
                .view(self.active)
                .update(cx, |view, cx| view.edit_path(window, cx)),
            Command::LinkFolders => self.link_folders(cx),
            Command::SelectAll => self.column(self.active, cx).update(cx, Column::select_all),
            Command::Deselect => self.deselect(cx),
            Command::Refresh => self.refresh(cx),
        }
    }

    fn upload_all(&mut self, cx: &mut Context<Self>) {
        let pending = self.pending(cx);
        if let Some((from, into)) = self.joined(cx) {
            self.copy(&Place::Local(from), pending, &Place::Remote(into), cx);
        }
    }

    fn send_selection(&mut self, cx: &mut Context<Self>) {
        if let Some((side, from, entries)) = self.selection(cx)
            && let Some(into) = self.place(side.other(), cx)
        {
            self.copy(&from, entries, &into, cx);
        }
    }

    pub(super) fn deselect(&mut self, cx: &mut Context<Self>) {
        for side in [Side::Local, Side::Remote] {
            self.column(side, cx).update(cx, Column::deselect);
        }
    }

    /// The menu of the right mouse button, for the selection in the active column.
    pub(super) fn context_menu(&self, cx: &mut Context<Self>) -> Vec<MenuLine> {
        let send = match self.active {
            Side::Local => Command::Upload,
            Side::Remote => Command::Download,
        };
        let view = cx.entity();
        let line = |command: Command| command.line(&view, self.can(command, cx), cx);
        let mut lines = vec![line(send)];
        if self.active == Side::Remote {
            lines.push(line(Command::Edit));
            lines.extend(self.outside_line(cx));
            lines.extend(self.finish_line(cx));
        }
        if let Some(differences) = self.differences_line(cx) {
            lines.extend([MenuLine::Separator, differences]);
            lines.extend(self.versions_line(cx));
        }
        lines.extend([
            MenuLine::Separator,
            line(Command::Rename),
            line(Command::Delete),
            MenuLine::Separator,
            line(Command::NewFolder),
            line(Command::SelectAll),
            line(Command::Refresh),
        ]);
        lines
    }

    /// Whether everything that differs is a file, for the wording.
    pub(super) fn only_files_pending(&self, cx: &App) -> bool {
        self.pending(cx)
            .iter()
            .all(|entry| entry.kind != EntryKind::Folder)
    }
}
