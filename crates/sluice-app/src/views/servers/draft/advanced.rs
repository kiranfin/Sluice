//! What the form keeps under "Erweitert", and how much of it a server uses.

use sluice_core::{IgnoreRules, Protocol};

use super::{Draft, blank, trimmed};

impl Draft {
    /// Whether upload on save can work. A live server never gets files by itself, and
    /// without linked folders there is nothing to watch.
    pub(in crate::views::servers) fn may_upload_on_save(&self) -> bool {
        !self.ticks.production && self.links_folders()
    }

    /// How many of the advanced settings are in use, so that the folded heading does not
    /// hide that there is something. What the protocol hides or cannot work does not count.
    pub(in crate::views::servers) fn advanced_in_use(&self) -> usize {
        let ssh = self.protocol == Protocol::Sftp;
        let typed = || {
            let commands = self.commands.iter().map(trimmed);
            commands.filter(|command| !blank(command))
        };
        let follows = self.after_upload.as_ref();
        let used = [
            ssh && self.jump.is_some(),
            !self.web_address.trim().is_empty(),
            !self.more_pairs.is_empty(),
            IgnoreRules::parse(&self.ignore) != IgnoreRules::default(),
            self.ticks.upload_on_save && self.may_upload_on_save(),
            !self.ticks.versions,
            ssh && typed().next().is_some(),
            ssh && follows.is_some_and(|id| typed().any(|command| command.id == *id)),
        ];
        used.into_iter().filter(|used| *used).count()
    }
}

#[cfg(test)]
mod tests {
    use sluice_core::{Bookmark, CommandId, FolderPair, ServerCommand, ServerId};

    use super::*;

    fn pair() -> FolderPair {
        FolderPair {
            name: "blog".into(),
            local: r"C:\blog".into(),
            remote: "/srv/blog".into(),
            web_address: None,
        }
    }

    fn command(name: &str) -> ServerCommand {
        ServerCommand {
            id: CommandId::new(),
            name: name.into(),
            line: String::new(),
            folder: None,
        }
    }

    fn after(change: impl FnOnce(&mut Draft)) -> usize {
        let mut draft = Draft::default();
        change(&mut draft);
        draft.advanced_in_use()
    }

    #[test]
    fn a_new_server_uses_nothing_and_bookmarks_do_not_count() {
        assert_eq!(after(|_| {}), 0);
        let marked = after(|draft| draft.bookmarks = vec![Bookmark::Remote("/var".into())]);
        assert_eq!(marked, 0);
    }

    #[test]
    fn each_setting_counts_as_one() {
        assert_eq!(after(|draft| draft.jump = Some(ServerId::new())), 1);
        assert_eq!(after(|draft| draft.web_address = "x".into()), 1);
        assert_eq!(after(|draft| draft.more_pairs = vec![pair(), pair()]), 1);
        assert_eq!(after(|draft| draft.ignore = "dist".into()), 1);
        assert_eq!(after(|draft| draft.ignore = String::new()), 1);
        assert_eq!(after(|draft| draft.ticks.versions = false), 1);
        let commands = vec![command("one"), command("two")];
        assert_eq!(after(|draft| draft.commands = commands), 1);
        let follower = command("build");
        let both = after(|draft| {
            draft.after_upload = Some(follower.id.clone());
            draft.commands = vec![follower];
        });
        assert_eq!(both, 2);
    }

    #[test]
    fn what_was_not_typed_does_not_count() {
        let standard = Draft::default().ignore.replace(", ", " ,  ");
        assert_eq!(after(|draft| draft.ignore = standard), 0);
        assert_eq!(after(|draft| draft.web_address = "  ".into()), 0);
        assert_eq!(after(|draft| draft.commands = vec![command(" ")]), 0);
        assert_eq!(
            after(|draft| draft.after_upload = Some(CommandId::new())),
            0
        );
    }

    #[test]
    fn what_the_protocol_hides_does_not_count() {
        let used = after(|draft| {
            draft.protocol = Protocol::Ftp;
            draft.jump = Some(ServerId::new());
            let follower = command("build");
            draft.after_upload = Some(follower.id.clone());
            draft.commands = vec![follower];
        });
        assert_eq!(used, 0);
    }

    #[test]
    fn upload_on_save_needs_linked_folders_and_no_live_server() {
        let mut draft = Draft::default();
        draft.ticks.upload_on_save = true;
        assert!(!draft.may_upload_on_save());
        assert_eq!(draft.advanced_in_use(), 0);

        draft.local_dir = Some(r"C:\site".into());
        draft.remote_dir = "/srv".into();
        assert!(draft.may_upload_on_save());
        assert_eq!(draft.advanced_in_use(), 1);

        draft.ticks.production = true;
        assert!(!draft.may_upload_on_save());
        assert_eq!(draft.advanced_in_use(), 0);
    }
}
