//! What of a followed file is on screen: the lines a filter keeps, which stand still while
//! the reader has paused them and go on being collected behind that.

use std::collections::VecDeque;

use crate::{LogBuffer, LogFilter, LogRow, TailNote};

/// A followed file as its reader sees it.
#[derive(Debug, Default)]
pub struct LogView {
    live: LogBuffer,
    /// The lines as they were when the reader paused.
    held: Option<LogBuffer>,
    filter: LogFilter,
    /// The numbers of the lines that are shown.
    shown: VecDeque<usize>,
    /// Up to which number the lines have been looked at.
    seen: usize,
    /// How many rows have left the front of the shown ones.
    left: usize,
    /// Changes whenever the shown rows are chosen anew.
    epoch: u64,
}

impl LogView {
    /// Takes the next piece of what `tail` writes.
    pub fn push(&mut self, bytes: &[u8], error: bool) {
        self.live.push(bytes, error);
        self.catch_up();
    }

    /// Marks that the file is followed anew.
    pub fn again(&mut self) {
        self.live.again();
        self.catch_up();
    }

    /// Holds the lines where they are, or lets them go on.
    pub fn toggle_pause(&mut self) {
        self.held = match self.held {
            Some(_) => None,
            None => Some(self.live.clone()),
        };
        self.choose_anew();
    }

    /// Whether the lines stand still.
    #[must_use]
    pub fn is_paused(&self) -> bool {
        self.held.is_some()
    }

    /// How many lines have come since the reader paused.
    #[must_use]
    pub fn waiting(&self) -> usize {
        let held = self.held.as_ref();
        held.map_or(0, |held| self.live.end() - held.end())
    }

    /// Which lines are shown.
    #[must_use]
    pub fn filter(&self) -> &LogFilter {
        &self.filter
    }

    /// Shows other lines.
    pub fn set_filter(&mut self, filter: LogFilter) {
        if filter != self.filter {
            self.filter = filter;
            self.choose_anew();
        }
    }

    /// How many rows are shown.
    #[must_use]
    pub fn len(&self) -> usize {
        self.shown.len()
    }

    /// Whether no row is shown.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.shown.is_empty()
    }

    /// The shown row at `index`.
    #[must_use]
    pub fn row(&self, index: usize) -> Option<LogRow<'_>> {
        self.buffer().row(*self.shown.get(index)?)
    }

    /// How many rows have left the front, and which choice of rows that counts for. A list
    /// can follow with these what has changed.
    #[must_use]
    pub fn place(&self) -> (u64, usize) {
        (self.epoch, self.left)
    }

    /// The shown lines of the file, for the clipboard.
    #[must_use]
    pub fn text(&self) -> String {
        let rows = (0..self.len()).filter_map(|index| self.row(index));
        let lines: Vec<&str> = rows
            .filter(|row| row.note.is_none())
            .map(|row| row.text)
            .collect();
        lines.join("\n")
    }

    /// Whether the file has given a line at all, shown or not.
    #[must_use]
    pub fn has_lines(&self) -> bool {
        self.buffer().has_lines()
    }

    /// The last thing `tail` said about the file, also while the lines stand still.
    #[must_use]
    pub fn last_note(&self) -> Option<&TailNote> {
        self.live.last_note()
    }

    fn buffer(&self) -> &LogBuffer {
        self.held.as_ref().unwrap_or(&self.live)
    }

    fn choose_anew(&mut self) {
        self.shown.clear();
        self.seen = 0;
        self.left = 0;
        self.epoch += 1;
        self.catch_up();
    }

    /// Lets go of the rows whose lines are gone and takes in the new ones.
    fn catch_up(&mut self) {
        let buffer = self.held.as_ref().unwrap_or(&self.live);
        while self
            .shown
            .front()
            .is_some_and(|&line| line < buffer.first())
        {
            self.shown.pop_front();
            self.left += 1;
        }
        for number in self.seen.max(buffer.first())..buffer.end() {
            if buffer
                .row(number)
                .is_some_and(|row| self.filter.shows(&row))
            {
                self.shown.push_back(number);
            }
        }
        self.seen = buffer.end();
    }
}

#[cfg(test)]
mod tests;
