//! The keys somebody can give to what Sluice does, and who gets them.

use std::{borrow::Cow, collections::BTreeMap};

use serde::{Deserialize, Serialize};

/// Keys with a name of their own that can be given away.
const NAMED: [&str; 7] = [
    "delete", "insert", "home", "end", "pageup", "pagedown", "tab",
];

/// With Control these belong to text fields, to the terminal or to going back through the
/// tabs.
const FIXED: [&str; 9] = [
    "ctrl+a",
    "ctrl+c",
    "ctrl+v",
    "ctrl+x",
    "ctrl+y",
    "ctrl+z",
    "ctrl+shift+c",
    "ctrl+shift+v",
    "ctrl+shift+tab",
];

/// A key, alone or held with Control and Shift. Alt is never part of it: with Control it is
/// `AltGr`, which types characters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chord {
    key: Cow<'static, str>,
    control: bool,
    shift: bool,
}

impl Chord {
    /// The key alone. `key` is its name in small letters.
    #[must_use]
    pub const fn plain(key: &'static str) -> Self {
        Self::fixed(key, false, false)
    }

    /// The key with Control.
    #[must_use]
    pub const fn ctrl(key: &'static str) -> Self {
        Self::fixed(key, true, false)
    }

    /// The key with Control and Shift.
    #[must_use]
    pub const fn ctrl_shift(key: &'static str) -> Self {
        Self::fixed(key, true, true)
    }

    const fn fixed(key: &'static str, control: bool, shift: bool) -> Self {
        Self {
            key: Cow::Borrowed(key),
            control,
            shift,
        }
    }

    /// What was pressed. Windows names keys such as Ö in capitals, so the case is dropped.
    #[must_use]
    pub fn pressed(key: &str, control: bool, shift: bool) -> Self {
        Self {
            key: Cow::Owned(key.to_lowercase()),
            control,
            shift,
        }
    }

    /// Reads what [`Chord::text`] wrote.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let (control, rest) = match text.strip_prefix("ctrl+") {
            Some(rest) => (true, rest),
            None => (false, text),
        };
        let (shift, key) = match rest.strip_prefix("shift+") {
            Some(key) => (true, key),
            None => (false, rest),
        };
        (!key.is_empty()).then(|| Self::pressed(key, control, shift))
    }

    /// The form in the settings file, such as `ctrl+shift+u`.
    #[must_use]
    pub fn text(&self) -> String {
        let control = if self.control { "ctrl+" } else { "" };
        let shift = if self.shift { "shift+" } else { "" };
        format!("{control}{shift}{}", self.key)
    }

    /// Name of the key itself.
    #[must_use]
    pub fn key(&self) -> &str {
        &self.key
    }

    /// Whether Control is held, so that it does not collide with typing a name.
    #[must_use]
    pub fn control(&self) -> bool {
        self.control
    }

    /// Whether Shift is held.
    #[must_use]
    pub fn shift(&self) -> bool {
        self.shift
    }

    /// Whether it is one of F1 to F24.
    #[must_use]
    pub fn function_key(&self) -> bool {
        let number = self
            .key
            .strip_prefix('f')
            .and_then(|n| n.parse::<u8>().ok());
        number.is_some_and(|number| (1..=24).contains(&number))
    }

    /// Whether it can be given to something that works as far as `reach`.
    ///
    /// # Errors
    ///
    /// Says why not.
    pub fn check(&self, reach: Reach) -> Result<(), Unusable> {
        if self.function_key() {
            return Ok(());
        }
        let named = NAMED.contains(&self.key());
        let character = self.key.chars().count() == 1;
        // Esc, Enter, the arrows and the like move through the app and close things.
        let tab_alone = self.key == "tab" && !self.control;
        if !(named || character) || tab_alone || FIXED.contains(&self.text().as_str()) {
            return Err(Unusable::Fixed);
        }
        // A letter alone is typing, and so is Delete in a field while a window action
        // would catch it first.
        if !self.control && (character || reach == Reach::Window) {
            return Err(Unusable::NeedsControl);
        }
        Ok(())
    }
}

/// Where a shortcut is listened to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reach {
    /// Wherever the keyboard is, also in a text field.
    Window,
    /// On the file lists.
    Files,
}

/// Why a key cannot be given away.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unusable {
    /// It already means something that cannot be changed.
    Fixed,
    /// It only works together with Control.
    NeedsControl,
}

/// Something that can have a shortcut.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Binding {
    /// Name in the settings file.
    pub id: &'static str,
    /// Where its key is listened to.
    pub reach: Reach,
    /// The key it has unless the user changes it.
    pub default: Option<Chord>,
    /// Another one that works beside it, for keyboards that lack the first.
    pub second: Option<Chord>,
}

/// What the user chose for a binding.
enum Written {
    NoKey,
    Key(Chord),
}

/// What the user changed: `"upload": "ctrl+u"`, or `""` for no key.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Shortcuts(BTreeMap<String, String>);

impl Shortcuts {
    /// What the user wrote for `binding`: no key at all, or one that can be used.
    fn written(&self, binding: &Binding) -> Option<Written> {
        let text = self.0.get(binding.id)?;
        if text.is_empty() {
            return Some(Written::NoKey);
        }
        // A written key that cannot be used counts as not written.
        let written = Chord::parse(text);
        let usable = written.filter(|chord| chord.check(binding.reach).is_ok());
        usable.map(Written::Key)
    }

    /// Whether the user gave `chord` to something.
    fn taken(&self, chord: &Chord) -> bool {
        self.0.values().any(|text| *text == chord.text())
    }

    /// The keys of `binding` right now: the one the user chose, or else its defaults,
    /// without those the user gave to something else.
    #[must_use]
    pub fn all_keys(&self, binding: &Binding) -> Vec<Chord> {
        match self.written(binding) {
            Some(Written::NoKey) => return Vec::new(),
            Some(Written::Key(chord)) => return vec![chord],
            None => {}
        }
        let defaults = [&binding.default, &binding.second].into_iter().flatten();
        defaults
            .filter(|chord| !self.taken(chord))
            .cloned()
            .collect()
    }

    /// The first of its keys.
    #[must_use]
    pub fn keys(&self, binding: &Binding) -> Option<Chord> {
        self.all_keys(binding).into_iter().next()
    }

    /// Gives `binding` the key `chord`, or none. Whatever of `all` had that key loses it
    /// and is returned by its name.
    ///
    /// # Errors
    ///
    /// Fails for a key that cannot be used there, and changes nothing then.
    pub fn assign(
        &mut self,
        binding: &Binding,
        chord: Option<Chord>,
        all: &[Binding],
    ) -> Result<Vec<&'static str>, Unusable> {
        let mut losers = Vec::new();
        if let Some(chord) = &chord {
            chord.check(binding.reach)?;
            losers = all
                .iter()
                .filter(|other| other.id != binding.id)
                .filter(|other| self.all_keys(other).contains(chord))
                .collect();
        }
        let is_default = chord == binding.default;
        let text = chord.map_or_else(String::new, |chord| chord.text());
        if is_default {
            self.0.remove(binding.id);
        } else {
            self.0.insert(binding.id.to_owned(), text.clone());
        }
        for other in &losers {
            // One that still has a default of its own needs no word about it: a default
            // that is taken is no longer one.
            let left = self.all_keys(other);
            let keeps = self.written(other).is_none()
                && !left.is_empty()
                && !left.iter().any(|one| one.text() == text);
            if !keeps {
                self.0.insert(other.id.to_owned(), String::new());
            }
        }
        Ok(losers.iter().map(|other| other.id).collect())
    }

    /// Whether nothing has been changed.
    #[must_use]
    pub fn is_default(&self) -> bool {
        self.0.is_empty()
    }
}

#[cfg(test)]
mod tests;
