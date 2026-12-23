//! How the user arranged the window.

use serde::{Deserialize, Serialize};

use crate::SortKey;

/// Which file lists are on screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Panes {
    /// This PC beside the server.
    #[default]
    Both,
    /// Only the server, for work that needs the room.
    ServerOnly,
}

/// Widths of the columns behind the name, which takes the rest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ColumnWidths {
    /// Width of the size column.
    pub size: u16,
    /// Width of the date column.
    pub modified: u16,
    /// Width of the status column.
    pub status: u16,
}

impl Default for ColumnWidths {
    fn default() -> Self {
        Self {
            size: 78,
            modified: 116,
            status: 96,
        }
    }
}

impl ColumnWidths {
    /// Narrower than this, a column shows nothing useful.
    pub const MIN: u16 = 56;
    /// Wider than this, it takes the room the name needs.
    pub const MAX: u16 = 260;

    /// Width of the column `key` sorts by; the name has none of its own.
    #[must_use]
    pub fn of(self, key: SortKey) -> Option<u16> {
        match key {
            SortKey::Name => None,
            SortKey::Size => Some(self.size),
            SortKey::Modified => Some(self.modified),
            SortKey::Status => Some(self.status),
        }
    }

    /// Changes the width of the column `key`, within the limits.
    pub fn resize(&mut self, key: SortKey, width: u16) {
        let width = width.clamp(Self::MIN, Self::MAX);
        match key {
            SortKey::Name => {}
            SortKey::Size => self.size = width,
            SortKey::Modified => self.modified = width,
            SortKey::Status => self.status = width,
        }
    }
}

/// Areas of the window the user can size or hide.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Layout {
    /// Which file lists are shown.
    pub panes: Panes,
    /// Whether the server list is on the left.
    pub sidebar: bool,
    /// Whether the area below the file lists is open.
    pub bottom_open: bool,
    /// Width of the list of this PC; without one the two lists share the room equally.
    pub split: Option<u16>,
    /// Height of the area below the file lists.
    pub bottom_height: u16,
    /// Columns of the list of this PC.
    pub local_columns: ColumnWidths,
    /// Columns of the server list.
    pub remote_columns: ColumnWidths,
}

impl Default for Layout {
    fn default() -> Self {
        Self {
            panes: Panes::default(),
            sidebar: true,
            bottom_open: false,
            split: None,
            bottom_height: 190,
            local_columns: ColumnWidths::default(),
            remote_columns: ColumnWidths::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_column_stays_within_its_limits() {
        let mut widths = ColumnWidths::default();
        widths.resize(SortKey::Size, 10);
        widths.resize(SortKey::Modified, 900);
        widths.resize(SortKey::Name, 100);

        assert_eq!(widths.of(SortKey::Size), Some(ColumnWidths::MIN));
        assert_eq!(widths.of(SortKey::Modified), Some(ColumnWidths::MAX));
        assert_eq!(widths.status, ColumnWidths::default().status);
        assert_eq!(widths.of(SortKey::Name), None);
    }
}
