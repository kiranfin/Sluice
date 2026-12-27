//! The language Sluice speaks. Which one is decided here, so that the rule can be tested
//! without Windows.

use serde::{Deserialize, Serialize};

/// A language the texts of the app exist in.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum UiLanguage {
    /// What Sluice was written in first.
    #[default]
    German,
    /// For everybody whose Windows is not German.
    English,
}

impl UiLanguage {
    /// The language for a locale of Windows such as `de-AT`: German there, English
    /// everywhere else.
    #[must_use]
    pub fn of_locale(locale: &str) -> Self {
        let primary = locale.split(['-', '_']).next().unwrap_or_default();
        if primary.eq_ignore_ascii_case("de") {
            Self::German
        } else {
            Self::English
        }
    }
}

/// What the settings say about the language.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum LanguageChoice {
    /// As Windows.
    #[default]
    System,
    /// German, whatever Windows speaks.
    German,
    /// English, whatever Windows speaks.
    English,
}

impl LanguageChoice {
    /// The language to speak where Windows speaks `system`.
    #[must_use]
    pub const fn language(self, system: UiLanguage) -> UiLanguage {
        match self {
            Self::System => system,
            Self::German => UiLanguage::German,
            Self::English => UiLanguage::English,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn german_windows_gives_german_and_every_other_english() {
        for locale in ["de-DE", "de-AT", "de-CH", "de", "DE_de"] {
            assert_eq!(
                UiLanguage::of_locale(locale),
                UiLanguage::German,
                "{locale}"
            );
        }
        for locale in ["en-US", "fr-FR", "nl-BE", "da-DK", "dsb-DE", ""] {
            assert_eq!(
                UiLanguage::of_locale(locale),
                UiLanguage::English,
                "{locale}"
            );
        }
    }

    #[test]
    fn a_choice_wins_over_windows() {
        let windows = UiLanguage::English;
        assert_eq!(LanguageChoice::System.language(windows), windows);
        assert_eq!(LanguageChoice::German.language(windows), UiLanguage::German);
        let german = UiLanguage::German;
        assert_eq!(
            LanguageChoice::English.language(german),
            UiLanguage::English
        );
    }
}
