//! The folders of this PC and of a server that a profile ties together. Only folders at the
//! same place below a pair are compared.

use std::path::{Component, Path, PathBuf};

use crate::{RemotePath, ServerProfile, web_address::web_url};

/// One server folder, with what belongs to it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Link {
    /// Missing if the profile only names the server folder, which then still has its
    /// web address.
    local: Option<PathBuf>,
    remote: RemotePath,
    web_address: Option<String>,
}

/// All linked folders of a server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Links(Vec<Link>);

impl Links {
    /// The pairs of `server`.
    #[must_use]
    pub fn of(server: &ServerProfile) -> Self {
        let first = server.remote_dir.as_deref().map(|remote| Link {
            local: server.local_dir.clone(),
            remote: RemotePath::parse(remote),
            web_address: server.web_address.clone(),
        });
        let more = server.more_pairs.iter().map(|pair| Link {
            local: Some(pair.local.clone()),
            remote: RemotePath::parse(&pair.remote),
            web_address: pair.web_address.clone(),
        });
        Self(first.into_iter().chain(more).collect())
    }

    /// Whether no folder of this PC is tied to one of the server.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.iter().all(|link| link.local.is_none())
    }

    /// The folders of this PC that are tied to one of the server.
    pub fn local_folders(&self) -> impl Iterator<Item = &Path> {
        self.0.iter().filter_map(|link| link.local.as_deref())
    }

    /// The pair closest around `local`: its two folders.
    #[must_use]
    pub fn pair_around(&self, local: &Path) -> Option<(&Path, &RemotePath)> {
        let link = self.closest(local)?.0;
        Some((link.local.as_deref()?, &link.remote))
    }

    /// How many names the closest pair leaves to add to reach `local`.
    fn depth(&self, local: &Path) -> Option<usize> {
        Some(self.closest(local)?.1.len())
    }

    /// Where the closest pair puts `local` on the server, and the names below its folder.
    #[must_use]
    pub fn remote_below<'a>(&self, local: &'a Path) -> Option<(RemotePath, Vec<&'a str>)> {
        let (link, names) = self.closest(local)?;
        let remote = names
            .iter()
            .try_fold(link.remote.clone(), |folder, name| folder.join(name))?;
        Some((remote, names))
    }

    /// The pair around `local` that leaves the fewest names to add.
    fn closest<'a>(&self, local: &'a Path) -> Option<(&Link, Vec<&'a str>)> {
        let around = self.0.iter();
        let around = around.filter_map(|link| Some((link, link.below_local(local)?)));
        around.min_by_key(|(_, names)| names.len())
    }

    /// Whether both folders sit at the same place below a pair.
    #[must_use]
    pub fn joins(&self, local: &Path, remote: &RemotePath) -> bool {
        let meets = |link: &Link| link.remote_for(local).as_ref() == Some(remote);
        self.0.iter().any(meets)
    }

    /// The web address of a file or folder of this PC.
    #[must_use]
    pub fn web_for_local(&self, path: &Path) -> Option<String> {
        self.web(|link| link.below_local(path))
    }

    /// The web address of a file or folder of the server.
    #[must_use]
    pub fn web_for_remote(&self, path: &RemotePath) -> Option<String> {
        self.web(|link| {
            let (parts, folder) = (path.parts(), link.remote.parts());
            parts
                .starts_with(&folder)
                .then(|| parts[folder.len()..].to_vec())
        })
    }

    /// The address from the closest pair, the one with the fewest names left to add.
    fn web<'a>(&self, below: impl Fn(&Link) -> Option<Vec<&'a str>>) -> Option<String> {
        let around = self.0.iter().filter_map(|link| Some((link, below(link)?)));
        let (link, names) = around.min_by_key(|(_, names)| names.len())?;
        web_url(link.web_address.as_deref()?, &names)
    }
}

/// The server with the linked folder closest around `local`; the first one of those that
/// are equally close.
#[must_use]
pub fn closest_linked<'a>(
    servers: impl Iterator<Item = &'a ServerProfile>,
    local: &Path,
) -> Option<&'a ServerProfile> {
    let linked = servers.filter_map(|server| Some((Links::of(server).depth(local)?, server)));
    linked
        .min_by_key(|(depth, _)| *depth)
        .map(|(_, server)| server)
}

impl Link {
    /// The names from the folder of this PC down to `path`, if that lies in it.
    fn below_local<'a>(&self, path: &'a Path) -> Option<Vec<&'a str>> {
        let mut below = path.components();
        // Windows reads `C:\Site` and `c:\site` as the same folder.
        for part in self.local.as_ref()?.components() {
            if !same_name(below.next()?, part) {
                return None;
            }
        }
        below
            .map(|part| match part {
                Component::Normal(name) => name.to_str(),
                _ => None,
            })
            .collect()
    }

    /// The server folder that belongs to `local`.
    fn remote_for(&self, local: &Path) -> Option<RemotePath> {
        self.below_local(local)?
            .into_iter()
            .try_fold(self.remote.clone(), |folder, name| folder.join(name))
    }
}

fn same_name(one: Component<'_>, other: Component<'_>) -> bool {
    let lower = |part: Component<'_>| part.as_os_str().to_string_lossy().to_lowercase();
    lower(one) == lower(other)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{FolderPair, profile::tests::profile};

    fn server() -> ServerProfile {
        let mut server = profile("a.test");
        server.local_dir = Some(PathBuf::from(r"C:\site"));
        server.remote_dir = Some("/var/www".into());
        server.web_address = Some("https://a.test".into());
        server.more_pairs.push(FolderPair {
            name: "blog".into(),
            local: PathBuf::from(r"C:\blog"),
            remote: "/var/www/blog".into(),
            web_address: Some("https://blog.a.test".into()),
        });
        server
    }

    fn joins(local: &str, remote: &str) -> bool {
        Links::of(&server()).joins(Path::new(local), &RemotePath::parse(remote))
    }

    #[test]
    fn folders_at_the_same_place_below_a_pair_belong_together() {
        assert!(joins(r"C:\site\assets", "/var/www/assets"));
        assert!(joins(r"C:\blog\img", "/var/www/blog/img"));
        assert!(!joins(r"C:\site", "/var/www/assets"));
        assert!(!joins(r"C:\other\assets", "/var/www/assets"));
        assert!(!joins(r"C:\blog", "/var/www"));
    }

    #[test]
    fn windows_does_not_tell_paths_apart_by_case() {
        assert!(joins(r"c:\SITE\assets", "/var/www/assets"));
        assert!(!joins(r"c:\sites", "/var/www"));
        assert!(!joins(r"C:\", "/var/www"));
    }

    #[test]
    fn a_profile_with_one_folder_has_no_pair() {
        let mut server = profile("a.test");
        server.remote_dir = Some("/var/www".into());
        server.web_address = Some("https://a.test".into());

        let links = Links::of(&server);

        assert!(links.is_empty());
        let file = RemotePath::parse("/var/www/a b");
        assert_eq!(
            links.web_for_remote(&file).as_deref(),
            Some("https://a.test/a%20b")
        );
    }

    #[test]
    fn the_web_address_comes_from_the_closest_pair() {
        let links = Links::of(&server());
        let remote = |path| links.web_for_remote(&RemotePath::parse(path));
        let local = |path| links.web_for_local(Path::new(path));

        assert_eq!(
            remote("/var/www/blog/a.html").as_deref(),
            Some("https://blog.a.test/a.html")
        );
        assert_eq!(
            remote("/var/www/a.html").as_deref(),
            Some("https://a.test/a.html")
        );
        assert_eq!(
            local(r"C:\site\img\a.png").as_deref(),
            Some("https://a.test/img/a.png")
        );
        assert_eq!(remote("/var/log"), None);
        assert_eq!(local(r"C:\other"), None);
    }

    #[test]
    fn the_server_with_the_closest_linked_folder_takes_a_file() {
        let mut outer = profile("outer");
        outer.local_dir = Some(PathBuf::from(r"C:\site"));
        outer.remote_dir = Some("/var/www".into());
        let mut inner = profile("inner");
        inner.local_dir = Some(PathBuf::from(r"C:\site\shop"));
        inner.remote_dir = Some("/srv".into());
        let same = inner.clone();
        let servers = [&outer, &inner, &same];
        let closest = |path: &str| {
            let found = closest_linked(servers.into_iter(), Path::new(path))?;
            servers
                .iter()
                .position(|server| std::ptr::eq(*server, found))
        };

        assert_eq!(closest(r"C:\site\shop\a.txt"), Some(1));
        assert_eq!(closest(r"C:\site\a.txt"), Some(0));
        assert_eq!(closest(r"C:\other\a.txt"), None);
    }
}
