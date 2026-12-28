//! The differences of two texts as patches, which the view shows.

use std::time::Duration;

use similar::{DiffTag, TextDiff};

/// After this the comparison gets coarser instead of slower.
const LIMIT: Duration = Duration::from_secs(2);
/// Unchanged lines shown around a change.
const CONTEXT: usize = 3;

/// Two patches of the same comparison, and how much changed.
pub struct Patches {
    /// The changes with a few lines around them.
    pub near: String,
    /// Every line.
    pub whole: String,
    /// Places where something changed.
    pub changes: usize,
    /// Lines only the new text has.
    pub added: usize,
    /// Lines only the old text has.
    pub removed: usize,
}

impl Patches {
    /// Compares two texts whose lines end with a line feed. The names in the patches are
    /// never those of the server.
    #[must_use]
    pub fn of(old: &str, new: &str) -> Self {
        let diff = TextDiff::configure().timeout(LIMIT).diff_lines(old, new);
        let patch = |context| {
            let mut patch = diff.unified_diff();
            patch.context_radius(context).header("a/file", "b/file");
            patch.to_string()
        };
        let mut this = Self {
            near: patch(CONTEXT),
            whole: patch(old.lines().count() + new.lines().count()),
            changes: 0,
            added: 0,
            removed: 0,
        };
        let mut inside = false;
        for op in diff.ops() {
            let changed = op.tag() != DiffTag::Equal;
            if changed {
                this.changes += usize::from(!inside);
                this.removed += op.old_range().len();
                this.added += op.new_range().len();
            }
            inside = changed;
        }
        this
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::component::diff::DiffFile;

    use super::*;

    fn counts(patch: &str) -> (usize, usize) {
        let files = DiffFile::parse(patch).unwrap();
        assert_eq!(files.len(), 1);
        (files[0].additions(), files[0].deletions())
    }

    #[test]
    fn changes_are_counted_by_place_and_by_line() {
        let old = "a\nb\nc\nd\ne\nf\ng\nh\ni\nj\nk\nl\n";
        let new = "a\nB\nc\nd\ne\nf\ng\nh\ni\nj\nk\nl\nm\n";

        let found = Patches::of(old, new);

        assert_eq!((found.changes, found.added, found.removed), (2, 2, 1));
        assert_eq!(counts(&found.near), (2, 1));
        assert!(!found.near.contains("\n g\n"), "far from both changes");
        assert!(found.whole.contains("\n g\n"));
    }

    #[test]
    fn lines_that_look_like_the_head_of_a_patch_stay_lines() {
        let found = Patches::of("-- a\n++ b\n", "-- c\n++ d\n");

        assert_eq!(counts(&found.near), (2, 2));
    }

    #[test]
    fn an_empty_side_can_be_read() {
        let found = Patches::of("", "a\n");

        assert_eq!(counts(&found.near), (1, 0));
        assert_eq!(counts(&found.whole), (1, 0));
    }
}
