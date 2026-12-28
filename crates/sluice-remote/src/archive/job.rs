//! Unpacking and packing on the server, over a channel of its own: how far it is, stopping
//! it and how it went.

use std::sync::Arc;

use sluice_core::ArchiveKind;
use tokio::sync::oneshot;

use super::{
    ArchiveEvent, ArchiveFailure, ArchivingPeer, PackJob, UnpackJob,
    said::{Errors, Lines},
};
use crate::{
    Execution, ExecutionEvent, Finish, RemoteError,
    files::with_room,
    ssh::Connection,
    transfer::{self, Pool},
    wire::Dialer,
};

/// What the packing script writes first, followed by the number of entries.
const TOTAL: &str = "sluice-total ";

pub(crate) async fn unpack<D: Dialer>(pool: &Pool<D>, job: UnpackJob, peer: ArchivingPeer) {
    let words = unpack_words(&job, transfer::part_name());
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let open = || async {
        let connection = shell(pool).await?;
        connection.unpack(&words).await
    };
    run(with_room(pool, open).await, job.entries, peer).await;
}

pub(crate) async fn pack<D: Dialer>(pool: &Pool<D>, job: PackJob, peer: ArchivingPeer) {
    let hidden = format!("{}{}", transfer::part_name(), job.kind.ending());
    let words = pack_words(&job, hidden);
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let open = || async {
        let connection = shell(pool).await?;
        connection.pack(&words).await
    };
    // The script says how many entries there are.
    run(with_room(pool, open).await, 0, peer).await;
}

/// A connection whose login runs commands, asked before a script whose input has to stay
/// open, which a login that only transfers files would never answer.
async fn shell<D: Dialer>(pool: &Pool<D>) -> Result<Arc<Connection>, RemoteError> {
    let connection = pool.dialer().ssh().await?;
    if Arc::clone(&connection).runs_commands().await? {
        Ok(connection)
    } else {
        Err(RemoteError::NoShell)
    }
}

/// The words of the unpacking script, see there.
fn unpack_words(job: &UnpackJob, hidden: String) -> Vec<String> {
    let kind = match ArchiveKind::of(&job.archive) {
        Some(ArchiveKind::Zip) => "zip",
        _ => "tar",
    };
    vec![
        job.folder.as_str().to_owned(),
        job.archive.clone(),
        job.stamp.clone(),
        hidden,
        job.target.clone(),
        job.only_folder.clone().unwrap_or_default(),
        kind.to_owned(),
    ]
}

/// The words of the packing script, see there. The names start with "./", so that none is
/// taken for an option.
fn pack_words(job: &PackJob, hidden: String) -> Vec<String> {
    let kind = match job.kind {
        ArchiveKind::Zip => "zip",
        ArchiveKind::TarGz => "tar",
    };
    let ignored = job.left_out.find_patterns();
    let mut words = vec![
        job.folder.as_str().to_owned(),
        hidden,
        job.target.clone(),
        kind.to_owned(),
        ignored.len().to_string(),
    ];
    words.extend(ignored);
    words.extend(job.names.iter().map(|name| format!("./{name}")));
    words
}

/// Follows a started script to its end and reports on it.
async fn run(started: Result<Execution, RemoteError>, total: usize, peer: ArchivingPeer) {
    let ArchivingPeer { stopped, events } = peer;
    let end = match started {
        Ok(execution) => follow(execution, total, stopped, &events).await,
        Err(error) => ArchiveEvent::Failed(ArchiveFailure::Remote(error)),
    };
    if let ArchiveEvent::Failed(failure) = &end {
        tracing::warn!(?failure, "the archive job failed");
    }
    // Nobody listens only once the tab is closed.
    let _ = events.send(end).await;
}

/// How far a script is, read from its output: every line names an entry.
struct Progress {
    done: usize,
    total: usize,
}

impl Progress {
    /// `true` if the lines say something new.
    fn take(&mut self, lines: &[String]) -> bool {
        for line in lines {
            // Only the first line can be the number of entries, which no program writes.
            match line.strip_prefix(TOTAL) {
                Some(total) if self.done == 0 && self.total == 0 => {
                    self.total = total.trim().parse().unwrap_or_default();
                }
                _ => self.done += 1,
            }
        }
        !lines.is_empty() && self.total > 0
    }

    fn event(&self) -> ArchiveEvent {
        ArchiveEvent::Progress {
            done: self.done.min(self.total),
            total: self.total,
        }
    }
}

async fn follow(
    mut execution: Execution,
    total: usize,
    mut stopped: oneshot::Receiver<()>,
    events: &tokio::sync::mpsc::Sender<ArchiveEvent>,
) -> ArchiveEvent {
    let mut output = Lines::default();
    let mut errors = Errors::default();
    let mut progress = Progress { done: 0, total };
    let mut asked = false;
    loop {
        let event = tokio::select! {
            event = execution.events.next() => event,
            // The script ends when its input closes, and removes what it has made.
            _ = &mut stopped, if !asked => {
                asked = true;
                execution.input.close();
                continue;
            }
        };
        match event {
            Some(ExecutionEvent::Output { bytes, error: true }) => errors.take(&bytes),
            Some(ExecutionEvent::Output { bytes, .. }) => {
                // A name that is too long for a line counts no further.
                let lines = output.take(&bytes).unwrap_or_default();
                if progress.take(&lines) {
                    // Missing one of these changes nothing.
                    let _ = events.try_send(progress.event());
                }
            }
            Some(ExecutionEvent::Ended(finish)) => return outcome(&finish, asked, &errors),
            None => return outcome(&Finish::Lost, asked, &errors),
        }
    }
}

/// A script that is asked to stop may still have finished just before.
fn outcome(finish: &Finish, asked: bool, errors: &Errors) -> ArchiveEvent {
    match finish {
        Finish::Code(0) => ArchiveEvent::Done,
        _ if asked => ArchiveEvent::Stopped,
        finish => ArchiveEvent::Failed(errors.failure(finish)),
    }
}

#[cfg(test)]
mod tests {
    use sluice_core::{IgnoreRules, RemotePath};

    use super::*;

    #[test]
    fn names_to_pack_never_read_as_options() {
        let job = PackJob {
            folder: RemotePath::parse("/srv"),
            names: vec!["-rf".into(), "css".into()],
            target: "a.zip".into(),
            kind: ArchiveKind::Zip,
            left_out: IgnoreRules::parse("node_modules, a?"),
        };
        let words = pack_words(&job, ".sluice-x.zip".into());
        assert_eq!(
            words,
            [
                "/srv",
                ".sluice-x.zip",
                "a.zip",
                "zip",
                "2",
                "node_modules",
                r"a\?",
                "./-rf",
                "./css"
            ]
        );
    }

    #[test]
    fn progress_counts_the_names_after_the_number_of_entries() {
        let mut progress = Progress { done: 0, total: 0 };
        let lines = |text: &[&str]| {
            text.iter()
                .map(|line| (*line).to_owned())
                .collect::<Vec<_>>()
        };
        assert!(progress.take(&lines(&["sluice-total 2", "./a", "./b", "./c"])));
        assert!(matches!(
            progress.event(),
            ArchiveEvent::Progress { done: 2, total: 2 }
        ));
    }
}
