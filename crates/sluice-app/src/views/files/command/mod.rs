//! Everything that can be done with the files on screen. The toolbar, the menus and the keys
//! all go through here, so that they always agree on what is possible. The table stands here,
//! what each command does in `run`.

mod run;
mod why;

use gpui_kit::{App, Entity, Keystroke, SharedString, Window};
use sluice_core::{Binding, Chord, Reach};

use super::Files;
use crate::{
    components::{MenuItem, MenuLine},
    strings,
    views::keys,
};

/// Something the user can do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Command {
    UploadAll,
    Compare,
    SearchServer,
    Upload,
    Download,
    Preview,
    Edit,
    FollowLog,
    Unpack,
    Pack,
    Rename,
    Move,
    Delete,
    TerminalHere,
    Permissions,
    NewFolder,
    ChooseFolder,
    TypePath,
    Filter,
    CopyPath,
    CopyScp,
    CopyWeb,
    LinkFolders,
    SelectAll,
    Deselect,
    Refresh,
}

impl Command {
    /// Every command, in the order of the overview of keys.
    pub(crate) const ALL: [Self; 26] = [
        Self::UploadAll,
        Self::Compare,
        Self::Upload,
        Self::Download,
        Self::Preview,
        Self::Edit,
        Self::FollowLog,
        Self::Unpack,
        Self::Pack,
        Self::Rename,
        Self::Move,
        Self::Delete,
        Self::TerminalHere,
        Self::Permissions,
        Self::NewFolder,
        Self::ChooseFolder,
        Self::TypePath,
        Self::Filter,
        Self::SearchServer,
        Self::CopyPath,
        Self::CopyScp,
        Self::CopyWeb,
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
            Self::SearchServer => "search-server",
            Self::Upload => "upload",
            Self::Download => "download",
            Self::Preview => "preview",
            Self::Edit => "edit",
            Self::FollowLog => "follow-log",
            Self::Unpack => "unpack",
            Self::Pack => "pack",
            Self::Rename => "rename",
            Self::Move => "move",
            Self::Delete => "delete",
            Self::TerminalHere => "terminal-here",
            Self::Permissions => "permissions",
            Self::NewFolder => "new-folder",
            Self::ChooseFolder => "choose-folder",
            Self::TypePath => "type-path",
            Self::Filter => "filter",
            Self::CopyPath => "copy-path",
            Self::CopyScp => "copy-scp",
            Self::CopyWeb => "copy-web",
            Self::LinkFolders => "link-folders",
            Self::SelectAll => "select-all",
            Self::Deselect => "deselect",
            Self::Refresh => "refresh",
        }
    }

    pub(crate) fn label(self) -> strings::Text {
        match self {
            Self::UploadAll => strings::UPLOAD_ALL,
            Self::Compare => strings::COMPARE,
            Self::SearchServer => strings::SEARCH_SERVER,
            Self::Upload => strings::UPLOAD,
            Self::Download => strings::DOWNLOAD,
            Self::Preview => strings::PREVIEW,
            Self::Edit => strings::EDIT,
            Self::FollowLog => strings::FOLLOW_LOG,
            Self::Unpack => strings::UNPACK_MENU,
            Self::Pack => strings::PACK_MENU,
            Self::Rename => strings::RENAME,
            Self::Move => strings::MOVE,
            Self::Delete => strings::DELETE,
            Self::TerminalHere => strings::TERMINAL_HERE,
            Self::Permissions => strings::PERMISSIONS,
            Self::NewFolder => strings::NEW_FOLDER,
            Self::ChooseFolder => strings::CHOOSE_LOCAL_FOLDER,
            Self::TypePath => strings::TYPE_PATH,
            Self::Filter => strings::FILTER_LIST,
            Self::CopyPath => strings::COPY_PATH,
            Self::CopyScp => strings::COPY_SCP,
            Self::CopyWeb => strings::COPY_WEB,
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
            Self::SearchServer => Some(Chord::ctrl_shift("f")),
            Self::Upload => Some(Chord::ctrl("u")),
            Self::Download => Some(Chord::ctrl("d")),
            Self::Preview => Some(Chord::plain("f3")),
            Self::Edit => Some(Chord::plain("f4")),
            Self::Permissions => Some(Chord::plain("f9")),
            Self::ChooseFolder => Some(Chord::ctrl("o")),
            Self::CopyPath => Some(Chord::ctrl("p")),
            Self::TerminalHere => Some(Chord::ctrl_shift("h")),
            Self::FollowLog => Some(Chord::ctrl_shift("l")),
            Self::Rename => Some(Chord::plain("f2")),
            Self::Delete => Some(Chord::plain("delete")),
            Self::NewFolder => Some(Chord::ctrl_shift("n")),
            Self::TypePath => Some(Chord::ctrl("l")),
            Self::Filter => Some(Chord::ctrl("f")),
            Self::SelectAll => Some(Chord::ctrl("a")),
            Self::Deselect => Some(Chord::plain("escape")),
            Self::Refresh => Some(Chord::plain("f5")),
            // Rare ones have no key of their own unless the user gives them one.
            Self::Move
            | Self::Unpack
            | Self::Pack
            | Self::CopyScp
            | Self::CopyWeb
            | Self::LinkFolders => None,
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
            second: None,
        }
    }

    pub(crate) fn keys(self, cx: &App) -> Option<Chord> {
        keys::shown(&self.binding(), cx)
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

    /// Whether its keys work wherever the keyboard is: those with Control, the function
    /// keys and Delete. The others belong to the file list, as do selecting everything
    /// and nothing, which mean something else in a text field.
    pub(crate) fn works_everywhere(self, cx: &App) -> bool {
        !self.has_fixed_keys()
            && self.keys(cx).is_some_and(|chord| {
                chord.control() || chord.function_key() || chord.key() == "delete"
            })
    }

    /// Whether Control is part of its keys, so that they are never typing.
    pub(crate) fn held_with_control(self, cx: &App) -> bool {
        self.keys(cx).is_some_and(|chord| chord.control())
    }

    /// The icon in the toolbar and in the search.
    pub(crate) fn icon(self) -> &'static str {
        match self {
            Self::UploadAll => "upload-all",
            Self::Compare => "compare",
            Self::Upload => "upload",
            Self::Download => "download",
            Self::Preview => "image",
            Self::Edit | Self::TypePath => "edit",
            Self::Rename => "rename",
            Self::Move => "forward",
            Self::Delete => "trash",
            Self::FollowLog | Self::TerminalHere => "term",
            Self::Unpack | Self::Pack => "box",
            Self::Permissions => "config",
            Self::NewFolder => "new-folder",
            Self::ChooseFolder => "folder",
            Self::Filter | Self::SearchServer => "find",
            Self::CopyPath | Self::CopyScp => "copy",
            Self::CopyWeb => "globe",
            Self::LinkFolders => "transfers",
            Self::SelectAll => "check",
            Self::Deselect => "close",
            Self::Refresh => "retry",
        }
    }

    /// Its line in a menu.
    pub(crate) fn line(self, files: &Entity<Files>, enabled: bool, cx: &App) -> MenuLine {
        self.line_as(self.label().get(), files, enabled, cx)
    }

    /// Its line in a menu that says more precisely what it does here.
    fn line_as(
        self,
        label: &'static str,
        files: &Entity<Files>,
        enabled: bool,
        cx: &App,
    ) -> MenuLine {
        let files = files.clone();
        let run = move |window: &mut Window, cx: &mut App| {
            files.update(cx, |files, cx| files.run(self, window, cx));
        };
        let item = MenuItem::new(label, run)
            .shortcut(self.written(cx))
            .enabled(enabled);
        MenuLine::Item(item)
    }
}
