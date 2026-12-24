//! The colors of a text, line by line. Each line remembers where the parser stood behind
//! it, so that an edit only costs the lines it changes something in.

use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use gpui_kit::base::input::{InputEdit, Rope, RopeExt as _};
use syntect::parsing::{ParseState, ScopeStack, SyntaxReference};

use super::{SYNTAXES, scopes::color_of};

/// Lines longer than this in bytes stay plain. Minified files have lines of megabytes, and
/// parsing a single one would hold up everything for seconds.
pub(super) const LONGEST_COLORED: usize = 20_000;

/// A part of a line in one color, counted in bytes from the start of the line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Span {
    pub start: usize,
    pub end: usize,
    pub color: &'static str,
}

/// How much one run of [`Document::parse`] may do.
#[derive(Debug, Clone, Copy)]
pub(super) struct Budget {
    /// After this long the rest waits for the next run. One line is always done.
    pub time: Duration,
    /// A line longer than this in bytes is not started; it waits for a run that may take it.
    pub longest: usize,
}

/// Where the parser stands between two lines.
#[derive(Clone, PartialEq, Eq)]
struct State {
    parser: ParseState,
    scopes: ScopeStack,
}

#[derive(Clone)]
struct Line {
    /// The state behind the line. Missing only for lines that were never parsed.
    after: Option<Arc<State>>,
    spans: Arc<[Span]>,
    /// The line, or the state in front of it, changed since it was parsed.
    stale: bool,
}

impl Line {
    fn new() -> Self {
        Self {
            after: None,
            spans: Arc::default(),
            stale: true,
        }
    }
}

/// The colored lines of one text. Cheap to copy, so that a copy can be parsed elsewhere.
#[derive(Clone)]
pub(super) struct Document {
    start: Arc<State>,
    lines: Vec<Line>,
    /// No line before this one is stale.
    first_stale: usize,
}

impl Document {
    pub fn new(syntax: &SyntaxReference) -> Self {
        let start = State {
            parser: ParseState::new(syntax),
            scopes: ScopeStack::new(),
        };
        Self {
            start: Arc::new(start),
            lines: Vec::new(),
            first_stale: 0,
        }
    }

    /// Takes over which lines an edit replaced. [`Self::fit`] has to follow.
    pub fn edit(&mut self, edit: &InputEdit) {
        let first = edit.start_position.row;
        let last = edit.old_end_position.row;
        if first > last || last >= self.lines.len() {
            self.lines.clear();
            return;
        }
        let added = edit.new_end_position.row.saturating_sub(first) + 1;
        let mut lines = vec![Line::new(); added];
        // The lines behind the edit were parsed from this state. If the edit leads to it
        // again, they keep their colors.
        if let Some(line) = lines.last_mut() {
            line.after.clone_from(&self.lines[last].after);
        }
        self.lines.splice(first..=last, lines);
        self.first_stale = self.first_stale.min(first);
    }

    /// Starts over if the edits did not lead to as many lines as the text has.
    pub fn fit(&mut self, lines: usize) {
        if self.lines.len() != lines {
            self.lines = vec![Line::new(); lines];
            self.first_stale = 0;
        }
    }

    /// Whether lines still wait for their colors.
    pub fn pending(&mut self) -> bool {
        self.next_stale().is_some()
    }

    /// Colors waiting lines of `text` from the top, as far as the budget goes.
    pub fn parse(&mut self, text: &Rope, budget: Budget) {
        let started = Instant::now();
        let mut done = 0;
        while let Some(row) = self.next_stale() {
            let range = text.line_start_offset(row)..text.line_start_offset(row + 1);
            let plain = range.len() > LONGEST_COLORED;
            let too_long = !plain && range.len() > budget.longest;
            if too_long || (done > 0 && started.elapsed() >= budget.time) {
                return;
            }
            let before = self.state_before(row);
            if plain {
                self.store(row, Arc::default(), before);
            } else {
                let (spans, after) = color(&before, &text.slice(range).to_string());
                self.store(row, spans, after);
            }
            done += 1;
        }
    }

    /// The colored parts of a line, in order.
    pub fn spans(&self, row: usize) -> &[Span] {
        self.lines.get(row).map_or(&[], |line| &line.spans)
    }

    fn next_stale(&mut self) -> Option<usize> {
        let rest = self.lines.get(self.first_stale..).unwrap_or_default();
        let skipped = rest.iter().position(|line| line.stale);
        self.first_stale += skipped.unwrap_or(rest.len());
        skipped.map(|_| self.first_stale)
    }

    fn state_before(&self, row: usize) -> Arc<State> {
        let previous = row.checked_sub(1).and_then(|row| self.lines.get(row));
        let state = previous.and_then(|line| line.after.as_ref());
        Arc::clone(state.unwrap_or(&self.start))
    }

    fn store(&mut self, row: usize, spans: Arc<[Span]>, after: Arc<State>) {
        let changed = self.lines[row]
            .after
            .as_ref()
            .is_none_or(|old| *old != after);
        self.lines[row] = Line {
            after: Some(after),
            spans,
            stale: false,
        };
        if changed && let Some(next) = self.lines.get_mut(row + 1) {
            next.stale = true;
        }
    }
}

/// Parses one line, its line break included, from the state in front of it.
fn color(before: &Arc<State>, line: &str) -> (Arc<[Span]>, Arc<State>) {
    let mut state = State::clone(before);
    // A line syntect gives up on stays plain, and the next one goes on as if it were not there.
    let Ok(operations) = state.parser.parse_line(line, &SYNTAXES) else {
        return (Arc::default(), Arc::clone(before));
    };
    let mut spans = Vec::new();
    let mut cursor = 0;
    for (index, operation) in operations {
        push(&mut spans, cursor..index, &state.scopes);
        // An operation that does not fit the stack is skipped, as syntect's own painter does.
        let _ = state.scopes.apply(&operation);
        cursor = index;
    }
    push(&mut spans, cursor..line.len(), &state.scopes);
    // Lines that end where they began share one state instead of holding a copy each.
    let after = if state == **before {
        Arc::clone(before)
    } else {
        Arc::new(state)
    };
    (spans.into(), after)
}

fn push(spans: &mut Vec<Span>, range: std::ops::Range<usize>, scopes: &ScopeStack) {
    if range.is_empty() {
        return;
    }
    let Some(color) = color_of(scopes) else {
        return;
    };
    match spans.last_mut() {
        Some(last) if last.end == range.start && last.color == color => last.end = range.end,
        _ => spans.push(Span {
            start: range.start,
            end: range.end,
            color,
        }),
    }
}

#[cfg(test)]
mod tests;
