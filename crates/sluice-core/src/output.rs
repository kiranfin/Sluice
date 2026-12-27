//! What a program writes on a server, as lines fit to be shown. Nothing of it is trusted:
//! it may move the cursor, turn text around or never end a line.

mod escape;

use std::collections::VecDeque;

use crate::login_prompt::shown;
use escape::Escape;

/// How many lines are kept; the oldest go first.
const MAX_LINES: usize = 10_000;
/// How many letters of one line are kept.
const MAX_LETTERS: usize = 4_000;
/// How far apart tab stops are.
const TAB: usize = 8;

/// One line of output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutputLine {
    /// What it says, without anything that would act on the screen.
    pub text: String,
    /// Whether it came as error output.
    pub error: bool,
}

/// The lines of normal and error output in the order they began.
#[derive(Debug, Clone, Default)]
pub struct Output {
    lines: VecDeque<OutputLine>,
    /// How many lines have been thrown away at the front.
    dropped: usize,
    normal: Source,
    error: Source,
}

/// Where one of the two streams stands.
#[derive(Debug, Clone, Default)]
struct Source {
    /// Bytes of a letter that has not arrived whole.
    partial: Vec<u8>,
    escape: Escape,
    /// The number of its unfinished line, counted from the very first.
    open: Option<usize>,
    /// How many letters that line has.
    letters: usize,
    /// A carriage return came: the next letter starts the line over.
    returned: bool,
}

impl Output {
    /// Takes the next piece of one of the two streams, cut anywhere.
    pub fn push(&mut self, bytes: &[u8], error: bool) {
        let mut source = std::mem::take(self.source(error));
        for letter in decode(&mut source.partial, bytes).chars() {
            if !source.escape.swallows(letter) {
                self.take(&mut source, letter, error);
            }
        }
        *self.source(error) = source;
    }

    fn source(&mut self, error: bool) -> &mut Source {
        if error {
            &mut self.error
        } else {
            &mut self.normal
        }
    }

    fn take(&mut self, source: &mut Source, letter: char, error: bool) {
        match letter {
            '\n' => {
                // An empty line has no letter that would have begun it.
                self.line_of(source, error);
                source.open = None;
                source.returned = false;
            }
            '\r' => source.returned = true,
            '\t' => {
                let next = (source.letters / TAB + 1) * TAB;
                for _ in source.letters..next {
                    self.put(source, ' ', error);
                }
            }
            _ if shown(letter) => self.put(source, letter, error),
            _ => {}
        }
    }

    fn put(&mut self, source: &mut Source, letter: char, error: bool) {
        let returned = std::mem::take(&mut source.returned);
        let at = self.line_of(source, error);
        if returned {
            self.lines[at].text.clear();
            source.letters = 0;
        }
        if source.letters > MAX_LETTERS {
            return;
        }
        let cut = source.letters == MAX_LETTERS;
        self.lines[at].text.push(if cut { '…' } else { letter });
        source.letters += 1;
    }

    /// Where the unfinished line of a stream is, which begins here if there is none.
    fn line_of(&mut self, source: &mut Source, error: bool) -> usize {
        if let Some(at) = source.open.and_then(|line| line.checked_sub(self.dropped)) {
            return at;
        }
        if self.lines.len() == MAX_LINES {
            self.lines.pop_front();
            self.dropped += 1;
        }
        let text = String::new();
        self.lines.push_back(OutputLine { text, error });
        source.letters = 0;
        source.open = Some(self.dropped + self.lines.len() - 1);
        self.lines.len() - 1
    }

    /// How many lines there are.
    #[must_use]
    pub fn len(&self) -> usize {
        self.lines.len()
    }

    /// Whether nothing has been written.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    /// The line at `index`, the oldest kept one first.
    #[must_use]
    pub fn line(&self, index: usize) -> Option<&OutputLine> {
        self.lines.get(index)
    }

    /// How many of the oldest lines are gone.
    #[must_use]
    pub fn dropped(&self) -> usize {
        self.dropped
    }

    /// Everything that is kept, for the clipboard.
    #[must_use]
    pub fn text(&self) -> String {
        let lines: Vec<&str> = self.lines.iter().map(|line| line.text.as_str()).collect();
        lines.join("\n")
    }
}

/// The letters that `bytes` complete; an unfinished one waits in `partial`.
fn decode(partial: &mut Vec<u8>, bytes: &[u8]) -> String {
    partial.extend_from_slice(bytes);
    let mut text = String::new();
    let mut taken = 0;
    for chunk in partial.utf8_chunks() {
        text.push_str(chunk.valid());
        taken += chunk.valid().len();
        let invalid = chunk.invalid();
        // The start of a letter at the very end may still be completed.
        let unfinished =
            std::str::from_utf8(invalid).is_err_and(|error| error.error_len().is_none());
        if invalid.is_empty() || (unfinished && taken + invalid.len() == partial.len()) {
            continue;
        }
        text.push('\u{fffd}');
        taken += invalid.len();
    }
    partial.drain(..taken);
    text
}

#[cfg(test)]
mod tests;
