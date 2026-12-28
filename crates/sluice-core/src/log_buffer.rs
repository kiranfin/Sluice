//! The lines of a followed file as they are shown: each with its level, the notes of `tail`
//! between them, and the filter over them.
//!
//! Only whole lines are taken in, so that a line never changes once it is here.

use std::collections::VecDeque;

use crate::{LogLevel, Output, TailNote, goes_on, keeps, log_level, tail_note};

/// A line longer than this is taken in without waiting for its end. Only its start is kept
/// anyway.
const LONGEST: usize = 32 * 1024;

/// Which levels are shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LevelFilter {
    /// Every line.
    #[default]
    All,
    /// Warnings and errors.
    Problems,
    /// Errors.
    Errors,
}

/// Which lines of a log are shown.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LogFilter {
    /// By their level.
    pub levels: LevelFilter,
    /// By the words they have to hold.
    pub words: String,
}

impl LogFilter {
    /// Whether the line is shown. Notes are not lines of the file, so only the whole log has
    /// them.
    #[must_use]
    pub fn shows(&self, row: &LogRow<'_>) -> bool {
        if row.note.is_some() {
            return self.levels == LevelFilter::All && self.words.trim().is_empty();
        }
        let level = match self.levels {
            LevelFilter::All => true,
            LevelFilter::Problems => {
                matches!(row.level, Some(LogLevel::Error | LogLevel::Warning))
            }
            LevelFilter::Errors => row.level == Some(LogLevel::Error),
        };
        level && keeps(&self.words, row.text)
    }
}

/// One line as it is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LogRow<'a> {
    /// What it says.
    pub text: &'a str,
    /// How serious it is.
    pub level: Option<LogLevel>,
    /// What it is about, if it is a note of `tail` and not a line of the file.
    pub note: Option<&'a TailNote>,
}

/// What is known of a line beside its text.
#[derive(Debug, Clone)]
struct Mark {
    level: Option<LogLevel>,
    note: Option<TailNote>,
}

/// The kept lines of a followed file. Each has a number, counted from the very first.
#[derive(Debug, Clone, Default)]
pub struct LogBuffer {
    output: Output,
    marks: VecDeque<Mark>,
    /// The unfinished line of the file.
    line: Vec<u8>,
    /// The unfinished line of the error output.
    said: Vec<u8>,
}

impl LogBuffer {
    /// Takes the next piece of what `tail` writes, cut anywhere.
    pub fn push(&mut self, bytes: &[u8], error: bool) {
        for piece in bytes.split_inclusive(|&byte| byte == b'\n') {
            let held = if error {
                &mut self.said
            } else {
                &mut self.line
            };
            held.extend_from_slice(piece);
            if held.ends_with(b"\n") || held.len() > LONGEST {
                let mut line = std::mem::take(held);
                if !line.ends_with(b"\n") {
                    line.push(b'\n');
                }
                self.take(&line, error);
            }
        }
    }

    /// Marks that the file is followed anew. What was unfinished never ends.
    pub fn again(&mut self) {
        self.line.clear();
        self.said.clear();
        self.add(b"\n", true, Some(TailNote::Again));
    }

    fn take(&mut self, line: &[u8], error: bool) {
        let note = error.then(|| tail_note(&String::from_utf8_lossy(line)));
        let last = self.marks.back().and_then(|mark| mark.note.as_ref());
        // One `tail` says again and again what has not changed.
        if note.is_some() && note.as_ref() == last {
            return;
        }
        self.add(line, error, note);
    }

    /// Adds one whole line.
    fn add(&mut self, line: &[u8], error: bool, note: Option<TailNote>) {
        let before = self.end();
        self.output.push(line, error);
        // An unfinished terminal sequence may have swallowed the end of the line.
        if self.end() == before {
            return;
        }
        let level = if note.is_some() {
            None
        } else {
            self.level_of_newest()
        };
        self.marks.push_back(Mark { level, note });
        while self.marks.len() > self.output.len() {
            self.marks.pop_front();
        }
    }

    /// The level of the line that was just added, whose mark is not there yet.
    fn level_of_newest(&self) -> Option<LogLevel> {
        let newest = self.output.len().checked_sub(1)?;
        let text = &self.output.line(newest)?.text;
        if !goes_on(text) {
            return log_level(text);
        }
        let before = self.marks.iter().rev().find(|mark| mark.note.is_none());
        before.and_then(|mark| mark.level)
    }

    /// The number of the oldest kept line.
    #[must_use]
    pub fn first(&self) -> usize {
        self.output.dropped()
    }

    /// The number the next line will get.
    #[must_use]
    pub fn end(&self) -> usize {
        self.output.dropped() + self.output.len()
    }

    /// The line with this number.
    #[must_use]
    pub fn row(&self, number: usize) -> Option<LogRow<'_>> {
        let at = number.checked_sub(self.first())?;
        let mark = self.marks.get(at)?;
        Some(LogRow {
            text: &self.output.line(at)?.text,
            level: mark.level,
            note: mark.note.as_ref(),
        })
    }

    /// The last thing `tail` said about the file, if no line of the file came after it.
    #[must_use]
    pub fn last_note(&self) -> Option<&TailNote> {
        self.marks.back()?.note.as_ref()
    }

    /// Whether a line of the file is kept.
    #[must_use]
    pub fn has_lines(&self) -> bool {
        self.marks.iter().any(|mark| mark.note.is_none())
    }
}

#[cfg(test)]
mod tests;
