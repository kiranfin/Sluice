//! What the window does, apart from the files, and the keys for it.

use gpui_kit::{App, Keystroke, SharedString};
use sluice_core::{Binding, Chord, Reach};

use crate::{strings, views::keys};

/// What the window does, apart from the files.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Action {
    NewTab,
    CloseTab,
    NextTab,
    MoveTabLeft,
    MoveTabRight,
    Search,
    Servers,
    NewServer,
    Import,
    Settings,
    ShowHidden,
    Terminal,
    Sidebar,
    DetachTerminal,
    Editor,
    FocusLocal,
    FocusRemote,
    FocusLower,
    Overview,
    CheckUpdates,
    Changelog,
}

impl Action {
    pub(crate) const ALL: [Self; 21] = [
        Self::NewTab,
        Self::CloseTab,
        Self::NextTab,
        Self::MoveTabLeft,
        Self::MoveTabRight,
        Self::Search,
        Self::Servers,
        Self::NewServer,
        Self::Import,
        Self::Settings,
        Self::ShowHidden,
        Self::Terminal,
        Self::Sidebar,
        Self::DetachTerminal,
        Self::Editor,
        Self::FocusLocal,
        Self::FocusRemote,
        Self::FocusLower,
        Self::Overview,
        Self::CheckUpdates,
        Self::Changelog,
    ];

    /// Name in the settings file.
    pub(crate) const fn id(self) -> &'static str {
        match self {
            Self::NewTab => "new-tab",
            Self::CloseTab => "close-tab",
            Self::NextTab => "next-tab",
            Self::MoveTabLeft => "move-tab-left",
            Self::MoveTabRight => "move-tab-right",
            Self::Search => "search",
            Self::Servers => "servers",
            Self::NewServer => "new-server",
            Self::Import => "import",
            Self::Settings => "settings",
            Self::ShowHidden => "show-hidden",
            Self::Terminal => "terminal",
            Self::Sidebar => "collapse-sidebar",
            Self::DetachTerminal => "detach-terminal",
            Self::Editor => "editor",
            Self::FocusLocal => "focus-local",
            Self::FocusRemote => "focus-server",
            Self::FocusLower => "focus-lower",
            Self::Overview => "overview",
            Self::CheckUpdates => "check-updates",
            Self::Changelog => "changelog",
        }
    }

    const fn default_keys(self) -> Option<Chord> {
        match self {
            Self::NewTab => Some(Chord::ctrl("t")),
            Self::CloseTab => Some(Chord::ctrl("w")),
            Self::NextTab => Some(Chord::ctrl("tab")),
            Self::MoveTabLeft => Some(Chord::ctrl_shift("pageup")),
            Self::MoveTabRight => Some(Chord::ctrl_shift("pagedown")),
            Self::Search => Some(Chord::ctrl("k")),
            Self::Servers => Some(Chord::ctrl("s")),
            Self::NewServer => Some(Chord::ctrl("n")),
            Self::Settings => Some(Chord::ctrl(",")),
            Self::ShowHidden => Some(Chord::ctrl("h")),
            Self::Terminal => Some(Chord::ctrl("ö")),
            Self::Sidebar => Some(Chord::ctrl("b")),
            Self::DetachTerminal => Some(Chord::ctrl_shift("d")),
            Self::Editor => Some(Chord::ctrl("e")),
            Self::FocusLocal => Some(Chord::ctrl("1")),
            Self::FocusRemote => Some(Chord::ctrl("2")),
            Self::FocusLower => Some(Chord::ctrl("3")),
            Self::Overview => Some(Chord::plain("f1")),
            Self::Import | Self::CheckUpdates | Self::Changelog => None,
        }
    }

    pub(crate) fn binding(self) -> Binding {
        Binding {
            id: self.id(),
            reach: Reach::Window,
            default: self.default_keys(),
            // Ctrl+Ö is only on a German keyboard.
            second: matches!(self, Self::Terminal).then(|| Chord::ctrl_shift("t")),
        }
    }

    /// Its keys as text, for menus and tooltips.
    pub(crate) fn written(self, cx: &App) -> Option<SharedString> {
        keys::shown(&self.binding(), cx).map(|chord| keys::label(&chord))
    }

    /// Whether the keystroke asks for it.
    pub(crate) fn takes(self, stroke: &Keystroke, cx: &App) -> bool {
        let all = keys::all_keys(&self.binding(), cx);
        all.iter().any(|chord| keys::matches(chord, stroke))
    }

    pub(crate) const fn label(self) -> strings::Text {
        match self {
            Self::NewTab => strings::NEW_TAB,
            Self::CloseTab => strings::CLOSE_TAB,
            Self::NextTab => strings::NEXT_TAB,
            Self::MoveTabLeft => strings::MOVE_TAB_LEFT,
            Self::MoveTabRight => strings::MOVE_TAB_RIGHT,
            Self::Search => strings::SEARCH,
            Self::Servers => strings::MANAGE_SERVERS,
            Self::NewServer => strings::NEW_SERVER,
            Self::Import => strings::IMPORT,
            Self::Settings => strings::SETTINGS,
            Self::ShowHidden => strings::SHOW_HIDDEN,
            Self::Terminal => strings::TERMINAL,
            Self::Sidebar => strings::COLLAPSE_SIDEBAR,
            Self::DetachTerminal => strings::DETACH_TERMINAL,
            Self::Editor => strings::SHOW_EDITOR,
            Self::FocusLocal => strings::FOCUS_LOCAL,
            Self::FocusRemote => strings::FOCUS_SERVER,
            Self::FocusLower => strings::FOCUS_LOWER,
            Self::Overview => strings::OVERVIEW,
            Self::CheckUpdates => strings::CHECK_UPDATES,
            Self::Changelog => strings::CHANGELOG,
        }
    }
}
