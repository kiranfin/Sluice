//! The keys of the app: one table that the menus, the tooltips, the search, the settings and
//! the key handlers all read, with what the user changed laid over it.

use gpui_kit::{App, Global, Keystroke, SharedString};
use sluice_core::{Binding, Chord, Shortcuts, UiLanguage};

use crate::strings;

mod action;
pub(crate) use action::Action;

/// What the user changed, for everybody who shows or listens to a key.
struct Changed(Shortcuts);

impl Global for Changed {}

/// Puts the user's own keys in force.
pub(crate) fn follow(changed: Shortcuts, cx: &mut App) {
    cx.set_global(Changed(changed));
}

/// The keys of `binding` right now; the terminal has two of its own.
pub(crate) fn all_keys(binding: &Binding, cx: &App) -> Vec<Chord> {
    match cx.try_global::<Changed>() {
        Some(changed) => changed.0.all_keys(binding),
        None => Shortcuts::default().all_keys(binding),
    }
}

/// The keys of `binding` to show: where there are two, the second one in English, whose
/// keyboards lack the first.
pub(crate) fn shown(binding: &Binding, cx: &App) -> Option<Chord> {
    let mut all = all_keys(binding, cx).into_iter();
    match strings::language() {
        UiLanguage::English => all.next_back(),
        UiLanguage::German => all.next(),
    }
}

/// The tooltip of a button: what it does and, in brackets, the key for it.
pub(crate) fn keyed(label: strings::Text, keys: Option<SharedString>) -> SharedString {
    match keys {
        Some(keys) => format!("{label} ({keys})").into(),
        None => label.into(),
    }
}

/// Every key of `binding`, written out; `None` without one.
pub(crate) fn listed(binding: &Binding, cx: &App) -> Option<SharedString> {
    let all: Vec<SharedString> = all_keys(binding, cx).iter().map(label).collect();
    (!all.is_empty()).then(|| all.join(", ").into())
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
        "enter" => said(strings::KEY_ENTER),
        "backspace" => said(strings::KEY_BACKSPACE),
        "space" => said(strings::KEY_SPACE),
        "menu" => said(strings::KEY_MENU),
        "up" => said(strings::KEY_UP),
        "down" => said(strings::KEY_DOWN),
        "left" => said(strings::KEY_LEFT),
        "right" => said(strings::KEY_RIGHT),
        key => key.to_uppercase(),
    };
    let held = [
        chord.control().then(|| said(strings::KEY_CONTROL)),
        chord.shift().then(|| said(strings::KEY_SHIFT)),
    ];
    let parts: Vec<String> = held.into_iter().flatten().chain([name]).collect();
    parts.join("+").into()
}

/// The keys Windows itself closes a window with.
pub(crate) const QUIT_KEYS: &str = "Alt+F4";

/// Goes through the tabs, of connections or of the editor, the other way round.
pub(crate) const PREVIOUS_TAB: Chord = Chord::ctrl_shift("tab");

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
