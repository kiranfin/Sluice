//! A file's bytes as text and back. What the user did not touch has to reach the server
//! byte for byte, so the encoding and the line ends are remembered and put back.

use std::borrow::Cow;

use serde::{Deserialize, Serialize};

/// Files up to this many bytes are edited with colors; typing stays smooth that far.
const COLORED_LIMIT: u64 = 1024 * 1024;
/// Larger files than this are not opened in the built-in editor.
const PLAIN_LIMIT: u64 = 10 * COLORED_LIMIT;
/// A zero byte within this many first bytes marks a file that is not text.
const PROBED: usize = 8 * 1024;

const UTF8_MARK: &[u8] = &[0xEF, 0xBB, 0xBF];
const UTF16_LE_MARK: &[u8] = &[0xFF, 0xFE];
const UTF16_BE_MARK: &[u8] = &[0xFE, 0xFF];

/// What Windows-1252 has from byte 0x80 to 0x9F, where it differs from Unicode. The five
/// bytes it leaves open stand for the control characters of the same number.
const WINDOWS_1252_HIGH: [char; 32] = [
    '\u{20AC}', '\u{81}', '\u{201A}', '\u{192}', '\u{201E}', '\u{2026}', '\u{2020}', '\u{2021}',
    '\u{2C6}', '\u{2030}', '\u{160}', '\u{2039}', '\u{152}', '\u{8D}', '\u{17D}', '\u{8F}',
    '\u{90}', '\u{2018}', '\u{2019}', '\u{201C}', '\u{201D}', '\u{2022}', '\u{2013}', '\u{2014}',
    '\u{2DC}', '\u{2122}', '\u{161}', '\u{203A}', '\u{153}', '\u{9D}', '\u{17E}', '\u{178}',
];

/// How the built-in editor opens a file of a given size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Opening {
    /// With syntax colors.
    Colored,
    /// Without them, so that typing stays smooth.
    Plain,
    /// Not at all.
    Refused,
}

impl Opening {
    /// The way for a file of `bytes` bytes.
    #[must_use]
    pub fn of(bytes: u64) -> Self {
        if bytes <= COLORED_LIMIT {
            Self::Colored
        } else if bytes <= PLAIN_LIMIT {
            Self::Plain
        } else {
            Self::Refused
        }
    }
}

/// How the characters of a file are stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Encoding {
    /// UTF-8 without a byte order mark.
    Utf8,
    /// UTF-8 behind a byte order mark.
    Utf8Bom,
    /// UTF-16, low byte first, behind its mark.
    Utf16Le,
    /// UTF-16, high byte first, behind its mark.
    Utf16Be,
    /// What is read as none of the others.
    Windows1252,
}

/// How the lines of a file end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LineEnding {
    /// Line feed, also for a file of one line.
    Lf,
    /// Carriage return and line feed, on every line.
    Crlf,
    /// Both. Each line stays as it is, and new ones get a line feed.
    Mixed,
}

impl LineEnding {
    fn of(text: &str) -> Self {
        let pairs = text.matches("\r\n").count();
        if pairs == 0 {
            Self::Lf
        } else if pairs == text.matches('\n').count() && !text.contains("\r\r\n") {
            Self::Crlf
        } else {
            Self::Mixed
        }
    }

    /// Gives `text` as edited these line ends. Text pasted from elsewhere may have brought
    /// others along.
    fn restore(self, text: &str) -> Cow<'_, str> {
        let unix = || {
            if text.contains("\r\n") {
                Cow::Owned(text.replace("\r\n", "\n"))
            } else {
                Cow::Borrowed(text)
            }
        };
        match self {
            Self::Lf => unix(),
            Self::Crlf => Cow::Owned(unix().replace('\n', "\r\n")),
            Self::Mixed => Cow::Borrowed(text),
        }
    }
}

/// What it takes to write text back the way it was read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextFormat {
    /// How the characters are stored.
    pub encoding: Encoding,
    /// How the lines end.
    pub line_ending: LineEnding,
}

/// Characters that were typed into a Windows-1252 file and that it cannot hold.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("Windows-1252 has no {0:?}")]
pub struct Unmappable(pub Vec<char>);

impl TextFormat {
    /// The bytes for `text`, whose lines may end in line feeds alone.
    ///
    /// # Errors
    ///
    /// [`Unmappable`] with each character the encoding lacks, once.
    pub fn encode(self, text: &str) -> Result<Vec<u8>, Unmappable> {
        let text = self.line_ending.restore(text);
        let utf16 = text.encode_utf16();
        Ok(match self.encoding {
            Encoding::Utf8 => text.into_owned().into_bytes(),
            Encoding::Utf8Bom => [UTF8_MARK, text.as_bytes()].concat(),
            Encoding::Utf16Le => {
                let units = utf16.flat_map(u16::to_le_bytes);
                UTF16_LE_MARK.iter().copied().chain(units).collect()
            }
            Encoding::Utf16Be => {
                let units = utf16.flat_map(u16::to_be_bytes);
                UTF16_BE_MARK.iter().copied().chain(units).collect()
            }
            Encoding::Windows1252 => to_windows_1252(&text)?,
        })
    }
}

/// The text of a file, ready to be edited.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextFile {
    /// The content. With [`LineEnding::Crlf`] its lines end in line feeds alone, so that
    /// editing does not have to care.
    pub text: String,
    /// How to write it back.
    pub format: TextFormat,
}

impl TextFile {
    /// Reads the bytes of a file, or `None` if they are not text.
    #[must_use]
    pub fn decode(bytes: &[u8]) -> Option<Self> {
        let (encoding, text) = characters(bytes)?;
        let line_ending = LineEnding::of(&text);
        let text = match line_ending {
            LineEnding::Crlf => text.replace("\r\n", "\n"),
            LineEnding::Lf | LineEnding::Mixed => text,
        };
        Some(Self {
            text,
            format: TextFormat {
                encoding,
                line_ending,
            },
        })
    }
}

fn characters(bytes: &[u8]) -> Option<(Encoding, String)> {
    if let Some(units) = bytes.strip_prefix(UTF16_LE_MARK) {
        return Some((Encoding::Utf16Le, from_utf16(units, u16::from_le_bytes)?));
    }
    if let Some(units) = bytes.strip_prefix(UTF16_BE_MARK) {
        return Some((Encoding::Utf16Be, from_utf16(units, u16::from_be_bytes)?));
    }
    if bytes.iter().take(PROBED).any(|byte| *byte == 0) {
        return None;
    }
    let marked = bytes.strip_prefix(UTF8_MARK);
    Some(if let Some(Ok(text)) = marked.map(std::str::from_utf8) {
        (Encoding::Utf8Bom, text.to_owned())
    } else if let Ok(text) = std::str::from_utf8(bytes) {
        (Encoding::Utf8, text.to_owned())
    } else {
        (Encoding::Windows1252, from_windows_1252(bytes))
    })
}

/// `None` for half a character, which could not be written back.
fn from_utf16(bytes: &[u8], unit: fn([u8; 2]) -> u16) -> Option<String> {
    let (pairs, []) = bytes.as_chunks::<2>() else {
        return None;
    };
    let units = pairs.iter().map(|pair| unit(*pair));
    char::decode_utf16(units).collect::<Result<_, _>>().ok()
}

fn from_windows_1252(bytes: &[u8]) -> String {
    let character = |byte: &u8| {
        let high = usize::from(*byte).checked_sub(0x80);
        let special = high.and_then(|at| WINDOWS_1252_HIGH.get(at));
        special.copied().unwrap_or(char::from(*byte))
    };
    bytes.iter().map(character).collect()
}

fn to_windows_1252(text: &str) -> Result<Vec<u8>, Unmappable> {
    let mut bytes = Vec::with_capacity(text.len());
    let mut missing = Vec::new();
    for character in text.chars() {
        let byte = match u8::try_from(character) {
            Ok(byte) if !(0x80..=0x9F).contains(&byte) => Some(byte),
            _ => (0x80..=0x9F)
                .zip(WINDOWS_1252_HIGH)
                .find_map(|(byte, special)| (special == character).then_some(byte)),
        };
        match byte {
            Some(byte) => bytes.push(byte),
            None if !missing.contains(&character) => missing.push(character),
            None => {}
        }
    }
    if missing.is_empty() {
        Ok(bytes)
    } else {
        Err(Unmappable(missing))
    }
}

#[cfg(test)]
mod tests;
