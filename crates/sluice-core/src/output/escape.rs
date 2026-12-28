//! Escape sequences, which colors and cursor movements are written in. They are left out.

/// How far into a sequence the output is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Escape {
    #[default]
    Outside,
    Started,
    /// One with further letters before its last, such as the choice of a character set.
    Short,
    /// `ESC [`, ended by a letter or sign from `@` to `~`.
    Control,
    /// A text such as a window title, ended by a bell or `ESC \`.
    Text,
    TextEnding,
}

impl Escape {
    /// Whether `letter` belongs to a sequence. A line break ends every sequence, so that a
    /// broken one never swallows what follows.
    pub(super) fn swallows(&mut self, letter: char) -> bool {
        if letter == '\n' {
            *self = Self::Outside;
            return false;
        }
        if *self == Self::Outside && letter != '\u{1b}' {
            return false;
        }
        *self = match (*self, letter) {
            (Self::Outside, _) => Self::Started,
            (Self::Started, '[') | (Self::Control, ..='?' | '\u{7f}'..) => Self::Control,
            (Self::Started | Self::Short, ' '..='/') => Self::Short,
            (Self::Text, '\u{1b}') => Self::TextEnding,
            // A text goes on until a bell or `ESC \`.
            (Self::Started, ']' | 'P' | 'X' | '^' | '_')
            | (Self::Text, ..='\u{6}' | '\u{8}'..)
            | (Self::TextEnding, ..='[' | ']'..) => Self::Text,
            _ => Self::Outside,
        };
        true
    }
}
