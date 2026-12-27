//! The keys of the app: one table that the menus, the tooltips, the search, the settings and
//! the key handlers all read, with what the user changed laid over it.

use gpui_kit::{App, Global, Keystroke, SharedString};
use sluice_core::{Binding, Chord, Reach, Shortcuts, UiLanguage};

use crate::strings;

/// What the user changed, for everybody who shows or listens to a key.
struct Changed(Shortcuts);

impl Global for Changed {}

/// Puts the user's own keys in force.
pub(crate) fn follow(changed: Shortcuts, cx: &mut App) {
    cx.set_global(Changed(changed));
}

/// The key of `binding` right now.
pub(crate) fn keys_of(binding: &Binding, cx: &App) -> Option<Chord> {
    match cx.try_global::<Changed>() {
        Some(changed) => changed.0.keys(binding),
        None => binding.default.clone(),
    }
}

/// Whether the keystroke is `chord`. With Alt it never is: that is `AltGr`, which types.
pub(crate) fn matches(chord: &Chord, stroke: &Keystroke) -> bool {
    let held = stroke.modifiers;
    !held.alt && !held.platform && *chord == Chord::pressed(&stroke.key, held.control, held.shift)
}

/// The keys as they are written on the keyboard of the spoken language.
pub(crate) fn label(chord: &Chord) -> SharedString {
    label_in(strings::language(), chord)
}

fn label_in(language: UiLanguage, chord: &Chord) -> SharedString {
    let said = |text: strings::Text| text.in_language(language).to_owned();
    let name = match chord.key() {
        "delete" => said(strings::KEY_DELETE),
        "insert" => said(strings::KEY_INSERT),
        "home" => said(strings::KEY_HOME),
        "end" => said(strings::KEY_END),
        "pageup" => said(strings::KEY_PAGE_UP),
        "pagedown" => said(strings::KEY_PAGE_DOWN),
        "escape" => said(strings::KEY_ESCAPE),
        "tab" => said(strings::KEY_TAB),
        key => key.to_uppercase(),
    };
    let held = [
        chord.control().then(|| said(strings::KEY_CONTROL)),
        chord.shift().then(|| said(strings::KEY_SHIFT)),
    ];
    let parts: Vec<String> = held.into_iter().flatten().chain([name]).collect();
    parts.join("+").into()
}

/// Goes through the tabs, of connections or of the editor, the other way round.
pub(crate) const PREVIOUS_TAB: Chord = Chord::ctrl_shift("tab");

/// What the window does, apart from the files.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Action {
    NewTab,
    CloseTab,
    NextTab,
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
}

impl Action {
    pub(crate) const ALL: [Self; 13] = [
        Self::NewTab,
        Self::CloseTab,
        Self::NextTab,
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
    ];

    /// Name in the settings file.
    pub(crate) const fn id(self) -> &'static str {
        match self {
            Self::NewTab => "new-tab",
            Self::CloseTab => "close-tab",
            Self::NextTab => "next-tab",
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
        }
    }

    const fn default_keys(self) -> Option<Chord> {
        match self {
            Self::NewTab => Some(Chord::ctrl("t")),
            Self::CloseTab => Some(Chord::ctrl("w")),
            Self::NextTab => Some(Chord::ctrl("tab")),
            Self::Search => Some(Chord::ctrl("k")),
            Self::Servers => Some(Chord::ctrl("s")),
            Self::Settings => Some(Chord::ctrl(",")),
            Self::ShowHidden => Some(Chord::ctrl("h")),
            Self::Terminal => Some(Chord::ctrl("ö")),
            Self::Editor => Some(Chord::ctrl("e")),
            Self::NewServer | Self::Import | Self::Sidebar | Self::DetachTerminal => None,
        }
    }

    pub(crate) fn binding(self) -> Binding {
        Binding {
            id: self.id(),
            reach: Reach::Window,
            default: self.default_keys(),
        }
    }

    pub(crate) fn keys(self, cx: &App) -> Option<Chord> {
        keys_of(&self.binding(), cx)
    }

    /// Its keys as text, for menus and tooltips.
    pub(crate) fn written(self, cx: &App) -> Option<SharedString> {
        self.keys(cx).map(|chord| label(&chord))
    }

    /// Whether the keystroke asks for it.
    pub(crate) fn takes(self, stroke: &Keystroke, cx: &App) -> bool {
        self.keys(cx).is_some_and(|chord| matches(&chord, stroke))
    }

    pub(crate) const fn label(self) -> strings::Text {
        match self {
            Self::NewTab => strings::NEW_TAB,
            Self::CloseTab => strings::CLOSE_TAB,
            Self::NextTab => strings::NEXT_TAB,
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
        }
    }
}

/// What Sluice does with keys in the terminal. Every other key goes to the shell. These
/// cannot be changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TerminalKey {
    Copy,
    Paste,
}

impl TerminalKey {
    pub(crate) const ALL: [Self; 2] = [Self::Copy, Self::Paste];

    pub(crate) const fn keys(self) -> Chord {
        match self {
            Self::Copy => Chord::ctrl_shift("c"),
            Self::Paste => Chord::ctrl_shift("v"),
        }
    }

    pub(crate) const fn label(self) -> strings::Text {
        match self {
            Self::Copy => strings::COPY,
            Self::Paste => strings::PASTE,
        }
    }

    /// What the keystroke stands for, if it stays with Sluice.
    pub(crate) fn of(stroke: &Keystroke) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|key| matches(&key.keys(), stroke))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stroke(text: &'static str) -> Keystroke {
        Keystroke::parse(text).unwrap_or_default()
    }

    #[test]
    fn keys_are_written_as_on_the_keyboard() {
        assert_eq!(label(&Chord::ctrl_shift("u")), "Strg+Umschalt+U");
        assert_eq!(label(&Chord::ctrl(",")), "Strg+,");
        assert_eq!(label(&Chord::plain("delete")), "Entf");
        assert_eq!(label(&Chord::plain("f2")), "F2");
    }

    #[test]
    fn keys_have_their_english_names_on_an_english_keyboard() {
        let written = |chord| label_in(UiLanguage::English, &chord);
        assert_eq!(written(Chord::ctrl_shift("u")), "Ctrl+Shift+U");
        assert_eq!(written(Chord::plain("delete")), "Del");
        assert_eq!(written(Chord::plain("pageup")), "Page Up");
    }

    #[test]
    fn a_key_matches_however_windows_capitalises_it() {
        let pressed = Keystroke {
            key: "Ö".into(),
            ..stroke("ctrl-x")
        };
        assert!(matches(&Chord::ctrl("ö"), &pressed));
        assert_eq!(label(&Chord::ctrl("ö")), "Strg+Ö");
    }

    #[test]
    fn altgr_is_typing_and_not_a_shortcut() {
        let upload = Chord::ctrl("u");
        assert!(matches(&upload, &stroke("ctrl-u")));
        assert!(!matches(&upload, &stroke("ctrl-alt-u")));
        assert!(!matches(&upload, &stroke("ctrl-shift-u")));
    }
}
