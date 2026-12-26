//! The configuration and what it includes, read into one tree.

use std::{io, path::Path};

use super::{
    SshFiles,
    line::{self, Line},
    path::{expand, glob},
};

/// As many includes inside each other as `ssh` follows.
const DEPTH: usize = 16;

/// A line of the configuration, or a whole included file in its place.
#[derive(Debug)]
pub(super) enum Entry {
    /// Starts a block for the names that fit these patterns.
    Host(Vec<String>),
    /// Starts a block with conditions.
    Match(Vec<String>),
    /// What one included file holds. Its blocks end with it.
    Include(Vec<Entry>),
    /// A setting.
    Setting(Line),
}

pub(super) fn load(config: &Path, home: &Path, files: &dyn SshFiles) -> io::Result<Vec<Entry>> {
    let loader = Loader { home, files };
    loader.entries(&files.read(config)?, 0)
}

struct Loader<'a> {
    home: &'a Path,
    files: &'a dyn SshFiles,
}

impl Loader<'_> {
    fn entries(&self, text: &str, depth: usize) -> io::Result<Vec<Entry>> {
        let mut entries = Vec::new();
        for line in text.lines().filter_map(line::parse) {
            match line.keyword.as_str() {
                "host" => entries.push(Entry::Host(line.values)),
                "match" => entries.push(Entry::Match(line.values)),
                "include" => self.include(&line.values, depth + 1, &mut entries)?,
                _ => entries.push(Entry::Setting(line)),
            }
        }
        Ok(entries)
    }

    fn include(&self, names: &[String], depth: usize, into: &mut Vec<Entry>) -> io::Result<()> {
        if depth > DEPTH {
            return Err(io::Error::other("includes are nested too deeply"));
        }
        // Relative names are meant from the folder of the user's configuration.
        let base = self.home.join(".ssh");
        for name in names {
            for file in glob(&expand(name, self.home, &base), self.files) {
                match self.files.read(&file) {
                    Ok(text) => into.push(Entry::Include(self.entries(&text, depth)?)),
                    // As `ssh` does, a file that is not there is passed over.
                    Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                    Err(error) => return Err(error),
                }
            }
        }
        Ok(())
    }
}
