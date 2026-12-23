//! The keys of the app, in one table that the menus, the tooltips, the overview in the
//! settings and the key handlers all read.

use gpui_kit::{Keystroke, SharedString};

use crate::strings;

/// A key, alone or held with others.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Keys {
    key: &'static str,
    control: bool,
    shift: bool,
}

impl Keys {
    pub(crate) const fn plain(key: &'static str) -> Self {
        Self {
            key,
            control: false,
            shift: false,
        }
    }

    pub(crate) const fn ctrl(key: &'static str) -> Self {
        Self {
            key,
            control: true,
            shift: false,
        }
    }

    pub(crate) const fn ctrl_shift(key: &'static str) -> Self {
        Self {
            key,
            control: true,
            shift: true,
        }
    }

    /// Whether Control is part of it, so that it does not collide with typing a name.
    pub(crate) const fn holds_control(self) -> bool {
        self.control
    }

    pub(crate) fn matches(self, stroke: &Keystroke) -> bool {
        let held = stroke.modifiers;
        // With Alt it is AltGr, which types characters.
        stroke.key == self.key
            && held.control == self.control
            && held.shift == self.shift
            && !held.alt
            && !held.platform
    }

    /// The keys as they are written on a German keyboard.
    pub(crate) fn label(self) -> SharedString {
        let name = match self.key {
            "delete" => strings::KEY_DELETE.to_owned(),
            "escape" => strings::KEY_ESCAPE.to_owned(),
            "tab" => strings::KEY_TAB.to_owned(),
            key => key.to_uppercase(),
        };
        let held = [
            self.control.then_some(strings::KEY_CONTROL),
            self.shift.then_some(strings::KEY_SHIFT),
        ];
        let parts: Vec<&str> = held.into_iter().flatten().chain([name.as_str()]).collect();
        parts.join("+").into()
    }
}

/// What the window does with keys, apart from the files.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Action {
    NewTab,
    CloseTab,
    NextTab,
    Servers,
    Settings,
    ShowHidden,
}

impl Action {
    pub(crate) const ALL: [Self; 6] = [
        Self::NewTab,
        Self::CloseTab,
        Self::NextTab,
        Self::Servers,
        Self::Settings,
        Self::ShowHidden,
    ];

    pub(crate) const fn keys(self) -> Keys {
        match self {
            Self::NewTab => Keys::ctrl("t"),
            Self::CloseTab => Keys::ctrl("w"),
            Self::NextTab => Keys::ctrl("tab"),
            Self::Servers => Keys::ctrl("s"),
            Self::Settings => Keys::ctrl(","),
            Self::ShowHidden => Keys::ctrl("h"),
        }
    }

    pub(crate) const fn label(self) -> &'static str {
        match self {
            Self::NewTab => strings::NEW_TAB,
            Self::CloseTab => strings::CLOSE_TAB,
            Self::NextTab => strings::NEXT_TAB,
            Self::Servers => strings::MANAGE_SERVERS,
            Self::Settings => strings::SETTINGS,
            Self::ShowHidden => strings::SHOW_HIDDEN,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_written_as_on_the_keyboard() {
        assert_eq!(Keys::ctrl_shift("u").label(), "Strg+Umschalt+U");
        assert_eq!(Keys::ctrl(",").label(), "Strg+,");
        assert_eq!(Keys::plain("delete").label(), "Entf");
        assert_eq!(Keys::plain("f2").label(), "F2");
    }

    #[test]
    fn altgr_is_typing_and_not_a_shortcut() {
        let stroke = |text| Keystroke::parse(text).ok();
        let upload = Keys::ctrl("u");
        assert_eq!(stroke("ctrl-u").map(|s| upload.matches(&s)), Some(true));
        assert_eq!(
            stroke("ctrl-alt-u").map(|s| upload.matches(&s)),
            Some(false)
        );
        assert_eq!(
            stroke("ctrl-shift-u").map(|s| upload.matches(&s)),
            Some(false)
        );
    }
}
