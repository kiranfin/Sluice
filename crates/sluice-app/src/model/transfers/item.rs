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
        server: ServerId,
        files: Arc<dyn RemoteFs>,
        planned: PlannedFile,
    ) -> Self {
        Self {
            id,
            server,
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

    pub(super) fn same_target(&self, job: &Job) -> bool {
        match (&self.job, job) {
            (Job::Upload { to, .. }, Job::Upload { to: other, .. }) => to == other,
            (Job::Download { to, .. }, Job::Download { to: other, .. }) => to == other,
            _ => false,
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_questions_and_failures_survive_the_next_batch() {
        assert!(Outcome::AwaitsDirect.needs_attention());
        assert!(Outcome::Failed("no".into()).needs_attention());
        assert!(!Outcome::Done.needs_attention());
        assert!(!Outcome::Cancelled.needs_attention());
    }
}
