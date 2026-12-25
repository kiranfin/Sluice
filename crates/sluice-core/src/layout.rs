//! How the user arranged the window.

use std::collections::BTreeSet;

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

/// Where the terminal is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum TerminalPlace {
    /// Below the file lists, in turn with the transfers.
    #[default]
    Bottom,
    /// Left of the files and the transfers, over their whole height.
    Left,
    /// Right of them.
    Right,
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
    /// Whether the server list is only a narrow rail of icons.
    pub sidebar_narrow: bool,
    /// Groups of servers whose entries are folded away.
    pub folded_groups: BTreeSet<String>,
    /// Whether the area below the file lists is open.
    pub bottom_open: bool,
    /// Share of the list of this PC in thousandths of the room of both lists, so that they
    /// keep their proportion when the window changes; without one they are equal.
    pub split_share: Option<u16>,
    /// Height of the area below the file lists.
    pub bottom_height: u16,
    /// Where the terminal is.
    pub terminal_place: TerminalPlace,
    /// Share of a terminal at the side, in thousandths of the room beside the server list.
    pub terminal_share: u16,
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
            sidebar_narrow: false,
            folded_groups: BTreeSet::new(),
            bottom_open: false,
            split_share: None,
            bottom_height: 190,
            terminal_place: TerminalPlace::default(),
            terminal_share: 350,
            local_columns: ColumnWidths::default(),
            remote_columns: ColumnWidths::default(),
        }
    }
}

impl Layout {
    /// A share that is all of the room, as it is saved.
    pub const WHOLE: u16 = 1000;

    /// Folds the group of servers `name` away, or out again.
    pub fn fold_group(&mut self, name: &str, fold: bool) {
        if fold {
            self.folded_groups.insert(name.to_owned());
        } else {
            self.folded_groups.remove(name);
        }
    }

    /// A saved share as the part of the room it stands for, from 0 to 1.
    #[must_use]
    pub fn share(thousandths: u16) -> f32 {
        f32::from(thousandths.min(Self::WHOLE)) / f32::from(Self::WHOLE)
    }

    /// The part `share` of the room as it is saved.
    #[must_use]
    pub fn thousandths(share: f32) -> u16 {
        // Clamped to what fits.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let saved = (share.clamp(0., 1.) * f32::from(Self::WHOLE)).round() as u16;
        saved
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

    #[test]
    fn a_share_stays_between_nothing_and_all_of_the_room() {
        assert_eq!(Layout::share(300), 0.3);
        assert_eq!(Layout::share(4000), 1.);
        assert_eq!(Layout::thousandths(0.3), 300);
        assert_eq!(Layout::thousandths(-1.), 0);
        assert_eq!(Layout::thousandths(7.), Layout::WHOLE);
    }

    #[test]
    fn a_width_in_pixels_from_before_is_ignored() {
        let layout: Layout = serde_json::from_str(r#"{"split":500,"sidebar":false}"#).unwrap();

        assert_eq!(layout.split_share, None, "both lists start equal once");
        assert!(!layout.sidebar);
        assert!(!layout.sidebar_narrow);
        assert_eq!(layout.terminal_place, TerminalPlace::Bottom);
        assert_eq!(layout.terminal_share, 350);
    }
}
