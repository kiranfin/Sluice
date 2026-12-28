//! The lines in which `tar` and `unzip` name what an archive holds. GNU and `BusyBox`
//! write them differently. A line that says nothing clear refuses the archive, because what
//! is not understood cannot be judged.

use super::{ArchiveEntry, EntryType, Refusal, judge::visible};

/// Which program wrote a listing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListingFormat {
    /// `tar -tv` of GNU with `--quoting-style=escape`.
    GnuTar,
    /// `tar -tv` of `BusyBox`, which writes names as they are.
    BusyTar,
    /// `unzip -Z -l` of Info-ZIP.
    InfoZip,
    /// `unzip -l` of `BusyBox`, which shows neither links nor encryption.
    BusyZip,
}

/// What separates the name of a link from where it points to.
const POINTS: &str = " -> ";
/// The same for a hard link, as GNU writes it.
const SAME_AS: &str = " link to ";
/// The kinds `unzip -Z` marks an entry with as encrypted: the letter is a capital.
const ENCRYPTED: [&str; 2] = ["TX", "BX"];

impl ListingFormat {
    /// The format the listing script names, see the scripts of `sluice-remote`.
    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        match word {
            "gnutar" => Some(Self::GnuTar),
            "busytar" => Some(Self::BusyTar),
            "infozip" => Some(Self::InfoZip),
            "busyzip" => Some(Self::BusyZip),
            _ => None,
        }
    }

    /// The entry a line names, if it names one. `rows` is where a listing with a header
    /// stands.
    pub(super) fn read(
        self,
        line: &str,
        rows: &mut usize,
    ) -> Result<Option<ArchiveEntry>, Refusal> {
        let entry = match self {
            _ if line.is_empty() => return Ok(None),
            Self::GnuTar => tar(line, true),
            Self::BusyTar => tar(line, false),
            Self::InfoZip if frames_info_zip(line) => return Ok(None),
            Self::InfoZip => info_zip(line),
            Self::BusyZip if line.trim_start().starts_with("--") => {
                *rows += 1;
                return Ok(None);
            }
            // The header before the rows and the sum behind them.
            Self::BusyZip if *rows != 1 => return Ok(None),
            Self::BusyZip => busy_zip(line),
        };
        entry
            .map(Some)
            .ok_or_else(|| Refusal::Unreadable(visible(line)))
    }

    /// Whether the name holds what Info-ZIP writes in place of a control character.
    pub(super) fn shows_control(self, name: &str) -> bool {
        let caret = |pair: &[u8]| pair[0] == b'^' && matches!(pair[1], b'@' | b'A'..=b'_');
        self == Self::InfoZip && name.as_bytes().windows(2).any(caret)
    }
}

/// The first `count` words of a line, and what follows the one space behind them.
fn words(line: &str, count: usize) -> Option<(Vec<&str>, &str)> {
    let mut rest = line;
    let mut words = Vec::with_capacity(count);
    for _ in 0..count {
        rest = rest.trim_start_matches(' ');
        let end = rest.find(' ')?;
        words.push(&rest[..end]);
        rest = &rest[end..];
    }
    Some((words, &rest[1..]))
}

/// `perms owner/group size date time name`, and for a link where it points to.
fn tar(line: &str, escaped: bool) -> Option<ArchiveEntry> {
    let (words, rest) = words(line, 5)?;
    let dated = words[3].len() == 10 && words[3].contains('-') && words[4].contains(':');
    if words[0].len() < 10 || !dated {
        return None;
    }
    let text = |raw: &str| {
        if escaped {
            unescape(raw)
        } else {
            raw.to_owned()
        }
    };
    // One that holds the separator twice could point anywhere.
    let halves = |separator| {
        let mut halves = rest.split(separator);
        let (name, target) = (halves.next()?, halves.next()?);
        halves.next().is_none().then(|| (text(name), text(target)))
    };
    let (path, what) = match words[0].chars().next()? {
        'l' => halves(POINTS).map(|(name, target)| (name, EntryType::Link(target)))?,
        'h' => halves(SAME_AS).map(|(name, target)| (name, EntryType::HardLink(target)))?,
        // `BusyBox` shows a hard link as a file that points somewhere.
        '-' if !escaped && rest.contains(POINTS) => {
            halves(POINTS).map(|(name, target)| (name, EntryType::HardLink(target)))?
        }
        'd' => (text(rest), EntryType::Folder),
        // Pipes and devices are no folders either.
        '-' | 'p' | 'c' | 'b' => (text(rest), EntryType::File),
        _ => return None,
    };
    Some(ArchiveEntry {
        path,
        what,
        // A device shows two numbers where a file shows its size.
        size: words[2].parse().unwrap_or_default(),
        encrypted: false,
    })
}

/// A name as GNU writes it with `--quoting-style=escape`.
fn unescape(raw: &str) -> String {
    let mut bytes = Vec::with_capacity(raw.len());
    let mut rest = raw.as_bytes();
    while let Some((&first, mut after)) = rest.split_first() {
        let mut byte = first;
        if first == b'\\'
            && let Some((&code, left)) = after.split_first()
        {
            after = left;
            byte = match code {
                b'a' => 7,
                b'b' => 8,
                b't' => b'\t',
                b'n' => b'\n',
                b'v' => 11,
                b'f' => 12,
                b'r' => b'\r',
                b'0'..=b'7' => octal(code, &mut after),
                other => other,
            };
        }
        bytes.push(byte);
        rest = after;
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

/// The byte of up to three octal digits, the first of which has been read.
fn octal(first: u8, rest: &mut &[u8]) -> u8 {
    let mut value = first - b'0';
    for _ in 0..2 {
        let Some((&digit @ b'0'..=b'7', left)) = rest.split_first() else {
            break;
        };
        value = value.wrapping_mul(8).wrapping_add(digit - b'0');
        *rest = left;
    }
    value
}

/// The lines before and after the entries of `unzip -Z`.
fn frames_info_zip(line: &str) -> bool {
    line.starts_with("Archive:")
        || line.starts_with("Zip file size:")
        || line == "Empty zipfile."
        || (line.contains(" uncompressed, ") && line.contains(" compressed:"))
}

/// `perms version system size kind packed method date time name`.
fn info_zip(line: &str) -> Option<ArchiveEntry> {
    let (words, name) = words(line, 9)?;
    let what = match words[0].chars().next()? {
        _ if name.ends_with('/') => EntryType::Folder,
        'd' => EntryType::Folder,
        'l' => EntryType::Link(String::new()),
        _ => EntryType::File,
    };
    Some(ArchiveEntry {
        path: name.to_owned(),
        what,
        size: words[3].parse().ok()?,
        encrypted: ENCRYPTED.contains(&words[4]),
    })
}

/// `size date time   name`.
fn busy_zip(line: &str) -> Option<ArchiveEntry> {
    let (words, name) = words(line, 3)?;
    let name = name.trim_start_matches(' ');
    let what = if name.ends_with('/') {
        EntryType::Folder
    } else {
        EntryType::File
    };
    Some(ArchiveEntry {
        path: name.to_owned(),
        what,
        size: words[0].parse().ok()?,
        encrypted: false,
    })
}
