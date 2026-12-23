//! What an FTP server says about its files: the exact facts of `MLSD`, or the text of `LIST`.

use std::time::UNIX_EPOCH;

use jiff::{civil::DateTime, tz::Offset};
use suppaftp::list::ListParser;

use crate::wire::{Node, NodeKind};

/// One line of a listing.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Item {
    pub(super) name: String,
    pub(super) node: Node,
    /// Where a link points, if the listing says.
    pub(super) target: Option<String>,
    /// The listed folder itself or the one above, which lists leave out.
    pub(super) dots: bool,
}

/// Seconds since 1970 of `YYYYMMDDhhmmss` in UTC; fractions are dropped.
pub(super) fn parse_time(text: &str) -> Option<i64> {
    let time = DateTime::strptime("%Y%m%d%H%M%S", text.get(..14)?).ok()?;
    seconds(time)
}

/// Seconds since 1970 of a time the server gave in UTC.
pub(super) fn seconds(time: DateTime) -> Option<i64> {
    Some(Offset::UTC.to_timestamp(time).ok()?.as_second())
}

/// The time as the commands that set it want it.
pub(super) fn format_time(seconds: i64) -> Option<String> {
    let time = jiff::Timestamp::from_second(seconds).ok()?;
    Some(time.strftime("%Y%m%d%H%M%S").to_string())
}

/// A line of `MLSD` or `MLST`: facts ending in `;`, a space, the name.
pub(super) fn parse_mlsd(line: &str) -> Option<Item> {
    let (facts, name) = line.split_once(' ')?;
    let mut node = Node {
        kind: NodeKind::File,
        size: 0,
        modified: None,
        permissions: None,
        owner: None,
    };
    let (mut target, mut dots) = (None, matches!(name, "." | ".."));
    for fact in facts.split(';') {
        let Some((key, value)) = fact.split_once('=') else {
            continue;
        };
        match key.to_ascii_lowercase().as_str() {
            "type" => {
                let kind = value.to_ascii_lowercase();
                node.kind = match kind.as_str() {
                    "file" => NodeKind::File,
                    "dir" => NodeKind::Folder,
                    "cdir" | "pdir" => {
                        dots = true;
                        NodeKind::Folder
                    }
                    // `OS.unix=symlink` or `OS.unix=slink:/where`.
                    unix if unix.starts_with("os.unix=") && unix.contains("link") => {
                        target = value.split_once(':').map(|(_, to)| to.to_owned());
                        NodeKind::Link
                    }
                    _ => return None,
                };
            }
            "size" => node.size = value.parse().ok()?,
            "modify" => node.modified = parse_time(value),
            "unix.mode" => {
                node.permissions = u32::from_str_radix(value, 8).ok().map(|mode| mode & 0o7777);
            }
            _ => {}
        }
    }
    Some(Item {
        name: name.to_owned(),
        node,
        target,
        dots,
    })
}

/// The mode of a line that starts like `-rwxr-xr-x`.
fn permissions(line: &str) -> Option<u32> {
    let text = line.get(1..10)?;
    let mut mode = 0;
    for (index, letter) in text.chars().enumerate() {
        let bit = 0o400 >> index;
        match letter {
            'r' | 'w' | 'x' => mode |= bit,
            // Set-user, set-group and sticky take the place of the `x`.
            's' | 't' | 'S' | 'T' => {
                mode |= 0o4000 >> (index / 3);
                if letter.is_ascii_lowercase() {
                    mode |= bit;
                }
            }
            '-' => {}
            _ => return None,
        }
    }
    Some(mode)
}

/// A line of `LIST`, as Unix or Windows servers write it. Its time is only roughly right.
pub(super) fn parse_list(line: &str) -> Option<Item> {
    let (file, mode) = match ListParser::parse_posix(line) {
        Ok(file) => (file, permissions(line)),
        Err(_) => (ListParser::parse_dos(line).ok()?, None),
    };
    let since = file.modified().duration_since(UNIX_EPOCH).ok();
    let kind = if file.is_symlink() {
        NodeKind::Link
    } else if file.is_directory() {
        NodeKind::Folder
    } else {
        NodeKind::File
    };
    Some(Item {
        name: file.name().to_owned(),
        dots: matches!(file.name(), "." | ".."),
        target: file.symlink().and_then(|to| to.to_str()).map(str::to_owned),
        node: Node {
            kind,
            size: file.size() as u64,
            modified: since.and_then(|since| i64::try_from(since.as_secs()).ok()),
            permissions: mode,
            owner: None,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_facts_are_read() {
        let line = "modify=20240229120000.123;perm=adfr;size=42;type=file;UNIX.mode=0640; a b;c";
        let item = parse_mlsd(line).unwrap();

        assert_eq!(item.name, "a b;c");
        assert_eq!(item.node.size, 42);
        assert_eq!(item.node.modified, Some(1_709_208_000));
        assert_eq!(item.node.permissions, Some(0o640));
    }

    #[test]
    fn links_and_the_folder_itself_are_told_apart() {
        for line in [
            "type=OS.unix=symlink; way",
            "Type=OS.UNIX=slink:/srv/www; way",
        ] {
            assert_eq!(
                parse_mlsd(line).unwrap().node.kind,
                NodeKind::Link,
                "{line}"
            );
        }
        let linked = parse_mlsd("type=OS.unix=slink:/srv; way").unwrap();
        assert_eq!(linked.target.as_deref(), Some("/srv"));
        assert!(parse_mlsd("type=cdir; /home").unwrap().dots);
        assert_eq!(parse_mlsd("type=OS.unix=socket; s"), None);
    }

    #[test]
    fn times_survive_both_directions() {
        let text = format_time(1_709_208_000).unwrap();
        assert_eq!(text, "20240229120000");
        assert_eq!(parse_time(&text), Some(1_709_208_000));
        assert_eq!(parse_time("yesterday"), None);
    }

    #[test]
    fn unix_lines_keep_links_and_modes() {
        let link = "lrwxrwxrwx    1 1000     1000            4 Jan 05  2024 way -> keep";
        let item = parse_list(link).unwrap();
        assert_eq!(
            (item.node.kind, item.target.as_deref()),
            (NodeKind::Link, Some("keep"))
        );

        let folder = "drwxr-sr-t    2 ftp      ftp          4096 Jan 05  2024 my folder";
        let item = parse_list(folder).unwrap();
        assert_eq!(item.name, "my folder");
        assert_eq!(item.node.kind, NodeKind::Folder);
        assert_eq!(item.node.permissions, Some(0o3755));
        assert_eq!(parse_list("total 12"), None);
    }

    #[test]
    fn windows_lines_are_read_too() {
        let item = parse_list("01-05-24  03:15PM                 1234 site.zip").unwrap();
        assert_eq!((item.name.as_str(), item.node.size), ("site.zip", 1234));
        assert_eq!(item.node.permissions, None);
    }
}
