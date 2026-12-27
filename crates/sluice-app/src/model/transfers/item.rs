//! One entry of the queue.

use std::{path::PathBuf, sync::Arc, time::Instant};

use gpui_kit::SharedString;
use sluice_core::{Rate, ServerId};
use sluice_remote::{
    Control, DirectWrite, Job, Phase, PlannedFile, Receipt, RemoteError, RemoteFs, Replace, Unkept,
    Writing,
};

use crate::strings;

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
    AwaitsDirect(DirectWrite),
}

impl Outcome {
    /// Whether the user still has to see or decide something, so that the entry has to
    /// stay when new transfers come in.
    #[must_use]
    pub fn needs_attention(&self) -> bool {
        matches!(self, Self::Failed(_) | Self::AwaitsDirect(_))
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
    /// Set if an upload replaced a file without keeping a version of it.
    pub unkept: Option<Unkept>,
    /// Progress and cancel switch of the current attempt.
    pub control: Arc<Control>,
    pub(super) files: Arc<dyn RemoteFs>,
    /// What the current attempt has copied, lately.
    rate: Rate,
    /// Asked for again while it was being copied.
    again: Option<Box<Request>>,
}

/// A file somebody wants copied.
pub(super) struct Request {
    pub server: ServerId,
    pub server_name: String,
    pub files: Arc<dyn RemoteFs>,
    pub planned: PlannedFile,
}

impl TransferItem {
    pub(super) fn new(id: u64, request: Request) -> Self {
        Self {
            id,
            server: request.server,
            server_name: request.server_name,
            name: request.planned.name,
            size: request.planned.size,
            job: request.planned.job,
            outcome: None,
            unkept: None,
            control: queued(),
            files: request.files,
            rate: Rate::default(),
            again: None,
        }
    }

    /// Takes a second request for the same target. While this one waits for its turn, it
    /// still reads the source and needs nothing more; a copy under way may have read the old
    /// content, so the request is kept for afterwards.
    pub(super) fn ask_again(&mut self, request: Request) {
        if self.control.phase() != Phase::Waiting {
            self.again = Some(Box::new(request));
        }
    }

    /// Drops a request that waits for this copy to end.
    pub(super) fn forget_again(&mut self) {
        self.again = None;
    }

    /// The copy to make now that this one has arrived. It may replace what this one left.
    pub(super) fn follow_up(&mut self, receipt: &Receipt) -> Option<Request> {
        let mut next = *self.again.take()?;
        if let (
            Job::Upload { writing, .. },
            Job::Upload {
                writing: now,
                replace,
                keep: None,
                ..
            },
        ) = (&self.job, &mut next.planned.job)
        {
            if *writing == Writing::Direct {
                *now = Writing::Direct;
            }
            if *replace != Replace::Any {
                *replace = Replace::Only(receipt.server);
            }
        }
        Some(next)
    }

    /// Whether it is still waiting or running.
    #[must_use]
    pub fn is_active(&self) -> bool {
        self.outcome.is_none()
    }

    /// Why it waits for the user's word to write into the file itself, if it does.
    #[must_use]
    pub fn direct_reason(&self) -> Option<DirectWrite> {
        match self.outcome {
            Some(Outcome::AwaitsDirect(reason)) => Some(reason),
            _ => None,
        }
    }

    /// Whether it waits for the user to log in again.
    #[must_use]
    pub fn awaits_login(&self) -> bool {
        self.is_active() && self.control.phase() == Phase::AwaitingLogin
    }

    /// Whether it goes to the server.
    #[must_use]
    pub fn is_upload(&self) -> bool {
        matches!(self.job, Job::Upload { .. })
    }

    /// Looks at what was copied since the last time and returns how much that is.
    pub(super) fn measure(&mut self, now: Instant) -> u64 {
        let moved = self.control.moved();
        let more = moved.saturating_sub(self.rate.latest());
        self.rate.add(now, moved);
        more
    }

    /// Bytes per second, while it runs and there is something to say.
    #[must_use]
    pub fn speed(&self) -> Option<u64> {
        let running = self.is_active() && self.control.phase() == Phase::Running;
        self.rate.per_second().filter(|&speed| running && speed > 0)
    }

    /// Bytes that still have to be copied.
    pub(super) fn left(&self) -> u64 {
        self.size.saturating_sub(self.control.progress().0)
    }

    /// Ends it with `reason` although nothing went wrong with the copy itself.
    pub(super) fn give_up(&mut self, reason: &'static str) {
        self.outcome = Some(Outcome::Failed(reason.into()));
        self.control.cancel();
        self.again = None;
    }

    /// Takes in how the current attempt ended.
    pub(super) fn settle(&mut self, result: &Result<Receipt, RemoteError>) {
        // Given up on before it ended, so the reason is known already.
        if self.outcome.is_some() {
            return;
        }
        self.outcome = Some(match result {
            Ok(_) => Outcome::Done,
            Err(RemoteError::Cancelled) => Outcome::Cancelled,
            Err(RemoteError::NeedsDirectWrite(reason)) => Outcome::AwaitsDirect(*reason),
            Err(error) => {
                tracing::warn!(%error, name = self.name, "transfer failed");
                Outcome::Failed(strings::transfer_error(error))
            }
        });
        self.unkept = result.as_ref().ok().and_then(|receipt| receipt.unkept);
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

    /// Whether `job` of `server` would write into the same file.
    pub(super) fn same_target(&self, server: &ServerId, job: &Job) -> bool {
        Target::of(&self.server, &self.job) == Target::of(server, job)
    }

    /// The file it writes into.
    pub(super) fn target(&self) -> Target {
        Target::of(&self.server, &self.job)
    }

    pub(super) fn restart(&mut self) {
        self.outcome = None;
        self.unkept = None;
        self.control = queued();
        self.rate = Rate::default();
        // It reads the source anew.
        self.again = None;
    }

    pub(super) fn write_directly(&mut self) {
        if let Job::Upload { writing, .. } = &mut self.job {
            *writing = Writing::Direct;
        }
    }
}

/// A transfer of this list waits for a lost login, since the user sees it here.
fn queued() -> Arc<Control> {
    Arc::new(Control::patient())
}

/// The file a transfer writes into. Downloads from different servers can end in one file,
/// uploads to different servers cannot.
#[derive(Debug, PartialEq, Eq, Hash)]
pub(super) enum Target {
    Server(ServerId, String),
    Here(PathBuf),
}

impl Target {
    pub(super) fn of(server: &ServerId, job: &Job) -> Self {
        match job {
            Job::Upload { to, .. } => Self::Server(server.clone(), to.as_str().to_owned()),
            Job::Download { to, .. } => Self::Here(to.clone()),
        }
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
            writing: Writing::Beside,
            replace: Replace::Any,
            keep: None,
        };
        assert_eq!(Target::of(&web, &upload), Target::of(&web, &upload));
        assert_ne!(Target::of(&web, &upload), Target::of(&db, &upload));

        let download = Job::Download {
            from: RemotePath::parse("/srv/index.html"),
            to: "site/index.html".into(),
            root: false,
        };
        assert_eq!(Target::of(&web, &download), Target::of(&db, &download));
    }

    #[test]
    fn open_questions_and_failures_survive_the_next_batch() {
        assert!(Outcome::AwaitsDirect(DirectWrite::Permissions).needs_attention());
        assert!(Outcome::Failed("no".into()).needs_attention());
        assert!(!Outcome::Done.needs_attention());
        assert!(!Outcome::Cancelled.needs_attention());
    }
}
