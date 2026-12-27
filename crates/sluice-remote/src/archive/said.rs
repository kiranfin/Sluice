//! What a script of the archives says: its output line by line, and why it gave up.

use sluice_core::Refusal;

use super::ArchiveFailure;
use crate::{
    Finish, RemoteError,
    ssh::unpacking::{CHANGED, CONTROL, LINK_OUTSIDE, MISSING, MISSING_PROGRAM, OUTSIDE, TAKEN},
};

/// A line longer than this is no line of a listing.
const LONGEST_LINE: usize = 16 * 1024;
/// How much of the error output is kept, the end of it.
const ERRORS_KEPT: usize = 4 * 1024;
/// How much of a line of the server is shown.
const SHOWN_LETTERS: usize = 200;

/// The output of a script, cut into lines.
#[derive(Default)]
pub(super) struct Lines(Vec<u8>);

impl Lines {
    /// The lines that are whole after `bytes`, or `None` if one does not end.
    pub(super) fn take(&mut self, bytes: &[u8]) -> Option<Vec<String>> {
        self.0.extend_from_slice(bytes);
        let mut lines = Vec::new();
        let mut taken = 0;
        while let Some(end) = self.0[taken..].iter().position(|byte| *byte == b'\n') {
            let line = &self.0[taken..taken + end];
            lines.push(String::from_utf8_lossy(line).into_owned());
            taken += end + 1;
        }
        self.0.drain(..taken);
        (self.0.len() <= LONGEST_LINE).then_some(lines)
    }
}

/// The end of the error output, which says why a script gave up.
#[derive(Default)]
pub(super) struct Errors(Vec<u8>);

impl Errors {
    pub(super) fn take(&mut self, bytes: &[u8]) {
        self.0.extend_from_slice(bytes);
        let over = self.0.len().saturating_sub(ERRORS_KEPT);
        self.0.drain(..over);
    }

    /// Why the script that ended like `finish` failed.
    pub(super) fn failure(&self, finish: &Finish) -> ArchiveFailure {
        let text = String::from_utf8_lossy(&self.0);
        let code = match finish {
            Finish::Code(code) => *code,
            Finish::NoCommands => return ArchiveFailure::Remote(RemoteError::NoShell),
            Finish::Lost => return ArchiveFailure::Remote(RemoteError::Disconnected),
            _ => return ArchiveFailure::Program(last_line(&text)),
        };
        match code {
            CHANGED => ArchiveFailure::Changed,
            CONTROL => ArchiveFailure::Refused(Refusal::ControlName(String::new())),
            OUTSIDE => ArchiveFailure::Refused(outside(&text)),
            TAKEN => ArchiveFailure::Taken,
            MISSING => ArchiveFailure::Missing(missing(&text)),
            // `unzip` of BusyBox does not say before that it needs a password.
            _ if text.contains("encrypt") => ArchiveFailure::Refused(Refusal::Encrypted),
            _ => ArchiveFailure::Program(last_line(&text)),
        }
    }
}

/// The link that the script named behind its marker, and where it points to.
fn outside(text: &str) -> Refusal {
    let mut lines = text
        .lines()
        .skip_while(|line| *line != LINK_OUTSIDE)
        .skip(1);
    Refusal::LinkOutside {
        link: shown(lines.next().unwrap_or_default()),
        target: shown(lines.next().unwrap_or_default()),
    }
}

fn missing(text: &str) -> String {
    let named = text
        .lines()
        .find_map(|line| line.strip_prefix(MISSING_PROGRAM));
    shown(named.unwrap_or_default())
}

fn last_line(text: &str) -> String {
    let line = text.lines().rev().find(|line| !line.trim().is_empty());
    shown(line.unwrap_or_default())
}

/// Words of a server as they may be shown: no control characters and not too long.
fn shown(line: &str) -> String {
    line.chars()
        .filter(|letter| !letter.is_control())
        .take(SHOWN_LETTERS)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn failed(code: u32, errors: &str) -> ArchiveFailure {
        let mut said = Errors::default();
        said.take(errors.as_bytes());
        said.failure(&Finish::Code(code))
    }

    #[test]
    fn lines_come_together_from_their_pieces() {
        let mut lines = Lines::default();
        assert_eq!(lines.take(b"one\ntw").unwrap(), ["one"]);
        assert_eq!(lines.take(b"o\n\nthree").unwrap(), ["two", ""]);
        assert_eq!(lines.take(&[b'x'; LONGEST_LINE]), None);
    }

    #[test]
    fn the_exit_code_says_why_and_the_error_output_names_it() {
        let out = failed(OUTSIDE, "noise\nsluice-outside\nshop/uploads\n/etc\n");
        assert!(matches!(
            out,
            ArchiveFailure::Refused(Refusal::LinkOutside { link, target })
                if link == "shop/uploads" && target == "/etc"
        ));
        let gone = failed(MISSING, "sluice-missing unzip\n");
        assert!(matches!(gone, ArchiveFailure::Missing(program) if program == "unzip"));
        assert!(matches!(failed(TAKEN, ""), ArchiveFailure::Taken));
        let password = failed(7, "unzip: zip flag 1 (encryption) is not supported\n");
        assert!(matches!(
            password,
            ArchiveFailure::Refused(Refusal::Encrypted)
        ));
        let full = failed(7, "tar: write error: No space left on device\u{7}\n\n");
        assert!(matches!(
            full,
            ArchiveFailure::Program(line) if line == "tar: write error: No space left on device"
        ));
    }
}
