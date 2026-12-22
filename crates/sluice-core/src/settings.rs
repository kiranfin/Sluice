//! The choices that survive a restart.

use serde::{Deserialize, Serialize};

use crate::SortOrder;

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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_values_fall_back_to_the_defaults() {
        let settings: Settings = serde_json::from_str(r#"{"show_hidden":true}"#).unwrap();
        assert!(settings.show_hidden);
        assert_eq!(settings.local_sort, SortOrder::default());
    }
}
