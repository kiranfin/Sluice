//! What differs between two versions of a file: what can be shown line by line, and what only
//! a note can say.

use crate::{Encoding, LineEnding, TextFile};

/// Files up to this many bytes are compared line by line.
pub const CONTRAST_LIMIT: u64 = 1024 * 1024;

/// A difference in how two versions are stored, which their lines do not show.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Note {
    /// The old and the new encoding.
    Encoding(Encoding, Encoding),
    /// How the lines ended and how they end now.
    LineEnds(LineEnding, LineEnding),
    /// Only one of the two ends with a line break; says whether the old one did.
    LastBreak(bool),
}

/// Two versions of a file, one against the other.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Contrast {
    /// Byte for byte the same.
    Same,
    /// At least one of them is not text.
    NotText,
    /// The same text, stored differently.
    Stored(Vec<Note>),
    /// The lines differ. Both texts end their lines with a line feed, the last one too.
    Lines {
        /// The text before.
        old: String,
        /// The text after.
        new: String,
        /// What differs besides.
        notes: Vec<Note>,
    },
}

/// The text with plain line feeds, the last line ended as well.
fn lines(file: &TextFile) -> String {
    let mut text = file.text.replace("\r\n", "\n");
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    text
}

fn notes(old: &TextFile, new: &TextFile) -> Vec<Note> {
    let mut notes = Vec::new();
    let (before, after) = (old.format, new.format);
    if before.encoding != after.encoding {
        notes.push(Note::Encoding(before.encoding, after.encoding));
    }
    if before.line_ending != after.line_ending {
        notes.push(Note::LineEnds(before.line_ending, after.line_ending));
    }
    let ends = |file: &TextFile| file.text.ends_with('\n');
    if !old.text.is_empty() && !new.text.is_empty() && ends(old) != ends(new) {
        notes.push(Note::LastBreak(ends(old)));
    }
    notes
}

impl Contrast {
    /// Compares the bytes of two versions.
    #[must_use]
    pub fn of(old: &[u8], new: &[u8]) -> Self {
        if old == new {
            return Self::Same;
        }
        let (Some(before), Some(after)) = (TextFile::decode(old), TextFile::decode(new)) else {
            return Self::NotText;
        };
        let mut notes = notes(&before, &after);
        let (old, new) = (lines(&before), lines(&after));
        if old != new {
            return Self::Lines { old, new, notes };
        }
        // Both mix line ends, in different places.
        if notes.is_empty() {
            let mixed = (before.format.line_ending, after.format.line_ending);
            notes.push(Note::LineEnds(mixed.0, mixed.1));
        }
        Self::Stored(notes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stored(old: &str, new: &str) -> Vec<Note> {
        match Contrast::of(old.as_bytes(), new.as_bytes()) {
            Contrast::Stored(notes) => notes,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn the_same_bytes_are_the_same_and_a_picture_is_not_text() {
        assert_eq!(Contrast::of(b"a\n", b"a\n"), Contrast::Same);
        assert_eq!(Contrast::of(b"\0png", b"a"), Contrast::NotText);
    }

    #[test]
    fn line_ends_the_last_break_and_the_encoding_get_a_note() {
        let crlf = Note::LineEnds(LineEnding::Crlf, LineEnding::Lf);
        assert_eq!(stored("a\r\nb\r\n", "a\nb\n"), [crlf]);
        assert_eq!(stored("a\nb\n", "a\nb"), [Note::LastBreak(true)]);
        let marked = Note::Encoding(Encoding::Utf8Bom, Encoding::Utf8);
        assert_eq!(stored("\u{feff}a\n", "a\n"), [marked]);
    }

    #[test]
    fn mixed_line_ends_in_other_places_are_told_of_too() {
        let notes = stored("a\r\nb\nc\n", "a\nb\r\nc\n");

        assert_eq!(
            notes,
            [Note::LineEnds(LineEnding::Mixed, LineEnding::Mixed)]
        );
    }

    #[test]
    fn changed_lines_come_with_line_feeds_and_their_notes() {
        let found = Contrast::of(b"a\r\nb", b"a\nc\n");

        let Contrast::Lines { old, new, notes } = found else {
            panic!("{found:?}");
        };
        assert_eq!((old.as_str(), new.as_str()), ("a\nb\n", "a\nc\n"));
        assert_eq!(notes.len(), 2);
    }

    #[test]
    fn an_empty_file_stays_empty() {
        let found = Contrast::of(b"", b"a");

        let Contrast::Lines { old, notes, .. } = found else {
            panic!("{found:?}");
        };
        assert_eq!(old, "");
        assert_eq!(notes, []);
    }
}
