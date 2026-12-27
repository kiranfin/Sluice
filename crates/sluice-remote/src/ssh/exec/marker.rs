//! Keeping back what an output says before its marker has come.

/// Follows one of the two outputs.
pub(in crate::ssh) struct Marker {
    sign: Vec<u8>,
    /// What may still be the start of the sign.
    held: Vec<u8>,
    passed: bool,
}

/// What a piece of output turns out to be.
#[derive(Debug, PartialEq, Eq)]
pub(in crate::ssh) enum Passed {
    /// Nothing to show, or nothing yet.
    Nothing,
    /// Output of the command.
    Output(Vec<u8>),
    /// The script could not enter the folder.
    NoFolder,
}

/// What follows the sign in its own line.
const START: &[u8] = b"\n";
const NO_FOLDER: &[u8] = b"-nofolder\n";

impl Marker {
    pub(in crate::ssh) fn new(sign: &str) -> Self {
        Self {
            sign: sign.as_bytes().to_vec(),
            held: Vec::new(),
            passed: false,
        }
    }

    pub(in crate::ssh) fn has_passed(&self) -> bool {
        self.passed
    }

    pub(in crate::ssh) fn pass(&mut self, data: &[u8]) -> Passed {
        if self.passed {
            return Passed::Output(data.to_vec());
        }
        self.held.extend_from_slice(data);
        let size = self.sign.len();
        let Some(at) = self.held.windows(size).position(|part| part == self.sign) else {
            // Only an unfinished sign at the end is of any use.
            let useless = self.held.len().saturating_sub(size - 1);
            self.held.drain(..useless);
            return Passed::Nothing;
        };
        self.held.drain(..at);
        let after = &self.held[size..];
        if let Some(output) = after.strip_prefix(START) {
            let output = output.to_vec();
            self.passed = true;
            self.held = Vec::new();
            if output.is_empty() {
                Passed::Nothing
            } else {
                Passed::Output(output)
            }
        } else if after.starts_with(NO_FOLDER) {
            Passed::NoFolder
        } else {
            Passed::Nothing
        }
    }
}
