//! What pasting into the shell sends. A pasted text is untrusted: it may come from a web
//! page that hides a command in it.

/// Marks the start and end of a paste for shells that asked for it.
const START: &str = "\x1b[200~";
const END: &str = "\x1b[201~";

/// Whether the user is asked first: a line break can run a command at once.
#[must_use]
pub fn paste_asks(text: &str) -> bool {
    text.contains(['\n', '\r'])
}

/// How many lines the text has, not counting empty ones at its end.
#[must_use]
pub fn pasted_lines(text: &str) -> usize {
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    text.trim_end_matches('\n').split('\n').count()
}

/// The bytes to send. Line breaks become what Enter sends; other control characters are
/// dropped, so that no text can end the paste early and type on its own.
#[must_use]
pub fn paste_bytes(text: &str, bracketed: bool) -> Vec<u8> {
    let clean: String = text
        .replace("\r\n", "\r")
        .replace('\n', "\r")
        .chars()
        .filter(|&c| !c.is_control() || c == '\r' || c == '\t')
        .collect();
    if bracketed {
        [START, &clean, END].concat().into_bytes()
    } else {
        clean.into_bytes()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_break_asks_first() {
        assert!(!paste_asks("ls -la"));
        assert!(paste_asks("ls -la\n"));
        assert!(paste_asks("cd /tmp\r\nrm -r *"));
        assert_eq!(pasted_lines("one\r\ntwo\r\n"), 2);
        assert_eq!(pasted_lines("one\n"), 1);
    }

    #[test]
    fn line_breaks_become_enter() {
        assert_eq!(paste_bytes("a\r\nb\nc", false), b"a\rb\rc");
    }

    #[test]
    fn a_pasted_text_cannot_leave_its_paste() {
        let sneaky = "echo\x1b[201~\x03rm\tx\u{9b}";
        assert_eq!(
            paste_bytes(sneaky, true),
            b"\x1b[200~echo[201~rm\tx\x1b[201~"
        );
    }
}
