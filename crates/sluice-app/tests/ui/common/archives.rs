//! The archives of an invented server: a test says what an archive holds, sees what is asked
//! and lets the jobs go on.

use std::{collections::HashMap, sync::Mutex};

use sluice_core::{ArchiveContents, Refusal, RemotePath};
use sluice_remote::{
    ArchiveEvent, ArchiveFailure, Archiving, ArchivingPeer, Listed, PackJob, UnpackJob,
};
use tokio::sync::oneshot::error::TryRecvError;

use super::server::{FakeServer, Node};

/// What listing an archive turns out.
#[derive(Clone)]
pub enum Holds {
    /// Two files in the folder `shop`, with this much room on the server.
    Shop {
        free: u64,
    },
    Refused(Refusal),
}

/// One job that was started.
enum Work {
    Unpack(UnpackJob),
    Pack(PackJob),
}

struct Started {
    work: Work,
    peer: ArchivingPeer,
}

#[derive(Default)]
pub struct Archives {
    /// By name of the archive; every other one holds the shop.
    holds: Mutex<HashMap<String, Holds>>,
    jobs: Mutex<Vec<Started>>,
}

impl Archives {
    pub fn holds(&self, archive: &str, holds: Holds) {
        self.holds.lock().unwrap().insert(archive.to_owned(), holds);
    }

    pub fn list(&self, archive: &str) -> Listed {
        let holds = self.holds.lock().unwrap().get(archive).cloned();
        match holds.unwrap_or(Holds::Shop { free: 1 << 30 }) {
            Holds::Shop { free } => Listed::Ready {
                contents: ArchiveContents {
                    files: 2,
                    folders: 1,
                    bytes: 12_000,
                    first: vec!["shop/index.html".into(), "shop/style.css".into()],
                    entries: 3,
                    only_folder: Some("shop".into()),
                },
                stamp: "3 1790000000".into(),
                free: Some(free),
            },
            Holds::Refused(refusal) => Listed::Not(ArchiveFailure::Refused(refusal)),
        }
    }

    fn start(&self, work: Work) -> Archiving {
        let (archiving, peer) = Archiving::pair();
        self.jobs.lock().unwrap().push(Started { work, peer });
        archiving
    }

    pub fn unpack(&self, job: UnpackJob) -> Archiving {
        self.start(Work::Unpack(job))
    }

    pub fn pack(&self, job: PackJob) -> Archiving {
        self.start(Work::Pack(job))
    }

    /// How many jobs have been started.
    pub fn count(&self) -> usize {
        self.jobs.lock().unwrap().len()
    }

    pub fn unpacked(&self, job: usize) -> UnpackJob {
        match &self.jobs.lock().unwrap()[job].work {
            Work::Unpack(unpack) => unpack.clone(),
            Work::Pack(_) => panic!("job {job} packs"),
        }
    }

    pub fn packed(&self, job: usize) -> PackJob {
        match &self.jobs.lock().unwrap()[job].work {
            Work::Pack(pack) => pack.clone(),
            Work::Unpack(_) => panic!("job {job} unpacks"),
        }
    }

    fn report(&self, job: usize, event: ArchiveEvent) {
        let jobs = self.jobs.lock().unwrap();
        jobs[job].peer.events.try_send(event).unwrap();
    }

    pub fn progress(&self, job: usize, done: usize, total: usize) {
        self.report(job, ArchiveEvent::Progress { done, total });
    }

    pub fn fail(&self, job: usize, failure: ArchiveFailure) {
        self.report(job, ArchiveEvent::Failed(failure));
    }

    /// Whether the job has been asked to end, or nobody holds it any more.
    pub fn asked_to_stop(&self, job: usize) -> bool {
        let mut jobs = self.jobs.lock().unwrap();
        jobs[job].peer.stopped.try_recv() != Err(TryRecvError::Empty)
    }

    /// The job has removed what it made.
    pub fn stopped(&self, job: usize) {
        self.report(job, ArchiveEvent::Stopped);
    }
}

impl FakeServer {
    /// Ends a job well: what it makes is there now.
    pub fn finish_job(&self, job: usize) {
        let (folder, name, is_folder) = {
            let jobs = self.archives.jobs.lock().unwrap();
            match &jobs[job].work {
                Work::Unpack(unpack) => (unpack.folder.clone(), unpack.target.clone(), true),
                Work::Pack(pack) => (pack.folder.clone(), pack.target.clone(), false),
            }
        };
        let path = RemotePath::join(&folder, &name).unwrap();
        if is_folder {
            self.put(path.as_str(), Node::folder());
        } else {
            self.add_file(path.as_str());
        }
        self.archives.report(job, ArchiveEvent::Done);
    }
}
