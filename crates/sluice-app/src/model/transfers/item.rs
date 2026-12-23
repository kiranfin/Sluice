//! One entry of the queue.

use std::sync::Arc;

use gpui_kit::SharedString;
use sluice_core::ServerId;
use sluice_remote::{Control, Job, PlannedFile, RemoteFs};

/// How a transfer ended, or why it waits for the user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// The file is there.
    Done,
    /// The text says why it is not.
    Failed(SharedString),
    /// The user stopped it.
    Cancelled,
    /// Only writing into the file itself would work, which needs the user's word.
    AwaitsDirect,
}

impl Outcome {
    /// Whether the user still has to see or decide something, so that the entry has to
    /// stay when new transfers come in.
    #[must_use]
    pub fn needs_attention(&self) -> bool {
        matches!(self, Self::Failed(_) | Self::AwaitsDirect)
    }
}

/// One file in the queue.
pub struct TransferItem {
    /// Stable identity in this queue.
    pub id: u64,
    /// Server it belongs to.
    pub server: ServerId,
    /// Its name at the time, which stays readable after the server is removed.
    pub server_name: String,
    /// File name.
    pub name: String,
    /// Size of the source when it was planned.
    pub size: u64,
    /// What to copy.
    pub job: Job,
    /// `None` while waiting or running.
    pub outcome: Option<Outcome>,
    /// Progress and cancel switch of the current attempt.
    pub control: Arc<Control>,
    pub(super) files: Arc<dyn RemoteFs>,
}

impl TransferItem {
    pub(super) fn new(
        id: u64,
        (server, server_name): (ServerId, String),
        files: Arc<dyn RemoteFs>,
        planned: PlannedFile,
    ) -> Self {
        Self {
            id,
            server,
            server_name,
            name: planned.name,
            size: planned.size,
            job: planned.job,
            outcome: None,
            control: Arc::default(),
            files,
        }
    }

    /// Whether it is still waiting or running.
    #[must_use]
    pub fn is_active(&self) -> bool {
        self.outcome.is_none()
    }

    /// Whether it goes to the server.
    #[must_use]
    pub fn is_upload(&self) -> bool {
        matches!(self.job, Job::Upload { .. })
    }

    /// Share of the file that has been copied, from 0 to 100.
    #[must_use]
    pub fn percent(&self) -> u8 {
        if self.outcome == Some(Outcome::Done) {
            return 100;
        }
        let (done, total) = self.control.progress();
        let percent = done.saturating_mul(100).checked_div(total).unwrap_or(0);
        u8::try_from(percent.min(100)).unwrap_or(100)
    }

    /// Whether `job` of `server` would write into the same file. Downloads from different
    /// servers can, uploads cannot.
    pub(super) fn same_target(&self, server: &ServerId, job: &Job) -> bool {
        same_target((&self.server, &self.job), (server, job))
    }

    pub(super) fn restart(&mut self) {
        self.outcome = None;
        self.control = Arc::default();
    }

    pub(super) fn write_directly(&mut self) {
        if let Job::Upload { direct, .. } = &mut self.job {
            *direct = true;
        }
    }
}

fn same_target((server, job): (&ServerId, &Job), (other, next): (&ServerId, &Job)) -> bool {
    match (job, next) {
        (Job::Upload { to, .. }, Job::Upload { to: place, .. }) => server == other && to == place,
        (Job::Download { to, .. }, Job::Download { to: place, .. }) => to == place,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use sluice_core::RemotePath;
    use sluice_remote::Replace;

    use super::*;

    #[test]
    fn the_same_path_on_two_servers_is_not_the_same_file() {
        let (web, db) = (ServerId("web".into()), ServerId("db".into()));
        let upload = Job::Upload {
            from: "site/index.html".into(),
            to: RemotePath::parse("/srv/index.html"),
            direct: false,
            replace: Replace::Any,
        };
        assert!(same_target((&web, &upload), (&web, &upload)));
        assert!(!same_target((&web, &upload), (&db, &upload)));

        let download = Job::Download {
            from: RemotePath::parse("/srv/index.html"),
            to: "site/index.html".into(),
        };
        assert!(same_target((&web, &download), (&db, &download)));
    }

    #[test]
    fn open_questions_and_failures_survive_the_next_batch() {
        assert!(Outcome::AwaitsDirect.needs_attention());
        assert!(Outcome::Failed("no".into()).needs_attention());
        assert!(!Outcome::Done.needs_attention());
        assert!(!Outcome::Cancelled.needs_attention());
    }
}
