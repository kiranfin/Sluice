//! What a screen reader says for a line of the comparison.

use gpui_kit::SharedString;

use super::{CompareRow, CompareSide, spoken::spoken};
use crate::strings;

/// What one side says to a screen reader, or nothing where there is nothing.
fn said_side(whose: &str, side: &CompareSide) -> String {
    if side.size.is_empty() && side.date.is_empty() {
        return String::new();
    }
    let parts = [whose, &side.size, &side.date];
    let parts = parts.into_iter().filter(|part| !part.is_empty());
    parts.collect::<Vec<_>>().join(" ")
}

impl CompareRow {
    /// What a screen reader says for the line.
    pub(super) fn said(&self) -> SharedString {
        let path = format!("{}{}", self.folders, self.name);
        let path = sluice_core::shown_name(&path);
        let here = said_side(strings::THIS_PC.get(), &self.here);
        let there = said_side(strings::SERVER.get(), &self.there);
        spoken([
            path.as_ref(),
            self.note.as_deref().unwrap_or_default(),
            self.status.word().get(),
            &here,
            &there,
        ])
    }
}
