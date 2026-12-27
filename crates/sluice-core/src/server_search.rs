//! What is looked for on a server, what counts as a hit and where a search stops.

use std::ops::Range;

use crate::{EntryKind, IgnoreRules, RemotePath, ignore::wildcard};

/// A search that finds more is too wide to be read.
pub const MOST_HITS: usize = 1000;
/// So that one file full of the text does not fill the whole result.
pub const MOST_HITS_IN_FILE: usize = 50;
/// A line of a minified file can be megabytes long.
pub const MOST_LINE_LETTERS: usize = 300;
/// Bigger files are not read, they are rarely what is edited.
pub const MOST_FILE_BYTES: u64 = 20 * 1024 * 1024;

/// How much of a line stays in front of the text it was found for.
const LETTERS_BEFORE: usize = 60;

/// Where the text is looked for.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LookIn {
    /// In the names of files and folders.
    #[default]
    Names,
    /// In what the files hold.
    Contents,
}

/// What a search asks for.
#[derive(Debug, Clone)]
pub struct SearchQuestion {
    /// What was typed. In a name, `*` stands for any text.
    pub text: String,
    /// Names or contents.
    pub look_in: LookIn,
    /// Whether capitals matter.
    pub case_matters: bool,
    /// Names that are left out, with everything in them.
    pub left_out: IgnoreRules,
}

/// One thing that was found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SearchHit {
    /// A file or folder with a fitting name.
    Name {
        /// Where it is.
        path: RemotePath,
        /// Folder or file. A link counts as a file.
        kind: EntryKind,
    },
    /// A line of a file that holds the text.
    Line {
        /// The file.
        path: RemotePath,
        /// Its number, counted from 1.
        number: u64,
        /// The line around the text, cut to [`MOST_LINE_LETTERS`].
        line: String,
    },
}

impl SearchHit {
    /// The file or folder it is about.
    #[must_use]
    pub fn path(&self) -> &RemotePath {
        match self {
            Self::Name { path, .. } | Self::Line { path, .. } => path,
        }
    }
}

impl SearchQuestion {
    /// Whether there is anything to look for.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.text.trim_matches('*').is_empty()
    }

    /// The pattern a name has to fit as a whole. Without a `*` of its own, the text may
    /// stand anywhere in the name.
    fn name_pattern(&self) -> String {
        if self.text.contains('*') {
            self.text.clone()
        } else {
            format!("*{}*", self.text)
        }
    }

    /// Whether a name is a hit, where no server does the looking.
    #[must_use]
    pub fn takes_name(&self, name: &str) -> bool {
        if self.case_matters {
            wildcard(&self.name_pattern(), name)
        } else {
            wildcard(&self.name_pattern().to_lowercase(), &name.to_lowercase())
        }
    }

    /// The name pattern for `find`, in which only `*` has a meaning.
    #[must_use]
    pub fn find_pattern(&self) -> String {
        as_find_pattern(&self.name_pattern())
    }

    /// The ignored names as patterns for `find`.
    #[must_use]
    pub fn left_out_patterns(&self) -> Vec<String> {
        let patterns = self.left_out.patterns();
        patterns.iter().map(|name| as_find_pattern(name)).collect()
    }

    /// The text as it is, in small letters, in capitals and with a first capital. `BusyBox`
    /// ignores the case of plain letters only, so the common ways of writing are all given.
    #[must_use]
    pub fn spellings(&self) -> [String; 3] {
        let text = self.text.clone();
        if self.case_matters {
            return [text.clone(), text.clone(), text];
        }
        let small = text.to_lowercase();
        let mut letters = small.chars();
        let first = letters.next().map(char::to_uppercase);
        let capitalized = first.into_iter().flatten().chain(letters).collect();
        [small, text.to_uppercase(), capitalized]
    }

    /// Where the text stands in a shown name or line, to mark it there. The ranges are in
    /// bytes, in order and without overlaps.
    #[must_use]
    pub fn marks(&self, shown: &str) -> Vec<Range<usize>> {
        match self.look_in {
            LookIn::Names => {
                let mut from = 0;
                let pieces = self.text.split('*').filter(|piece| !piece.is_empty());
                pieces
                    .filter_map(|piece| {
                        let found = self.find(shown, piece, from)?;
                        from = found.end;
                        Some(found)
                    })
                    .collect()
            }
            LookIn::Contents => {
                let first = self.find(shown, &self.text, 0);
                std::iter::successors(first, |last| self.find(shown, &self.text, last.end))
                    .collect()
            }
        }
    }

    /// The line around the first time the text stands in it, short enough to be shown.
    #[must_use]
    pub fn cut_line(&self, line: &str) -> String {
        let line = line.trim_end_matches('\r');
        if line.chars().count() <= MOST_LINE_LETTERS {
            return line.to_owned();
        }
        let found = self
            .find(line, &self.text, 0)
            .map_or(0, |found| found.start);
        let before = line[..found].chars().count();
        let skipped = before.saturating_sub(LETTERS_BEFORE);
        line.chars().skip(skipped).take(MOST_LINE_LETTERS).collect()
    }

    /// The first place of `piece` in `shown` at or behind the byte `from`.
    fn find(&self, shown: &str, piece: &str, from: usize) -> Option<Range<usize>> {
        if piece.is_empty() {
            return None;
        }
        if self.case_matters {
            let at = from + shown.get(from..)?.find(piece)?;
            return Some(at..at + piece.len());
        }
        // Small letters may take more or fewer bytes, so each byte remembers where it came
        // from.
        let (mut small, mut origin) = (String::new(), Vec::new());
        for (start, character) in shown.get(from..)?.char_indices() {
            small.extend(character.to_lowercase());
            let whole = from + start..from + start + character.len_utf8();
            origin.resize(small.len(), whole);
        }
        let piece = piece.to_lowercase();
        let at = small.find(&piece)?;
        Some(origin[at].start..origin[at + piece.len() - 1].end)
    }
}

/// `pattern` with everything `find` reads in its own way taken literally, except `*`.
fn as_find_pattern(pattern: &str) -> String {
    let mut escaped = String::with_capacity(pattern.len());
    for letter in pattern.chars() {
        if matches!(letter, '?' | '[' | ']' | '\\') {
            escaped.push('\\');
        }
        escaped.push(letter);
    }
    escaped
}

/// Takes hits in until the search has enough.
#[derive(Debug, Default)]
pub struct HitCount {
    all: usize,
    /// The file of the last line, and how many lines it had.
    last_file: Option<(RemotePath, usize)>,
}

impl HitCount {
    /// Whether the hit is still wanted. The lines of one file come one after the other.
    pub fn takes(&mut self, hit: &SearchHit) -> bool {
        if self.is_full() {
            return false;
        }
        if let SearchHit::Line { path, .. } = hit {
            match &mut self.last_file {
                Some((file, lines)) if file == path => {
                    if *lines >= MOST_HITS_IN_FILE {
                        return false;
                    }
                    *lines += 1;
                }
                _ => self.last_file = Some((path.clone(), 1)),
            }
        }
        self.all += 1;
        true
    }

    /// Whether no more hits are taken.
    #[must_use]
    pub fn is_full(&self) -> bool {
        self.all >= MOST_HITS
    }
}

#[cfg(test)]
mod tests;
