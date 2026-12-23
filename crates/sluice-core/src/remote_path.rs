//! Absolute paths on a server. Names come from the server and are not trusted.

/// An absolute folder or file on the server, always written with `/`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemotePath(String);

impl RemotePath {
    /// The top folder.
    #[must_use]
    pub fn root() -> Self {
        Self("/".into())
    }

    /// Reads a path typed by the user or stored in a profile. Empty parts and `.` are
    /// dropped, `..` goes one level up.
    #[must_use]
    pub fn parse(path: &str) -> Self {
        let mut parts: Vec<&str> = Vec::new();
        for part in path.split('/') {
            match part {
                "" | "." => {}
                ".." => {
                    parts.pop();
                }
                other => parts.push(other),
            }
        }
        Self::from_parts(&parts)
    }

    fn from_parts(parts: &[&str]) -> Self {
        Self(format!("/{}", parts.join("/")))
    }

    /// The entry `name` in this folder, or `None` if `name` would lead anywhere else.
    #[must_use]
    pub fn join(&self, name: &str) -> Option<Self> {
        if matches!(name, "" | "." | "..") || name.contains(['/', '\0']) {
            return None;
        }
        let separator = if self.0.ends_with('/') { "" } else { "/" };
        Some(Self(format!("{}{separator}{name}", self.0)))
    }

    /// The names from the top folder down to here.
    #[must_use]
    pub fn parts(&self) -> Vec<&str> {
        self.0.split('/').filter(|part| !part.is_empty()).collect()
    }

    /// The folder `depth` levels below the top folder, on the way to here.
    #[must_use]
    pub fn ancestor(&self, depth: usize) -> Self {
        let parts = self.parts();
        Self::from_parts(&parts[..depth.min(parts.len())])
    }

    /// The folder above, or `None` at the top.
    #[must_use]
    pub fn parent(&self) -> Option<Self> {
        let depth = self.parts().len();
        (depth > 0).then(|| self.ancestor(depth - 1))
    }

    /// The name of the file or folder, empty for the top folder.
    #[must_use]
    pub fn name(&self) -> &str {
        self.0.rsplit('/').next().unwrap_or_default()
    }

    /// Where this path is after `from` has been renamed to `to`; `None` if the renaming
    /// does not concern it.
    #[must_use]
    pub fn moved(&self, from: &Self, to: &Self) -> Option<Self> {
        let below = self.parts();
        let below = below.strip_prefix(from.parts().as_slice())?;
        let mut parts = to.parts();
        parts.extend_from_slice(below);
        Some(Self::from_parts(&parts))
    }

    /// The path as the server expects it.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parsing_tidies_up() {
        assert_eq!(RemotePath::parse("var//www/./x/../").as_str(), "/var/www");
        assert_eq!(RemotePath::parse("").as_str(), "/");
        assert_eq!(RemotePath::parse("/../..").as_str(), "/");
    }

    #[test]
    fn joining_refuses_names_that_leave_the_folder() {
        let folder = RemotePath::parse("/var/www");
        for hostile in ["", ".", "..", "a/b", "/etc", "a\0b"] {
            assert_eq!(folder.join(hostile), None, "{hostile:?}");
        }
        assert_eq!(folder.join("a b").map(|p| p.0), Some("/var/www/a b".into()));
    }

    #[test]
    fn a_renamed_folder_takes_what_is_in_it_along() {
        let (from, to) = (RemotePath::parse("/var/www"), RemotePath::parse("/var/old"));
        let file = RemotePath::parse("/var/www/a/b.txt");
        assert_eq!(
            file.moved(&from, &to),
            Some(RemotePath::parse("/var/old/a/b.txt"))
        );
        assert_eq!(from.moved(&from, &to), Some(to.clone()));
        assert_eq!(RemotePath::parse("/var/wwwx").moved(&from, &to), None);
    }

    #[test]
    fn walking_up_ends_at_the_top() {
        let folder = RemotePath::parse("/var/www");
        assert_eq!(folder.parts(), ["var", "www"]);
        assert_eq!((folder.name(), RemotePath::root().name()), ("www", ""));
        assert_eq!(folder.parent(), Some(RemotePath::parse("/var")));
        assert_eq!(RemotePath::root().parent(), None);
        assert_eq!(folder.ancestor(0), RemotePath::root());
    }
}
