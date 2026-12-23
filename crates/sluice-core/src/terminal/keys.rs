//! What a key sends to the shell, as xterm does it.

/// A key as it was pressed.
#[derive(Debug, Clone, Copy, Default)]
pub struct KeyPress<'a> {
    /// The name of the key, such as `a`, `enter` or `up`.
    pub key: &'a str,
    /// Whether Control was held.
    pub control: bool,
    /// Whether Alt was held.
    pub alt: bool,
    /// Whether Shift was held.
    pub shift: bool,
    /// What the key would type, if it types anything.
    pub typed: Option<&'a str>,
}

/// The bytes for keys that do not simply type a character. `None` for the others: their
/// characters arrive as typed text, which also covers umlauts and dead keys.
///
/// `application_cursor` is set by full screen programs that want other codes for the arrows.
#[must_use]
pub fn key_bytes(press: &KeyPress<'_>, application_cursor: bool) -> Option<Vec<u8>> {
    // AltGr is Control and Alt together and types characters such as `{` and `@`.
    if press.control && press.alt && press.typed.is_some() {
        return None;
    }
    // Windows closes the window and opens its system menu with these.
    if press.alt && matches!(press.key, "f4" | "space") {
        return None;
    }
    special(press, application_cursor).or_else(|| character(press))
}

/// Keys with a name of their own.
fn special(press: &KeyPress<'_>, application_cursor: bool) -> Option<Vec<u8>> {
    let with_alt = |bytes: &[u8]| {
        let escape: &[u8] = if press.alt { b"\x1b" } else { b"" };
        Some([escape, bytes].concat())
    };
    match press.key {
        "enter" => with_alt(b"\r"),
        "escape" => with_alt(b"\x1b"),
        "backspace" if press.control => with_alt(b"\x08"),
        "backspace" => with_alt(b"\x7f"),
        "tab" if press.shift => Some(b"\x1b[Z".to_vec()),
        "tab" => Some(b"\t".to_vec()),
        "up" => Some(cursor_key(press, 'A', application_cursor)),
        "down" => Some(cursor_key(press, 'B', application_cursor)),
        "right" => Some(cursor_key(press, 'C', application_cursor)),
        "left" => Some(cursor_key(press, 'D', application_cursor)),
        "home" => Some(cursor_key(press, 'H', application_cursor)),
        "end" => Some(cursor_key(press, 'F', application_cursor)),
        "f1" => Some(cursor_key(press, 'P', true)),
        "f2" => Some(cursor_key(press, 'Q', true)),
        "f3" => Some(cursor_key(press, 'R', true)),
        "f4" => Some(cursor_key(press, 'S', true)),
        key => numbered(key).map(|number| numbered_key(press, number)),
    }
}

/// Control, Shift and Alt as the number xterm adds to a key.
fn modifier(press: &KeyPress<'_>) -> Option<u8> {
    let sum = u8::from(press.shift) + 2 * u8::from(press.alt) + 4 * u8::from(press.control);
    (sum > 0).then_some(sum + 1)
}

fn cursor_key(press: &KeyPress<'_>, letter: char, application: bool) -> Vec<u8> {
    match modifier(press) {
        Some(held) => format!("\x1b[1;{held}{letter}").into_bytes(),
        None if application => format!("\x1bO{letter}").into_bytes(),
        None => format!("\x1b[{letter}").into_bytes(),
    }
}

/// Keys that are sent as a number followed by `~`.
fn numbered(key: &str) -> Option<u8> {
    let number = match key {
        "insert" => 2,
        "delete" => 3,
        "pageup" => 5,
        "pagedown" => 6,
        "f5" => 15,
        "f6" => 17,
        "f7" => 18,
        "f8" => 19,
        "f9" => 20,
        "f10" => 21,
        "f11" => 23,
        "f12" => 24,
        _ => return None,
    };
    Some(number)
}

fn numbered_key(press: &KeyPress<'_>, number: u8) -> Vec<u8> {
    match modifier(press) {
        Some(held) => format!("\x1b[{number};{held}~").into_bytes(),
        None => format!("\x1b[{number}~").into_bytes(),
    }
}

/// Characters held together with Control or Alt.
fn character(press: &KeyPress<'_>) -> Option<Vec<u8>> {
    if press.control {
        let code = control_code(press.key)?;
        let escape: &[u8] = if press.alt { b"\x1b" } else { b"" };
        return Some([escape, &[code]].concat());
    }
    if press.alt {
        let typed = press.typed.or_else(|| {
            let mut letters = press.key.chars();
            letters.next().filter(|_| letters.next().is_none())?;
            Some(press.key)
        })?;
        return Some([b"\x1b".as_slice(), typed.as_bytes()].concat());
    }
    None
}

/// The control character of a key, such as 3 for Ctrl+C.
fn control_code(key: &str) -> Option<u8> {
    match key {
        "space" => Some(0),
        "[" => Some(27),
        "\\" => Some(28),
        "]" => Some(29),
        "^" => Some(30),
        "_" | "-" | "/" => Some(31),
        _ => match key.as_bytes() {
            [letter] if letter.is_ascii_alphabetic() => Some(letter.to_ascii_lowercase() & 0x1f),
            _ => None,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(key: &str) -> KeyPress<'_> {
        KeyPress {
            key,
            ..KeyPress::default()
        }
    }

    fn control(key: &str) -> KeyPress<'_> {
        KeyPress {
            control: true,
            ..press(key)
        }
    }

    fn sent(press: &KeyPress<'_>) -> Option<Vec<u8>> {
        key_bytes(press, false)
    }

    #[test]
    fn named_keys_send_their_codes() {
        assert_eq!(sent(&press("enter")), Some(b"\r".to_vec()));
        assert_eq!(sent(&press("backspace")), Some(b"\x7f".to_vec()));
        assert_eq!(sent(&press("tab")), Some(b"\t".to_vec()));
        assert_eq!(sent(&press("delete")), Some(b"\x1b[3~".to_vec()));
        assert_eq!(sent(&press("f1")), Some(b"\x1bOP".to_vec()));
        assert_eq!(sent(&press("f5")), Some(b"\x1b[15~".to_vec()));
    }

    #[test]
    fn full_screen_programs_get_other_arrows() {
        assert_eq!(key_bytes(&press("up"), false), Some(b"\x1b[A".to_vec()));
        assert_eq!(key_bytes(&press("up"), true), Some(b"\x1bOA".to_vec()));
        let word_left = control("left");
        assert_eq!(key_bytes(&word_left, true), Some(b"\x1b[1;5D".to_vec()));
    }

    #[test]
    fn control_letters_are_control_characters() {
        assert_eq!(sent(&control("c")), Some(vec![3]));
        assert_eq!(sent(&control("w")), Some(vec![23]));
        assert_eq!(sent(&control("k")), Some(vec![11]));
        assert_eq!(sent(&control("space")), Some(vec![0]));
        assert_eq!(sent(&control(",")), None);
    }

    #[test]
    fn alt_puts_an_escape_in_front() {
        let back = KeyPress {
            alt: true,
            typed: Some("b"),
            ..press("b")
        };
        assert_eq!(sent(&back), Some(b"\x1bb".to_vec()));
    }

    #[test]
    fn characters_are_left_to_the_text_input() {
        let letter = KeyPress {
            typed: Some("a"),
            ..press("a")
        };
        assert_eq!(sent(&letter), None);
        assert_eq!(sent(&press("space")), None);
        let alt_gr = KeyPress {
            control: true,
            alt: true,
            typed: Some("@"),
            ..press("q")
        };
        assert_eq!(sent(&alt_gr), None);
    }

    #[test]
    fn alt_f4_stays_with_windows() {
        let close = KeyPress {
            alt: true,
            ..press("f4")
        };
        assert_eq!(sent(&close), None);
    }
}
