//! Listing, unpacking and packing the archives of a server with its own programs. Only SFTP
//! logins that run commands can.

mod job;
mod list;
mod said;

use sluice_core::{ArchiveContents, ArchiveKind, IgnoreRules, Refusal, RemotePath};
use tokio::sync::{mpsc, oneshot};

use crate::RemoteError;
pub(crate) use job::{pack, unpack};
pub(crate) use list::list;

/// How many reports may wait until the job has to wait too.
const WAITING_EVENTS: usize = 64;

/// Why an archive was not listed, unpacked or packed. Nothing on the server has changed.
#[derive(Debug)]
pub enum ArchiveFailure {
    /// The archive must not be unpacked.
    Refused(Refusal),
    /// The server lacks this program.
    Missing(String),
    /// The archive is another one than the one that was listed.
    Changed,
    /// The name of the result exists by now.
    Taken,
    /// The program of the server gave up, and said this about it.
    Program(String),
    /// The server could not be asked.
    Remote(RemoteError),
}

/// What listing an archive turns out.
#[derive(Debug)]
pub enum Listed {
    /// It may be unpacked.
    Ready {
        /// What it holds.
        contents: ArchiveContents,
        /// What the archive looked like, so that only this one is unpacked.
        stamp: String,
        /// How many bytes are free where it would go, if the server says.
        free: Option<u64>,
    },
    /// It cannot be unpacked.
    Not(ArchiveFailure),
}

/// An archive to unpack into a new folder beside it.
#[derive(Debug, Clone)]
pub struct UnpackJob {
    /// Where the archive is.
    pub folder: RemotePath,
    /// Its name.
    pub archive: String,
    /// [`Listed::Ready::stamp`].
    pub stamp: String,
    /// The name of the new folder.
    pub target: String,
    /// The one folder that everything in the archive is in, whose content becomes the
    /// content of the new folder.
    pub only_folder: Option<String>,
    /// How many entries it holds, to show how far it is.
    pub entries: usize,
}

/// Files and folders to pack into a new archive beside them.
#[derive(Debug, Clone)]
pub struct PackJob {
    /// Where they are.
    pub folder: RemotePath,
    /// What to pack.
    pub names: Vec<String>,
    /// The name of the archive, with its ending.
    pub target: String,
    /// Which kind of archive.
    pub kind: ArchiveKind,
    /// Names that are left out, with everything in them.
    pub left_out: IgnoreRules,
}

/// What a running job reports.
#[derive(Debug)]
pub enum ArchiveEvent {
    /// How far it is, in entries.
    Progress {
        /// How many are done.
        done: usize,
        /// Of how many.
        total: usize,
    },
    /// The result is there. The last thing that is reported.
    Done,
    /// It was stopped, and what it had made is removed. The last thing that is reported.
    Stopped,
    /// It could not be done. The last thing that is reported.
    Failed(ArchiveFailure),
}

/// Ends a running job. Letting go of it ends the job, too.
#[derive(Debug)]
pub struct ArchiveStop(oneshot::Sender<()>);

impl ArchiveStop {
    /// Ends the job. What it has made is removed before it reports that it has stopped.
    pub fn stop(self) {
        // Fails only once the job has ended by itself.
        let _ = self.0.send(());
    }
}

/// What a job reports, in order.
#[derive(Debug)]
pub struct ArchiveEvents(mpsc::Receiver<ArchiveEvent>);

impl ArchiveEvents {
    /// The next report, or `None` if there is nothing more.
    pub async fn next(&mut self) -> Option<ArchiveEvent> {
        self.0.recv().await
    }

    /// The next report if one is already there.
    pub fn waiting(&mut self) -> Option<ArchiveEvent> {
        self.0.try_recv().ok()
    }
}

/// A running job as its user holds it.
#[derive(Debug)]
pub struct Archiving {
    /// Ends it.
    pub stopper: ArchiveStop,
    /// What it reports.
    pub events: ArchiveEvents,
}

/// The other end of an [`Archiving`], for whoever runs it.
#[derive(Debug)]
pub struct ArchivingPeer {
    /// Resolves once the job is to end.
    pub stopped: oneshot::Receiver<()>,
    /// Takes the reports.
    pub events: mpsc::Sender<ArchiveEvent>,
}

impl Archiving {
    /// Both ends of a new job.
    #[must_use]
    pub fn pair() -> (Self, ArchivingPeer) {
        let (stop, stopped) = oneshot::channel();
        let (events, received) = mpsc::channel(WAITING_EVENTS);
        let archiving = Self {
            stopper: ArchiveStop(stop),
            events: ArchiveEvents(received),
        };
        (archiving, ArchivingPeer { stopped, events })
    }
}
