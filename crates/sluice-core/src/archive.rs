//! What is in an archive, as the programs of a server list it, and whether it may be
//! unpacked. An archive is as untrusted as the server: one that would write outside its new
//! folder is refused before anything is unpacked.

mod judge;
mod listing;

pub use listing::ListingFormat;

/// More entries than this are not read into memory.
pub const MOST_ARCHIVE_ENTRIES: usize = 200_000;
/// The names that are packed travel in one command, which has a limit.
pub const MOST_PACKED_LETTERS: usize = 100_000;
/// The question before unpacking names this many entries.
pub const NAMED_ENTRIES: usize = 5;

/// What a new folder or archive is called if the name leaves nothing to call it.
const NAMELESS: &str = "archiv";

/// The kinds of archives that are packed and unpacked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchiveKind {
    /// `.tar.gz`, also written `.tgz`.
    TarGz,
    /// `.zip`.
    Zip,
}

impl ArchiveKind {
    const ENDINGS: [(&'static str, Self); 3] = [
        (".tar.gz", Self::TarGz),
        (".tgz", Self::TarGz),
        (".zip", Self::Zip),
    ];

    /// The kind a file of this name is, if it can be unpacked.
    #[must_use]
    pub fn of(name: &str) -> Option<Self> {
        split(name).map(|(_, kind)| kind)
    }

    /// What the name of a new archive ends with.
    #[must_use]
    pub const fn ending(self) -> &'static str {
        match self {
            Self::TarGz => ".tar.gz",
            Self::Zip => ".zip",
        }
    }
}

/// The name without the ending of an archive, and the kind the ending says.
fn split(name: &str) -> Option<(&str, ArchiveKind)> {
    let lower = name.to_ascii_lowercase();
    ArchiveKind::ENDINGS
        .iter()
        .find(|(ending, _)| lower.ends_with(ending))
        .map(|(ending, kind)| (&name[..name.len() - ending.len()], *kind))
}

/// What the folder that an archive is unpacked into is called, and what a new archive of
/// one entry is called without its ending.
#[must_use]
pub fn bare_name(name: &str) -> &str {
    let bare = split(name).map_or(name, |(bare, _)| bare);
    match bare {
        "" | "." | ".." => NAMELESS,
        bare => bare,
    }
}

/// `wanted`, else "wanted (2)" and so on, with `ending` behind it: the first that is not
/// taken.
#[must_use]
pub fn free_name(wanted: &str, ending: &str, taken: impl Fn(&str) -> bool) -> String {
    let mut name = format!("{wanted}{ending}");
    let mut number = 2_u32;
    while taken(&name) {
        name = format!("{wanted} ({number}){ending}");
        number += 1;
    }
    name
}

/// The name of a new archive: `name` with the ending of the kind, unless it has one of those
/// already, so that what is packed can be unpacked again.
#[must_use]
pub fn named_as(name: &str, kind: ArchiveKind) -> String {
    if ArchiveKind::of(name) == Some(kind) {
        name.to_owned()
    } else {
        format!("{name}{}", kind.ending())
    }
}

/// Whether so many names still fit into the one command that packs them, each with its
/// quotes, its "./" and the space behind it.
#[must_use]
pub fn fits_one_command<'a>(names: impl IntoIterator<Item = &'a str>) -> bool {
    let letters: usize = names.into_iter().map(|name| name.len() + 5).sum();
    letters <= MOST_PACKED_LETTERS
}

/// What one entry of an archive is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum EntryType {
    File,
    Folder,
    /// With where it points to, empty where the listing does not say.
    Link(String),
    /// Another name for a file of the archive.
    HardLink(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ArchiveEntry {
    /// As listed.
    pub(crate) path: String,
    pub(crate) what: EntryType,
    pub(crate) size: u64,
    pub(crate) encrypted: bool,
}

/// Why an archive is not unpacked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// An entry with an absolute path or with `..` would be written somewhere else.
    Outside(String),
    /// An entry lies below another one that is no folder, such as a link.
    BelowNonFolder(String),
    /// A link leads out of the new folder.
    LinkOutside {
        /// The entry that is the link.
        link: String,
        /// Where it points to.
        target: String,
    },
    /// A name holds control characters.
    ControlName(String),
    /// It needs a password.
    Encrypted,
    /// A line of the listing cannot be understood, so nothing is known about its entry.
    Unreadable(String),
    /// It holds more than [`MOST_ARCHIVE_ENTRIES`].
    TooMany,
}

/// What an archive that may be unpacked holds.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ArchiveContents {
    /// Everything that is no folder.
    pub files: usize,
    /// Folders, also those that are only named in the path of an entry.
    pub folders: usize,
    /// How much all files hold.
    pub bytes: u64,
    /// The first [`NAMED_ENTRIES`] names, a folder with a slash behind it.
    pub first: Vec<String>,
    /// How many entries the listing names.
    pub entries: usize,
    /// The folder everything is in, if it is just one.
    pub only_folder: Option<String>,
}

/// The listing of an archive, taken in line by line and judged at its end.
#[derive(Debug)]
pub struct ArchiveReading {
    format: ListingFormat,
    /// Whether the rows of the listing have started, for the formats with a header.
    rows: usize,
    entries: Vec<ArchiveEntry>,
}

impl ArchiveReading {
    /// A listing as the program that `format` names writes it.
    #[must_use]
    pub const fn new(format: ListingFormat) -> Self {
        Self {
            format,
            rows: 0,
            entries: Vec::new(),
        }
    }

    /// Takes in the next line, without its line break.
    ///
    /// # Errors
    ///
    /// Refuses a line that says nothing clear, and a listing that is too long.
    pub fn line(&mut self, line: &str) -> Result<(), Refusal> {
        if let Some(entry) = self.format.read(line, &mut self.rows)? {
            if self.entries.len() == MOST_ARCHIVE_ENTRIES {
                return Err(Refusal::TooMany);
            }
            self.entries.push(entry);
        }
        Ok(())
    }

    /// What the archive holds, once every line has been taken in.
    ///
    /// # Errors
    ///
    /// Says why it must not be unpacked.
    pub fn finish(self) -> Result<ArchiveContents, Refusal> {
        judge::judge(&self.entries, self.format)
    }
}

#[cfg(test)]
mod tests;
