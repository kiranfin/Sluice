//! The choices that survive a restart.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::{Appearance, Layout, Shortcuts, SortOrder};

/// Where server files are edited.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum EditWith {
    /// In the editor inside Sluice.
    BuiltIn,
    /// In another program; saving there uploads the file.
    #[default]
    External,
}

/// Everything in `settings.json`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Whether hidden files are listed.
    pub show_hidden: bool,
    /// Order of the list of this PC.
    pub local_sort: SortOrder,
    /// Order of the server list.
    pub remote_sort: SortOrder,
    /// Colors, font and row height.
    pub appearance: Appearance,
    /// Sizes of the window's areas and which of them are shown.
    pub layout: Layout,
    /// Where "edit" opens a server file.
    pub edit_with: EditWith,
    /// The program server files are edited with; without one Sluice decides by the file.
    pub editor: Option<PathBuf>,
    /// The keys the user changed.
    pub shortcuts: Shortcuts,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ColorScheme, Density};

    #[test]
    fn missing_values_fall_back_to_the_defaults() {
        let settings: Settings = serde_json::from_str(r#"{"show_hidden":true}"#).unwrap();
        assert!(settings.show_hidden);
        assert_eq!(settings.local_sort, SortOrder::default());
        assert_eq!(settings.appearance, Appearance::default());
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
