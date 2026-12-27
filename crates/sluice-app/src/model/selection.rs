//! Which entries of a list are selected, and how clicks and arrow keys change that.

use std::collections::BTreeSet;

use sluice_core::Entry;

/// How a click changes the selection, as in the Explorer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pick {
    /// Selects this entry and nothing else.
    Only,
    /// Adds this entry or takes it out (Ctrl).
    Toggle,
    /// Selects everything from the last picked entry to this one (Shift).
    Range,
}

/// How far the keys move through a list; more than it has goes to its end.
pub const TO_THE_END: isize = isize::MAX;

/// The selected names, plus where a range starts and where the arrow keys are.
#[derive(Debug, Default)]
pub struct Selection {
    names: BTreeSet<String>,
    anchor: Option<String>,
    cursor: Option<String>,
}

fn position(shown: &[Entry], name: Option<&String>) -> Option<usize> {
    name.and_then(|name| shown.iter().position(|entry| entry.name == *name))
}

impl Selection {
    /// Whether the entry of that name is selected.
    #[must_use]
    pub fn contains(&self, name: &str) -> bool {
        self.names.contains(name)
    }

    /// Whether nothing is selected.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.names.is_empty()
    }

    /// Selects nothing.
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    /// Selects everything in `shown`.
    pub fn all(&mut self, shown: &[Entry]) {
        self.names = shown.iter().map(|entry| entry.name.clone()).collect();
    }

    /// Forgets what is no longer in `entries`.
    pub fn retain(&mut self, entries: &[Entry]) {
        self.names
            .retain(|name| entries.iter().any(|entry| entry.name == *name));
    }

    /// The entry the keys are on.
    #[must_use]
    pub fn cursor(&self) -> Option<&str> {
        self.cursor.as_deref()
    }

    /// Where in `shown` the last picked entry is.
    #[must_use]
    pub fn position(&self, shown: &[Entry]) -> Option<usize> {
        position(shown, self.cursor.as_ref())
    }

    /// A selected entry has another name now.
    pub fn renamed(&mut self, from: &str, to: &str) {
        if self.names.remove(from) {
            self.names.insert(to.to_owned());
            self.anchor = Some(to.to_owned());
            self.cursor = Some(to.to_owned());
        }
    }

    /// Applies a click on `name` in the list `shown`.
    pub fn pick(&mut self, name: &str, how: Pick, shown: &[Entry]) {
        let start = position(shown, self.anchor.as_ref());
        let end = position(shown, Some(&name.to_owned()));
        self.cursor = Some(name.to_owned());
        if let (Pick::Range, Some(start), Some(end)) = (how, start, end) {
            let range = start.min(end)..=start.max(end);
            self.names = shown[range]
                .iter()
                .map(|entry| entry.name.clone())
                .collect();
            return;
        }
        self.anchor = Some(name.to_owned());
        if how == Pick::Toggle {
            if !self.names.remove(name) {
                self.names.insert(name.to_owned());
            }
        } else {
            self.names = BTreeSet::from([name.to_owned()]);
        }
    }

    /// Moves `by` entries down, or up if negative, and picks there as `how` says; without
    /// it only the keys move and the selection stays. Returns the new position in `shown`.
    pub fn step(&mut self, by: isize, how: Option<Pick>, shown: &[Entry]) -> Option<usize> {
        let last = shown.len().checked_sub(1)?;
        // Without an entry to start from, the keys come in from the end they move away from.
        let start = position(shown, self.cursor.as_ref());
        let outside = if by > 0 {
            -1
        } else {
            shown.len().cast_signed()
        };
        let start = start.map_or(outside, usize::cast_signed);
        let next = start
            .saturating_add(by)
            .clamp(0, last.cast_signed())
            .cast_unsigned();
        match how {
            Some(how) => self.pick(&shown[next].name, how, shown),
            None => self.cursor = Some(shown[next].name.clone()),
        }
        Some(next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shown() -> Vec<Entry> {
        ["a", "b", "c", "d"]
            .map(|name| Entry::file(name, 1, None))
            .into()
    }

    fn names(selection: &Selection) -> String {
        selection.names.iter().map(String::as_str).collect()
    }

    #[test]
    fn a_plain_click_replaces_and_ctrl_adds_or_removes() {
        let (shown, mut selection) = (shown(), Selection::default());
        selection.pick("a", Pick::Only, &shown);
        selection.pick("c", Pick::Only, &shown);
        assert_eq!(names(&selection), "c");
        selection.pick("a", Pick::Toggle, &shown);
        assert_eq!(names(&selection), "ac");
        selection.pick("c", Pick::Toggle, &shown);
        assert_eq!(names(&selection), "a");
    }

    #[test]
    fn shift_selects_from_the_last_plain_click() {
        let (shown, mut selection) = (shown(), Selection::default());
        selection.pick("c", Pick::Only, &shown);
        selection.pick("a", Pick::Range, &shown);
        assert_eq!(names(&selection), "abc");
        selection.pick("d", Pick::Range, &shown);
        assert_eq!(names(&selection), "cd");
    }

    #[test]
    fn a_renamed_entry_stays_selected() {
        let (shown, mut selection) = (shown(), Selection::default());
        selection.pick("b", Pick::Only, &shown);
        selection.renamed("b", "z");
        assert_eq!(names(&selection), "z");
        selection.renamed("a", "y");
        assert_eq!(names(&selection), "z");
    }

    #[test]
    fn arrow_keys_stop_at_the_ends_and_extend_with_shift() {
        let (shown, mut selection) = (shown(), Selection::default());
        assert_eq!(selection.step(1, Some(Pick::Only), &shown), Some(0));
        assert_eq!(selection.step(-1, Some(Pick::Only), &shown), Some(0));
        assert_eq!(selection.step(1, Some(Pick::Range), &shown), Some(1));
        assert_eq!(names(&selection), "ab");
        assert_eq!(Selection::default().step(1, Some(Pick::Only), &[]), None);
    }

    #[test]
    fn home_and_end_go_to_the_ends_and_a_page_does_not_pass_them() {
        let (shown, mut selection) = (shown(), Selection::default());
        assert_eq!(
            selection.step(TO_THE_END, Some(Pick::Only), &shown),
            Some(3)
        );
        assert_eq!(selection.step(-2, Some(Pick::Range), &shown), Some(1));
        assert_eq!(names(&selection), "bcd");
        assert_eq!(
            selection.step(-TO_THE_END, Some(Pick::Only), &shown),
            Some(0)
        );
        assert_eq!(selection.step(10, Some(Pick::Only), &shown), Some(3));
        assert_eq!(
            Selection::default().step(-1, Some(Pick::Only), &shown),
            Some(3)
        );
    }

    #[test]
    fn the_keys_can_move_without_selecting_and_then_add_to_the_selection() {
        let (shown, mut selection) = (shown(), Selection::default());
        selection.pick("a", Pick::Only, &shown);
        selection.step(2, None, &shown);
        assert_eq!(names(&selection), "a");
        assert_eq!(selection.cursor(), Some("c"));
        selection.pick("c", Pick::Toggle, &shown);
        assert_eq!(names(&selection), "ac");
    }
}
