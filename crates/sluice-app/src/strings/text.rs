//! A text in every language of Sluice, and which language is spoken.

use std::{
    fmt,
    sync::atomic::{AtomicBool, Ordering},
};

use gpui_kit::{Global, IntoElement, SharedString};
use sluice_core::UiLanguage;

/// One value for the whole program: every window speaks the same language. German until the
/// settings are read, which happens before anything is drawn.
static ENGLISH: AtomicBool = AtomicBool::new(false);

/// The language that is spoken.
#[must_use]
pub fn language() -> UiLanguage {
    if ENGLISH.load(Ordering::Relaxed) {
        UiLanguage::English
    } else {
        UiLanguage::German
    }
}

/// Changes the language of everything that is drawn or said from now on.
pub fn speak(language: UiLanguage) {
    ENGLISH.store(language == UiLanguage::English, Ordering::Relaxed);
}

/// Set anew with every change of the language, so that what holds a text of its own can
/// ask for it again.
pub struct Spoken;

impl Global for Spoken {}

/// A text the user reads. Both languages are needed to make one, so that a missing
/// translation does not compile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Text {
    german: &'static str,
    english: &'static str,
}

impl Text {
    /// A text and its translation.
    #[must_use]
    pub const fn new(german: &'static str, english: &'static str) -> Self {
        Self { german, english }
    }

    /// The text in `language`, for what must not depend on the spoken one.
    #[must_use]
    pub const fn in_language(self, language: UiLanguage) -> &'static str {
        match language {
            UiLanguage::German => self.german,
            UiLanguage::English => self.english,
        }
    }

    /// The text in the language that is not spoken, so that a search finds it as well.
    #[must_use]
    pub fn other(self) -> &'static str {
        self.in_language(match language() {
            UiLanguage::German => UiLanguage::English,
            UiLanguage::English => UiLanguage::German,
        })
    }

    /// The text in the language that is spoken right now.
    #[must_use]
    pub fn get(self) -> &'static str {
        self.in_language(language())
    }
}

impl fmt::Display for Text {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.get())
    }
}

impl From<Text> for SharedString {
    fn from(text: Text) -> Self {
        text.get().into()
    }
}

impl From<Text> for String {
    fn from(text: Text) -> Self {
        text.get().to_owned()
    }
}

impl IntoElement for Text {
    type Element = &'static str;

    fn into_element(self) -> Self::Element {
        self.get()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_follows_the_language_that_is_spoken() {
        let save = Text::new("Speichern", "Save");
        assert_eq!(String::from(save), "Speichern");

        speak(UiLanguage::English);

        assert_eq!(language(), UiLanguage::English);
        assert_eq!(SharedString::from(save), "Save");
        assert_eq!(save.into_element(), "Save");
        assert_eq!(format!("{save}!"), "Save!");
        assert_eq!(save.in_language(UiLanguage::German), "Speichern");
        speak(UiLanguage::German);
    }
}
