//! The choices that survive a restart.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::{Appearance, LanguageChoice, Layout, Shortcuts, SortOrder, VersionRules, WindowPlace};

/// Where server files are edited.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum EditWith {
    /// In the editor inside Sluice.
    #[default]
    BuiltIn,
    /// In another program; saving there uploads the file.
    External,
}

/// Whether the app moves things that do not have to move.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Motion {
    /// Lists glide with the wheel.
    #[default]
    Full,
    /// Lists jump, and nothing else moves that does not have to.
    Reduced,
}

/// How large the letters of the built-in editor are.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum EditorFontSize {
    /// 12 pixels.
    Small,
    /// 13 pixels.
    #[default]
    Normal,
    /// 14 pixels.
    Large,
    /// 16 pixels.
    Larger,
}

impl EditorFontSize {
    /// All sizes, smallest first.
    pub const ALL: [Self; 4] = [Self::Small, Self::Normal, Self::Large, Self::Larger];

    /// The next larger size or, not `larger`, the next smaller one; the ends stay.
    #[must_use]
    pub fn step(self, larger: bool) -> Self {
        let at = Self::ALL.iter().position(|size| *size == self).unwrap_or(1);
        let next = if larger { at + 1 } else { at.saturating_sub(1) };
        Self::ALL.get(next).copied().unwrap_or(self)
    }

    /// The size in pixels.
    #[must_use]
    pub const fn pixels(self) -> u8 {
        match self {
            Self::Small => 12,
            Self::Normal => 13,
            Self::Large => 14,
            Self::Larger => 16,
        }
    }
}

/// Everything in `settings.json`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each is a switch of its own in the file, not a state of one thing"
)]
pub struct Settings {
    /// Whether hidden files are listed.
    pub show_hidden: bool,
    /// Order of the list of this PC.
    pub local_sort: SortOrder,
    /// Order of the server list.
    pub remote_sort: SortOrder,
    /// Colors, font and row height.
    pub appearance: Appearance,
    /// The language of the app.
    pub language: LanguageChoice,
    /// Sizes of the window's areas and which of them are shown.
    pub layout: Layout,
    /// Where the main window was; without it the window opens in the middle.
    pub window: Option<WindowPlace>,
    /// Where "edit" opens a server file.
    pub edit_with: EditWith,
    /// The program server files are edited with; without one Sluice decides by the file.
    pub editor: Option<PathBuf>,
    /// The letters of the built-in editor.
    pub editor_font_size: EditorFontSize,
    /// Whether the built-in editor breaks long lines.
    pub editor_wrap: bool,
    /// The keys the user changed.
    pub shortcuts: Shortcuts,
    /// What of replaced server files is kept on this PC.
    pub versions: VersionRules,
    /// Whether lists glide with the wheel.
    pub motion: Motion,
    /// Whether Windows is not told when a long queue has ended. On by default, so the
    /// field says the opposite.
    pub no_queue_message: bool,
    /// Whether no newer version is looked for at the start. On by default, so the field says
    /// the opposite.
    pub no_update_check: bool,
    /// The version the user does not want to be asked about again.
    pub skipped_update: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ColorScheme, Density};

    #[test]
    fn the_letters_grow_and_shrink_one_size_at_a_time_and_stop_at_the_ends() {
        use EditorFontSize::{Large, Larger, Normal, Small};
        assert_eq!(Normal.step(true), Large);
        assert_eq!(Normal.step(false), Small);
        assert_eq!(Larger.step(true), Larger);
        assert_eq!(Small.step(false), Small);
    }

    #[test]
    fn missing_values_fall_back_to_the_defaults() {
        let settings: Settings = serde_json::from_str(r#"{"show_hidden":true}"#).unwrap();
        assert!(settings.show_hidden);
        assert_eq!(settings.local_sort, SortOrder::default());
        assert_eq!(settings.appearance, Appearance::default());
        assert_eq!(settings.language, LanguageChoice::System);
        assert!(settings.layout.sidebar);
    }

    #[test]
    fn a_part_of_the_look_or_layout_keeps_the_rest_at_its_default() {
        let saved = r#"{"appearance":{"scheme":"Hell"},"layout":{"split_share":500}}"#;
        let settings: Settings = serde_json::from_str(saved).unwrap();
        assert_eq!(settings.appearance.scheme, ColorScheme::Hell);
        assert_eq!(settings.appearance.density, Density::Compact);
        assert_eq!(settings.layout.split_share, Some(500));
        assert_eq!(
            settings.layout.bottom_height,
            Layout::default().bottom_height
        );
    }
}
