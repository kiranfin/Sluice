//! The folder of this PC and the folder of a server that a profile ties together. Only
//! folders at the same place below both are compared.

use std::path::{Component, Path, PathBuf};

use crate::{RemotePath, ServerProfile};

/// A linked folder pair.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    local: PathBuf,
    remote: RemotePath,
}

impl Link {
    /// The pair of `server`, if both folders are set.
    #[must_use]
    pub fn of(server: &ServerProfile) -> Option<Self> {
        Some(Self {
            local: server.local_dir.clone()?,
            remote: RemotePath::parse(server.remote_dir.as_deref()?),
        })
    }

    /// The server folder that belongs to `local`, if that lies in the linked folder.
    #[must_use]
    pub fn remote_for(&self, local: &Path) -> Option<RemotePath> {
        let below = local.strip_prefix(&self.local).ok()?;
        below
            .components()
            .try_fold(self.remote.clone(), |folder, part| match part {
                Component::Normal(name) => folder.join(name.to_str()?),
                _ => None,
            })
    }

    /// Whether both folders sit at the same place below the pair.
    #[must_use]
    pub fn joins(&self, local: &Path, remote: &RemotePath) -> bool {
        self.remote_for(local).as_ref() == Some(remote)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::tests::profile;

    fn link() -> Link {
        let mut server = profile("a.test");
        server.local_dir = Some(PathBuf::from(r"C:\site"));
        server.remote_dir = Some("/var/www".into());
        Link::of(&server).unwrap()
    }

    #[test]
    fn folders_at_the_same_place_belong_together() {
        let remote = RemotePath::parse("/var/www/assets");
        assert!(link().joins(Path::new(r"C:\site\assets"), &remote));
        assert!(!link().joins(Path::new(r"C:\site"), &remote));
        assert!(!link().joins(Path::new(r"C:\other\assets"), &remote));
    }

    #[test]
    fn folders_outside_the_pair_have_no_counterpart() {
        assert_eq!(link().remote_for(Path::new(r"C:\")), None);
    }

    #[test]
    fn a_profile_with_one_folder_has_no_pair() {
        let mut server = profile("a.test");
        server.remote_dir = Some("/var/www".into());
        assert_eq!(Link::of(&server), None);
    }
}
