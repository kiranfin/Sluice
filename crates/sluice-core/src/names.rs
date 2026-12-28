//! Which names a file may have. Names from a server are untrusted: one that Windows reads
//! as something else than a plain file in the chosen folder is never written.

use std::borrow::Cow;

/// Characters Windows gives a meaning of their own, separators and stream colons included.
const FORBIDDEN: [char; 9] = ['\\', '/', ':', '*', '?', '"', '<', '>', '|'];
/// Names Windows reserves for devices, with or without an extension.
const DEVICES: [&str; 6] = ["con", "prn", "aux", "nul", "conin$", "conout$"];
/// Device names followed by a digit.
const NUMBERED_DEVICES: [&str; 2] = ["com", "lpt"];

/// Why a name cannot be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NameError {
    /// Nothing was given.
    Empty,
    /// It holds a character that is not allowed.
    Characters,
    /// It means a folder or a device.
    Reserved,
    /// Windows would silently drop its end.
    Trailing,
}

/// A name as it may be drawn. Line breaks would push it out of its row, and marks that turn
/// the direction of writing would let `gpj.exe` pass for a picture, so both show as a sign.
/// Each sign takes as many bytes as what it stands for, so that places in the name hold.
#[must_use]
pub fn shown_name(name: &str) -> Cow<'_, str> {
    signed(name, |c| c.is_control() || misleads(c))
}

/// Text that may hold a name or words of a server, as it may be drawn: like a name, but it
/// may run over several lines.
#[must_use]
pub fn shown_text(text: &str) -> Cow<'_, str> {
    signed(text, |c| {
        (c.is_control() && !matches!(c, '\n' | '\r' | '\t')) || misleads(c)
    })
}

/// Marks that break a line or turn the direction of writing without being control characters.
fn misleads(c: char) -> bool {
    matches!(c, '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

fn signed(text: &str, breaks: impl Fn(char) -> bool) -> Cow<'_, str> {
    if !text.contains(&breaks) {
        return Cow::Borrowed(text);
    }
    let sign = |c: char| match c.len_utf8() {
        _ if !breaks(c) => c,
        1 => '?',
        2 => '¿',
        _ => '\u{fffd}',
    };
    Cow::Owned(text.chars().map(sign).collect())
}

/// Checks that `name` is a plain name that stays in its folder.
///
/// # Errors
///
/// Says what is wrong with it.
pub fn check_name(name: &str) -> Result<(), NameError> {
    if name.is_empty() {
        return Err(NameError::Empty);
    }
    if name == "." || name == ".." || is_device(name) {
        return Err(NameError::Reserved);
    }
    if name.contains(FORBIDDEN) || name.chars().any(char::is_control) {
        return Err(NameError::Characters);
    }
    if name.ends_with(['.', ' ']) {
        return Err(NameError::Trailing);
    }
    Ok(())
}

fn is_device(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or_default().trim_end();
    let stem = stem.to_ascii_lowercase();
    if DEVICES.contains(&stem.as_str()) {
        return true;
    }
    NUMBERED_DEVICES.iter().any(|device| {
        stem.strip_prefix(device).is_some_and(|number| {
            let mut digits = number.chars();
            // Windows counts the raised digits as digits here too.
            let digit = matches!(digits.next(), Some('1'..='9' | '¹' | '²' | '³'));
            digit && digits.next().is_none()
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_names_pass() {
        for name in ["index.html", ".htaccess", "Über uns.txt", "com", "console"] {
            assert_eq!(check_name(name), Ok(()), "{name}");
        }
    }

    #[test]
    fn what_would_mislead_shows_as_a_sign_of_the_same_length() {
        for name in ["index.html", "שלום\u{200f}.txt", "👩\u{200d}💻.md"] {
            assert!(matches!(shown_name(name), Cow::Borrowed(_)), "{name}");
        }
        let odd = "a\nb\u{85}c\u{202e}gpj.exe";
        let shown = shown_name(odd);
        assert_eq!(shown, "a?b¿c\u{fffd}gpj.exe");
        assert_eq!(shown.len(), odd.len());
    }

    #[test]
    fn text_keeps_its_lines_and_nothing_that_misleads() {
        let plain = "one\r\ntwo\n\tthree";
        assert!(matches!(shown_text(plain), Cow::Borrowed(_)));
        assert_eq!(
            shown_text("a\u{1b}[2J\n\u{202e}gpj.exe"),
            "a?[2J\n\u{fffd}gpj.exe"
        );
    }

    #[test]
    fn hostile_names_are_refused() {
        let hostile = [
            "",
            ".",
            "..",
            "a/b",
            r"a\b",
            r"..\..\boot.ini",
            "C:",
            "file.txt:stream",
            "what?",
            "a\nb",
            "CON",
            "nul.txt",
            "Com1.log",
            "lpt9",
            "CONIN$",
            "conout$.txt",
            "COM¹",
            "com².log",
            "LPT³",
            "trailing.",
            "trailing ",
            "...",
        ];
        for name in hostile {
            assert!(check_name(name).is_err(), "{name:?}");
        }
    }
}
