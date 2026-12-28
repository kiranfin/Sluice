//! Reading what the scripts of the search say, which arrives cut anywhere. Names are followed
//! by a zero byte, as they may hold a line break.

use sluice_core::{EntryKind, LookIn, RemotePath, SearchHit, SearchQuestion};

/// More than any path, and more than a script lets through of a line. What is beyond is
/// dropped, so that no server can fill the memory.
const MOST_FIELD_BYTES: usize = 16 * 1024;

/// The output of one search, as far as it has arrived.
pub(super) struct Output {
    look_in: LookIn,
    /// What has arrived of the path or line that is being read.
    field: Vec<u8>,
    /// Of names: the last one, which is a folder if it comes again. Of contents: the file of
    /// the line that is being read.
    path: Option<Vec<u8>>,
    error: Vec<u8>,
    refused: usize,
}

impl Output {
    pub(super) fn new(look_in: LookIn) -> Self {
        Self {
            look_in,
            field: Vec::new(),
            path: None,
            error: Vec::new(),
            refused: 0,
        }
    }

    /// Takes in a piece of the output and returns what is complete now.
    pub(super) fn take(&mut self, bytes: &[u8], question: &SearchQuestion) -> Vec<SearchHit> {
        let mut hits = Vec::new();
        for &byte in bytes {
            let line = self.look_in == LookIn::Contents && self.path.is_some();
            if byte == if line { b'\n' } else { 0 } {
                let field = std::mem::take(&mut self.field);
                match self.look_in {
                    LookIn::Names => hits.extend(self.name(field)),
                    LookIn::Contents => match self.path.take() {
                        Some(path) => hits.extend(found_line(&path, &field, question)),
                        None => self.path = Some(field),
                    },
                }
            } else if self.field.len() < MOST_FIELD_BYTES {
                self.field.push(byte);
            }
        }
        hits
    }

    /// What is still held back once nothing more follows.
    pub(super) fn finish(&mut self) -> Vec<SearchHit> {
        let last = self.path.take().filter(|_| self.look_in == LookIn::Names);
        last.map(|path| name_hit(&path, EntryKind::File))
            .into_iter()
            .collect()
    }

    /// Takes in a piece of the error output, to count the folders that may not be read.
    pub(super) fn errors(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            if byte != b'\n' {
                if self.error.len() < MOST_FIELD_BYTES {
                    self.error.push(byte);
                }
                continue;
            }
            let said = String::from_utf8_lossy(&self.error);
            if said.starts_with("find:") && said.ends_with("Permission denied") {
                self.refused += 1;
            }
            self.error.clear();
        }
    }

    pub(super) fn refused(&self) -> usize {
        self.refused
    }

    /// `find` writes a folder twice, so a name is only known to be a file once the next one
    /// has come.
    fn name(&mut self, name: Vec<u8>) -> Option<SearchHit> {
        match self.path.take() {
            Some(last) if last == name => Some(name_hit(&last, EntryKind::Folder)),
            last => {
                self.path = Some(name);
                last.map(|last| name_hit(&last, EntryKind::File))
            }
        }
    }
}

fn path_of(bytes: &[u8]) -> RemotePath {
    RemotePath::parse(&String::from_utf8_lossy(bytes))
}

fn name_hit(path: &[u8], kind: EntryKind) -> SearchHit {
    SearchHit::Name {
        path: path_of(path),
        kind,
    }
}

/// The hit of a `number:line` as `grep` writes it.
fn found_line(path: &[u8], field: &[u8], question: &SearchQuestion) -> Option<SearchHit> {
    let said = String::from_utf8_lossy(field);
    let (number, line) = said.split_once(':')?;
    Some(SearchHit::Line {
        path: path_of(path),
        number: number.parse().ok()?,
        line: question.cut_line(line),
    })
}

#[cfg(test)]
mod tests;
