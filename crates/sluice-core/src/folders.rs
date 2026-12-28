//! The folders a server profile remembers: further linked pairs and bookmarks.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::{RemotePath, ServerProfile};

/// A further folder of this PC and a folder of the server that belong together.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FolderPair {
    /// What the user calls it.
    pub name: String,
    /// The folder of this PC.
    pub local: PathBuf,
    /// The folder of the server.
    pub remote: String,
    /// Where the server folder is reached in a browser.
    #[serde(default)]
    pub web_address: Option<String>,
}

impl FolderPair {
    /// Whether both tie the same folders together, whatever they are called.
    #[must_use]
    pub fn same_folders(&self, other: &Self) -> bool {
        self.local == other.local && self.remote == other.remote
    }
}

/// A folder to come back to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Bookmark {
    /// On this PC.
    Local(PathBuf),
    /// On the server.
    Remote(String),
}

impl ServerProfile {
    /// The linked pairs as the user knows them: the folders the server opens with, named
    /// after it, and the further ones.
    #[must_use]
    pub fn pairs(&self) -> Vec<FolderPair> {
        let first = self.local_dir.clone().zip(self.remote_dir.clone());
        let first = first.map(|(local, remote)| FolderPair {
            name: self.name.clone(),
            local,
            remote,
            web_address: self.web_address.clone(),
        });
        first.into_iter().chain(self.more_pairs.clone()).collect()
    }

    /// Ties two folders together: as the folders the server opens with if it has none yet,
    /// else as a further pair.
    pub fn link(&mut self, local: PathBuf, remote: &RemotePath) {
        if self.local_dir.is_none() || self.remote_dir.is_none() {
            let elsewhere = self.remote_dir.as_deref().map(RemotePath::parse);
            // The address was the one of another folder.
            if elsewhere.is_some_and(|old| old != *remote) {
                self.web_address = None;
            }
            self.local_dir = Some(local);
            self.remote_dir = Some(remote.as_str().to_owned());
            return;
        }
        let name = match remote.name() {
            "" => self.name.clone(),
            name => name.to_owned(),
        };
        let pair = FolderPair {
            name,
            local,
            remote: remote.as_str().to_owned(),
            web_address: None,
        };
        if !self.pairs().iter().any(|known| known.same_folders(&pair)) {
            self.more_pairs.push(pair);
        }
    }

    /// For saving a form that was filled with `shown` and became `self`, over `saved`, which
    /// other windows may have added to: of the folders only what the form changed counts.
    pub fn keep_added(&mut self, shown: &Self, saved: &Self) {
        if self.local_dir == shown.local_dir {
            self.local_dir.clone_from(&saved.local_dir);
        }
        if self.remote_dir == shown.remote_dir {
            self.remote_dir.clone_from(&saved.remote_dir);
        }
        let pairs = saved.more_pairs.iter().filter_map(|theirs| {
            let same = |pair: &&FolderPair| pair.same_folders(theirs);
            let Some(before) = shown.more_pairs.iter().find(same) else {
                return Some(theirs.clone());
            };
            // Gone from the form means removed there.
            let now = self.more_pairs.iter().find(same)?;
            Some(if now == before { theirs } else { now }.clone())
        });
        self.more_pairs = pairs.collect();
        let removed = |mark| shown.bookmarks.contains(mark) && !self.bookmarks.contains(mark);
        let kept = saved.bookmarks.iter().filter(|mark| !removed(mark));
        self.bookmarks = kept.cloned().collect();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::tests::profile;

    fn pair(name: &str) -> FolderPair {
        FolderPair {
            name: name.into(),
            local: PathBuf::from(format!(r"C:\{name}")),
            remote: format!("/srv/{name}"),
            web_address: None,
        }
    }

    fn mark(path: &str) -> Bookmark {
        Bookmark::Remote(path.into())
    }

    #[test]
    fn the_first_link_is_the_one_the_server_opens_with() {
        let mut server = profile("a.test");
        server.remote_dir = Some("/var/old".into());
        server.web_address = Some("https://old.example".into());

        server.link(r"C:\site".into(), &RemotePath::parse("/var/www"));
        server.link(r"C:\blog".into(), &RemotePath::parse("/var/blog"));
        server.link(r"C:\blog".into(), &RemotePath::parse("/var/blog"));

        assert_eq!(server.remote_dir.as_deref(), Some("/var/www"));
        assert_eq!(server.web_address, None);
        let names: Vec<_> = server.pairs().into_iter().map(|pair| pair.name).collect();
        assert_eq!(names, ["web", "blog"]);
    }

    #[test]
    fn saving_a_form_keeps_what_was_added_elsewhere() {
        let mut shown = profile("a.test");
        shown.more_pairs = vec![pair("blog"), pair("shop")];
        shown.bookmarks = vec![mark("/var/log"), mark("/etc")];
        let mut saved = shown.clone();
        saved.more_pairs.push(pair("new"));
        saved.bookmarks.push(mark("/tmp"));
        saved.local_dir = Some(r"C:\linked".into());
        // The form removed one of each and renamed the other pair.
        let mut form = shown.clone();
        form.more_pairs = vec![FolderPair {
            name: "Blog".into(),
            ..pair("blog")
        }];
        form.bookmarks = vec![mark("/etc")];

        form.keep_added(&shown, &saved);

        let names: Vec<_> = form.more_pairs.iter().map(|pair| &pair.name).collect();
        assert_eq!(names, ["Blog", "new"]);
        assert_eq!(form.bookmarks, [mark("/etc"), mark("/tmp")]);
        assert_eq!(form.local_dir, saved.local_dir);
    }

    #[test]
    fn a_profile_of_before_has_no_further_folders() {
        let mut saved = serde_json::to_value(profile("a.test")).unwrap();
        let fields = saved.as_object_mut().unwrap();
        for added in ["web_address", "more_pairs", "bookmarks"] {
            fields.remove(added);
        }
        let loaded: ServerProfile = serde_json::from_value(saved).unwrap();
        assert_eq!(loaded, profile_of(&loaded));
    }

    fn profile_of(loaded: &ServerProfile) -> ServerProfile {
        ServerProfile {
            web_address: None,
            more_pairs: Vec::new(),
            bookmarks: Vec::new(),
            ..loaded.clone()
        }
    }
}
