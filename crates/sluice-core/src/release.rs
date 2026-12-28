//! What a release of Sluice is: its version, the names of its files, and whether it is worth
//! offering. Whatever GitHub answers is untrusted, so the addresses are built here from a tag
//! that has to look exactly like ours, and are never taken from the answer.

use std::fmt;

use serde::Deserialize;

/// The page of the project.
pub const PROJECT_PAGE: &str = "https://github.com/kiranfin/Sluice";

/// The checksums of the files of a release.
pub const SUMS_FILE: &str = "SHA256SUMS.txt";
/// The signature of [`SUMS_FILE`].
pub const SIGNATURE_FILE: &str = "SHA256SUMS.txt.sig";

/// A version `major.minor.patch`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
    major: u64,
    minor: u64,
    patch: u64,
}

impl Version {
    /// Reads three numbers with dots between them and nothing else.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text.split('.');
        let mut number = || {
            let part = parts.next()?;
            let digits = !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
            part.parse::<u64>().ok().filter(|_| digits)
        };
        let version = Self {
            major: number()?,
            minor: number()?,
            patch: number()?,
        };
        parts.next().is_none().then_some(version)
    }

    /// The version of a tag. A release of the same version that was built again,
    /// `v1.1.0-build.42`, counts as that version.
    fn of_tag(tag: &str) -> Option<Self> {
        let rest = tag.strip_prefix('v')?;
        let version = match rest.split_once("-build.") {
            Some((version, run)) if !run.is_empty() && run.bytes().all(|b| b.is_ascii_digit()) => {
                version
            }
            Some(_) => return None,
            None => rest,
        };
        Self::parse(version)
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// A published release, as far as Sluice reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    tag: String,
    /// The version of the tag.
    pub version: Version,
    /// What the release says about itself, untrusted.
    pub notes: String,
}

/// The fields of GitHub's answer that are used; the rest is never looked at.
#[derive(Deserialize)]
struct Answer {
    tag_name: String,
    body: Option<String>,
}

impl Release {
    /// Reads the answer of `releases/latest`.
    #[must_use]
    pub fn from_answer(json: &[u8]) -> Option<Self> {
        let answer: Answer = serde_json::from_slice(json).ok()?;
        let version = Version::of_tag(&answer.tag_name)?;
        Some(Self {
            tag: answer.tag_name,
            version,
            notes: answer.body.unwrap_or_default(),
        })
    }

    /// The name of the installer. The version is part of the signed name, so an old installer
    /// cannot pass as a new one.
    #[must_use]
    pub fn installer_name(&self) -> String {
        format!("Sluice-{}-setup.exe", self.version)
    }

    /// Where a file of this release is loaded from.
    #[must_use]
    pub fn file_address(&self, file: &str) -> String {
        format!("{PROJECT_PAGE}/releases/download/{}/{file}", self.tag)
    }

    /// The page of the release, for the browser.
    #[must_use]
    pub fn page(&self) -> String {
        format!("{PROJECT_PAGE}/releases/tag/{}", self.tag)
    }
}

/// The SHA-256 that the checksums name for `file`. A line reads `<64 hex digits>  <name>`.
#[must_use]
pub fn checksum_of(sums: &str, file: &str) -> Option<[u8; 32]> {
    let mut lines = sums.lines().filter_map(|line| line.split_once("  "));
    let (hex, _) = lines.find(|(_, name)| *name == file)?;
    let mut hash = [0; 32];
    if hex.len() != 64 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    for (byte, pair) in hash.iter_mut().zip(hex.as_bytes().chunks(2)) {
        *byte = u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok()?;
    }
    Some(hash)
}

/// Whether `release` is offered to a Sluice of the version `current`: it has to be newer, and
/// a version the user has skipped is only offered again when asked for `by_hand`.
#[must_use]
pub fn is_offered(
    release: Version,
    current: Version,
    skipped: Option<&str>,
    by_hand: bool,
) -> bool {
    release > current && (by_hand || skipped.and_then(Version::parse) != Some(release))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn version(text: &str) -> Version {
        Version::parse(text).unwrap()
    }

    fn answer(tag: &str) -> Option<Release> {
        let json = format!(r#"{{"tag_name":"{tag}","body":"- New","assets":[]}}"#);
        Release::from_answer(json.as_bytes())
    }

    #[test]
    fn versions_compare_by_number_not_by_letter() {
        assert!(version("1.10.0") > version("1.9.0"));
        assert!(version("2.0.0") > version("1.99.99"));
        assert!(version("1.0.1") > version("1.0.0"));
        assert_eq!(version("1.1.0").to_string(), "1.1.0");
    }

    #[test]
    fn only_three_plain_numbers_are_a_version() {
        for text in [
            "", "1", "1.0", "1.0.0.0", "1.0.x", "v1.0.0", "1.-1.0", "+1.0.0", "1..0",
        ] {
            assert_eq!(Version::parse(text), None, "{text:?}");
        }
    }

    #[test]
    fn a_rebuilt_release_is_the_same_version() {
        let release = answer("v1.1.0-build.42").unwrap();

        assert_eq!(release.version, version("1.1.0"));
        assert!(!is_offered(release.version, version("1.1.0"), None, true));
        assert_eq!(release.installer_name(), "Sluice-1.1.0-setup.exe");
        assert_eq!(
            release.file_address(SUMS_FILE),
            "https://github.com/kiranfin/Sluice/releases/download/v1.1.0-build.42/SHA256SUMS.txt"
        );
    }

    #[test]
    fn a_tag_that_is_not_ours_is_no_release() {
        for tag in [
            "1.1.0",
            "v1.1",
            "v1.1.0-rc.1",
            "v1.1.0-build.",
            "v1.1.0-build.x",
            "v1.1.0/../../evil",
            "v1.1.0?x",
            "v1.1.0 ",
        ] {
            assert_eq!(answer(tag), None, "{tag:?}");
        }
    }

    #[test]
    fn a_broken_answer_is_no_release() {
        for json in ["", "[]", "{}", r#"{"tag_name":1}"#, "<html>"] {
            assert_eq!(Release::from_answer(json.as_bytes()), None, "{json}");
        }
        let without_notes = Release::from_answer(br#"{"tag_name":"v1.2.3","body":null}"#);
        assert_eq!(without_notes.unwrap().notes, "");
    }

    #[test]
    fn only_a_newer_version_is_offered_and_a_skipped_one_only_by_hand() {
        let (old, new) = (version("1.0.0"), version("1.1.0"));

        assert!(is_offered(new, old, None, false));
        assert!(!is_offered(old, old, None, false));
        assert!(!is_offered(old, new, None, true));
        assert!(!is_offered(new, old, Some("1.1.0"), false));
        assert!(is_offered(new, old, Some("1.1.0"), true));
        assert!(is_offered(version("1.2.0"), old, Some("1.1.0"), false));
    }

    #[test]
    fn the_checksum_of_exactly_that_file_is_found() {
        let hash = "0a".repeat(32);
        let sums = format!(
            "{}  Sluice-1.0.0-portable.exe\n{hash}  Sluice-1.0.0-setup.exe\n",
            "ff".repeat(32)
        );

        assert_eq!(checksum_of(&sums, "Sluice-1.0.0-setup.exe"), Some([10; 32]));
        assert_eq!(checksum_of(&sums, "Sluice-1.1.0-setup.exe"), None);
        assert_eq!(checksum_of(&sums, "setup.exe"), None);
        for broken in ["abc  x", &format!("{}  x", "g".repeat(64)), "x"] {
            assert_eq!(checksum_of(broken, "x"), None, "{broken}");
        }
    }
}
