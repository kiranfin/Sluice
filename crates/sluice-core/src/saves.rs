//! What happens with a file of a linked folder that was saved on this PC.

use std::path::Path;

use crate::{Entry, EntryKind, IgnoreRules, Links, RemotePath, ServerId, Stamp, Synced};

/// More changed files than this at once are not uploaded: nobody saves that many by hand.
pub const MOST_AT_ONCE: usize = 50;

/// What is to be done with a saved file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// The server has it already.
    Nothing,
    /// It goes up. With a stamp it may replace exactly that file, without one the name has
    /// to be free.
    Upload(Option<Stamp>),
    /// Somebody else's work may be on the server, so it stays where it is.
    Conflict,
}

/// A saved file and what is known about it.
#[derive(Debug, Clone, Copy)]
pub struct Saved<'a> {
    /// The server it would go to.
    pub server: &'a ServerId,
    /// Where it would go there.
    pub target: &'a RemotePath,
    /// The file as it is now.
    pub now: Stamp,
    /// The file as it was before the save; `None` if it is new.
    pub before: Option<Stamp>,
}

impl Saved<'_> {
    /// Looks at `there`, the server entry at the target. A file just saved is always the
    /// newer one, so the server is compared with what this PC had before.
    #[must_use]
    pub fn verdict(&self, there: Option<&Entry>, synced: &Synced) -> Verdict {
        let Some(there) = there else {
            return Verdict::Upload(None);
        };
        if there.kind == EntryKind::Folder {
            return Verdict::Conflict;
        }
        let stamp = Stamp::of(there);
        if self.is_there(there, synced) {
            return Verdict::Nothing;
        }
        let Some(before) = self.before else {
            return Verdict::Conflict;
        };
        // A server that does not keep times shows the time of the last upload.
        let ours = synced.left(self.server, self.target, stamp);
        if !ours && stamp.is_newer_than(before) {
            Verdict::Conflict
        } else {
            Verdict::Upload(Some(stamp))
        }
    }

    /// Whether the server holds exactly this file, such as after a download. Times have to
    /// be equal to the second: a second save soon after the first one must still go up.
    fn is_there(&self, there: &Entry, synced: &Synced) -> bool {
        // Saved twice within a second with the same size: what the server shows cannot
        // tell the two apart.
        if self.before == Some(self.now) {
            return false;
        }
        let stamp = Stamp::of(there);
        stamp == self.now || synced.paired(self.server, self.target, self.now, stamp)
    }
}

/// Where a file of this PC goes on the server, or `None` if it lies in no linked folder or
/// a name on the way down is ignored.
#[must_use]
pub fn save_target(links: &Links, ignore: &IgnoreRules, file: &Path) -> Option<RemotePath> {
    let (target, names) = links.remote_below(file)?;
    let ignored = names.iter().any(|name| ignore.matches(name));
    (!names.is_empty() && !ignored).then_some(target)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::{FolderPair, profile::tests::profile};

    const BEFORE: i64 = 1_000;
    const NOW: i64 = 5_000;

    fn stamp(size: u64, modified: i64) -> Stamp {
        Stamp {
            size,
            modified: Some(modified),
        }
    }

    fn file(size: u64, modified: i64) -> Entry {
        Entry::file("a.txt", size, Some(modified))
    }

    /// The verdict on a file of 7 bytes saved at [`NOW`], which was there at `before`.
    fn verdict(before: Option<i64>, there: Option<&Entry>, synced: &Synced) -> Verdict {
        let (server, target) = (ServerId("s".into()), RemotePath::parse("/srv/a.txt"));
        let saved = Saved {
            server: &server,
            target: &target,
            now: stamp(7, NOW),
            before: before.map(|time| stamp(5, time)),
        };
        saved.verdict(there, synced)
    }

    #[test]
    fn a_server_file_that_is_not_newer_than_before_the_save_is_replaced() {
        let synced = Synced::default();
        for time in [BEFORE - 100, BEFORE, BEFORE + 2] {
            let there = file(5, time);
            let upload = Verdict::Upload(Some(stamp(5, time)));
            assert_eq!(verdict(Some(BEFORE), Some(&there), &synced), upload);
        }
    }

    #[test]
    fn a_server_file_changed_since_is_a_conflict_although_the_save_is_newer() {
        let there = file(5, BEFORE + 3);
        let found = verdict(Some(BEFORE), Some(&there), &Synced::default());
        assert_eq!(found, Verdict::Conflict);
    }

    #[test]
    fn the_same_file_on_the_server_is_nothing_to_do() {
        let there = file(7, NOW);
        for before in [None, Some(BEFORE)] {
            let found = verdict(before, Some(&there), &Synced::default());
            assert_eq!(found, Verdict::Nothing);
        }
    }

    #[test]
    fn a_second_save_within_seconds_still_goes_up() {
        let there = file(7, NOW - 1);
        let upload = Verdict::Upload(Some(stamp(7, NOW - 1)));
        let found = verdict(Some(NOW - 1), Some(&there), &Synced::default());
        assert_eq!(found, upload);
    }

    #[test]
    fn a_save_within_the_same_second_and_of_the_same_size_goes_up() {
        let (server, target) = (ServerId("s".into()), RemotePath::parse("/srv/a.txt"));
        let saved = Saved {
            server: &server,
            target: &target,
            now: stamp(7, NOW),
            before: Some(stamp(7, NOW)),
        };
        let there = file(7, NOW);
        let upload = Verdict::Upload(Some(stamp(7, NOW)));
        assert_eq!(saved.verdict(Some(&there), &Synced::default()), upload);
    }

    #[test]
    fn a_new_file_goes_up_where_the_name_is_free() {
        let found = verdict(None, None, &Synced::default());
        assert_eq!(found, Verdict::Upload(None));
    }

    #[test]
    fn a_new_name_that_the_server_has_too_is_a_conflict() {
        let there = file(5, BEFORE);
        let found = verdict(None, Some(&there), &Synced::default());
        assert_eq!(found, Verdict::Conflict);
    }

    #[test]
    fn a_file_deleted_on_the_server_goes_up_again() {
        let found = verdict(Some(BEFORE), None, &Synced::default());
        assert_eq!(found, Verdict::Upload(None));
    }

    #[test]
    fn a_folder_in_the_way_is_a_conflict() {
        let folder = Entry::folder("a.txt");
        let found = verdict(Some(BEFORE), Some(&folder), &Synced::default());
        assert_eq!(found, Verdict::Conflict);
    }

    #[test]
    fn a_server_that_forgets_times_is_known_by_what_the_last_transfer_left() {
        let (server, target) = (ServerId("s".into()), RemotePath::parse("/srv/a.txt"));
        let mut synced = Synced::default();
        synced.record(&server, &target, stamp(5, BEFORE), stamp(5, 9_000));

        let left = file(5, 9_000);
        let upload = Verdict::Upload(Some(stamp(5, 9_000)));
        assert_eq!(verdict(Some(BEFORE), Some(&left), &synced), upload);
        let changed = file(5, 9_100);
        let conflict = verdict(Some(BEFORE), Some(&changed), &synced);
        assert_eq!(conflict, Verdict::Conflict);
    }

    fn links() -> Links {
        let mut server = profile("a.test");
        server.local_dir = Some(PathBuf::from(r"C:\site"));
        server.remote_dir = Some("/var/www".into());
        server.more_pairs.push(FolderPair {
            name: "theme".into(),
            local: PathBuf::from(r"C:\site\node_modules\theme"),
            remote: "/srv/theme".into(),
            web_address: None,
        });
        Links::of(&server)
    }

    fn target(file: &str) -> Option<String> {
        let found = save_target(&links(), &IgnoreRules::default(), Path::new(file));
        found.map(|path| path.as_str().to_owned())
    }

    #[test]
    fn a_file_goes_to_the_same_place_below_the_closest_pair() {
        assert_eq!(
            target(r"C:\site\a\b.css").as_deref(),
            Some("/var/www/a/b.css")
        );
        let inner = r"C:\site\node_modules\theme\t.css";
        assert_eq!(target(inner).as_deref(), Some("/srv/theme/t.css"));
    }

    #[test]
    fn ignored_names_anywhere_below_the_pair_stay_here() {
        for file in [
            r"C:\site\.env",
            r"C:\site\.git\index",
            r"C:\site\node_modules\x\y.js",
            r"C:\site\node_modules\theme\.env",
        ] {
            assert_eq!(target(file), None, "{file}");
        }
    }

    #[test]
    fn the_pair_folder_itself_and_other_folders_go_nowhere() {
        assert_eq!(target(r"C:\site"), None);
        assert_eq!(target(r"C:\other\a.txt"), None);
    }
}
