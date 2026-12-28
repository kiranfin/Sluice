//! Which entries of a list are selected, and how clicks and arrow keys change that.

use std::{
    cell::RefCell,
    collections::{BTreeSet, HashSet},
    rc::Rc,
};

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

/// What a frame pulled over the rows does with what was selected before it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Frame {
    /// Only the rows it touches are selected.
    Replace,
    /// The rows it touches come on top (Shift).
    Add,
    /// The rows it touches change sides (Ctrl).
    Flip,
}

impl Frame {
    /// By the keys held when the pointer went down; Ctrl counts over Shift.
    #[must_use]
    pub fn held(control: bool, shift: bool) -> Self {
        if control {
            Self::Flip
        } else if shift {
            Self::Add
        } else {
            Self::Replace
        }
    }
}

/// How far the keys move through a list; more than it has goes to its end.
pub const TO_THE_END: isize = isize::MAX;

/// The selected names, plus where a range starts and where the arrow keys are.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Selection {
    names: BTreeSet<String>,
    anchor: Option<String>,
    cursor: Option<String>,
    gathered: Gathered,
}

/// The selected entries of a list as they were last gathered. The screen asks for them many
/// times a frame, and there may be many thousands.
#[derive(Debug, Clone, Default)]
struct Gathered(RefCell<Option<Pair>>);

/// The list they were taken from, and what was taken.
type Pair = (Rc<Vec<Entry>>, Rc<Vec<Entry>>);

// It follows from the rest, so it makes no difference between two selections.
impl PartialEq for Gathered {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for Gathered {}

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

    /// The selected entries in the order of `shown`.
    #[must_use]
    pub fn entries(&self, shown: &Rc<Vec<Entry>>) -> Rc<Vec<Entry>> {
        let mut gathered = self.gathered.0.borrow_mut();
        if let Some((from, taken)) = gathered.as_ref()
            && Rc::ptr_eq(from, shown)
        {
            return Rc::clone(taken);
        }
        let chosen = shown.iter().filter(|entry| self.contains(&entry.name));
        let taken: Rc<Vec<Entry>> = Rc::new(chosen.cloned().collect());
        *gathered = Some((Rc::clone(shown), Rc::clone(&taken)));
        taken
    }

    /// Selects everything in `shown`.
    pub fn all(&mut self, shown: &[Entry]) {
        self.gathered = Gathered::default();
        self.names = shown.iter().map(|entry| entry.name.clone()).collect();
    }

    /// Forgets what is no longer in `entries`.
    pub fn retain(&mut self, entries: &[Entry]) {
        if self.names.is_empty() {
            return;
        }
        // Looked up by name: with everything selected, a long list must not be walked for
        // each of them.
        let there: HashSet<&str> = entries.iter().map(|entry| entry.name.as_str()).collect();
        self.names.retain(|name| there.contains(name.as_str()));
        self.gathered = Gathered::default();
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
        self.gathered = Gathered::default();
        if self.names.remove(from) {
            self.names.insert(to.to_owned());
            self.anchor = Some(to.to_owned());
            self.cursor = Some(to.to_owned());
        }
    }

    /// What a frame selects that reaches from row `from` of `shown` to row `to`, on top of
    /// what was selected `before`. Either row can lie past the last one, below the list.
    #[must_use]
    pub fn framed(before: &Self, (from, to): (usize, usize), how: Frame, shown: &[Entry]) -> Self {
        let mut framed = before.clone();
        framed.gathered = Gathered::default();
        if how == Frame::Replace {
            framed.names.clear();
        }
        let first = from.min(to);
        let touched = shown
            .iter()
            .take(from.max(to).saturating_add(1))
            .skip(first);
        for entry in touched {
            if how == Frame::Flip && before.names.contains(&entry.name) {
                framed.names.remove(&entry.name);
            } else {
                framed.names.insert(entry.name.clone());
            }
        }
        // The keys go on from the row under the pointer.
        if let Some(last) = shown.len().checked_sub(1).filter(|&last| first <= last) {
            framed.anchor = Some(shown[from.min(last)].name.clone());
            framed.cursor = Some(shown[to.min(last)].name.clone());
        }
        framed
    }

    /// Applies a click on `name` in the list `shown`.
    pub fn pick(&mut self, name: &str, how: Pick, shown: &[Entry]) {
        self.gathered = Gathered::default();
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
        self.gathered = Gathered::default();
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
mod tests;
