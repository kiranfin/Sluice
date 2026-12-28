//! Rough classification of files, used for the tile in front of a name.

const CODE: &[&str] = &[
    "c", "cpp", "cs", "css", "go", "h", "htm", "html", "java", "js", "jsx", "php", "py", "rb",
    "rs", "sh", "sql", "svelte", "ts", "tsx", "vue", "xml",
];
const IMAGE: &[&str] = &[
    "avif", "bmp", "gif", "ico", "jpeg", "jpg", "png", "svg", "webp",
];
const CONFIG: &[&str] = &["cfg", "conf", "env", "ini", "json", "toml", "yaml", "yml"];
const PACKED: &[&str] = &["7z", "bz2", "gz", "rar", "tar", "tgz", "xz", "zip", "zst"];

/// Whether a name says that the file is packed or compressed, so that its bytes are not
/// text.
#[must_use]
pub fn is_packed(name: &str) -> bool {
    name.rsplit_once('.')
        .is_some_and(|(_, end)| PACKED.contains(&end.to_ascii_lowercase().as_str()))
}

/// What a directory entry is, as far as its name tells.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    /// A directory.
    Folder,
    /// Source code and markup.
    Code,
    /// Pictures.
    Image,
    /// Plain text and everything unknown.
    Text,
    /// Configuration files, including dot files without an extension.
    Config,
}

impl FileKind {
    /// Classifies an entry by its name.
    #[must_use]
    pub fn of(name: &str, is_folder: bool) -> Self {
        if is_folder {
            return Self::Folder;
        }
        let (stem, extension) = match name.rsplit_once('.') {
            Some((stem, extension)) => (stem, extension.to_ascii_lowercase()),
            None => (name, String::new()),
        };
        let is = |list: &[&str]| list.contains(&extension.as_str());
        if is(CODE) {
            Self::Code
        } else if is(IMAGE) {
            Self::Image
        } else if is(CONFIG) || stem.is_empty() {
            Self::Config
        } else {
            Self::Text
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed_files_are_known_by_their_end() {
        for name in ["a.tar.gz", "b.ZIP", "access.log.2.gz", "c.7z"] {
            assert!(is_packed(name), "{name}");
        }
        for name in ["error.log", "gz", "zip.txt"] {
            assert!(!is_packed(name), "{name}");
        }
    }

    #[test]
    fn classifies_by_extension_without_regard_to_case() {
        assert_eq!(FileKind::of("index.HTML", false), FileKind::Code);
        assert_eq!(FileKind::of("favicon.svg", false), FileKind::Image);
        assert_eq!(FileKind::of("nginx.conf", false), FileKind::Config);
        assert_eq!(FileKind::of("robots.txt", false), FileKind::Text);
    }

    #[test]
    fn treats_dot_files_without_extension_as_configuration() {
        assert_eq!(FileKind::of(".htaccess", false), FileKind::Config);
        assert_eq!(FileKind::of("LICENSE", false), FileKind::Text);
    }

    #[test]
    fn folders_win_over_their_name() {
        assert_eq!(FileKind::of("photos.png", true), FileKind::Folder);
    }
}
