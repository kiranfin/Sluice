//! One run of the queue, from the first start until nothing runs any more: how fast it goes
//! and what came of it.

use std::{
    collections::BTreeMap,
    time::{Duration, Instant},
};

use sluice_core::Rate;

use super::{Outcome, TransferItem};

/// Before this, the time left is a guess.
const SETTLED: Duration = Duration::from_secs(3);

/// How fast everything goes and how long it still takes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Pace {
    /// Bytes per second of all transfers together.
    pub speed: Option<u64>,
    /// Time until the queue is empty.
    pub left: Option<Duration>,
}

/// What a run of the queue did, told once nothing runs any more. Cancelled files are not
/// counted, the user knows about those.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Ended {
    /// How long it ran.
    pub took: Duration,
    /// Files that are at their target.
    pub arrived: usize,
    /// Files that are not, although nobody stopped them.
    pub failed: usize,
    /// Files that only wait for an answer.
    pub waiting: usize,
    /// Whether any of them went to a server.
    pub uploads: bool,
    /// Whether any of them came from a server.
    pub downloads: bool,
    /// Names of their servers, each once, in alphabetical order.
    pub servers: Vec<String>,
}

/// How one file of the run ended.
pub(super) struct End {
    outcome: Outcome,
    upload: bool,
    server: String,
}

impl End {
    pub(super) fn of(item: &TransferItem) -> Option<Self> {
        Some(Self {
            outcome: item.outcome.clone()?,
            upload: item.is_upload(),
            server: item.server_name.clone(),
        })
    }
}

/// A run of the queue that is going on.
pub(super) struct Batch {
    since: Instant,
    /// By the id of the entry, so that a second attempt replaces the first.
    ends: BTreeMap<u64, End>,
    bytes: Rate,
    files: Rate,
    moved: u64,
    finished: u64,
}

impl Batch {
    pub(super) fn new(now: Instant) -> Self {
        let mut batch = Self {
            since: now,
            ends: BTreeMap::new(),
            bytes: Rate::default(),
            files: Rate::default(),
            moved: 0,
            finished: 0,
        };
        batch.sample(now);
        batch
    }

    /// Bytes that one of the transfers has copied.
    pub(super) fn add(&mut self, bytes: u64) {
        self.moved = self.moved.saturating_add(bytes);
    }

    pub(super) fn end(&mut self, id: u64, end: End) {
        self.finished += 1;
        self.ends.insert(id, end);
    }

    /// Drops an entry that a new attempt for the same file has replaced.
    pub(super) fn forget(&mut self, id: u64) {
        self.ends.remove(&id);
    }

    /// Notes where things stand, for the speeds.
    pub(super) fn sample(&mut self, now: Instant) {
        self.bytes.add(now, self.moved);
        self.files.add(now, self.finished);
    }

    pub(super) fn pace(&self, now: Instant, bytes_left: u64, files_left: u64) -> Pace {
        let settled = now.saturating_duration_since(self.since) >= SETTLED;
        // Many small files take longer than their bytes say.
        let left = self.bytes.time_for(bytes_left);
        let left = left.max(self.files.time_for(files_left));
        Pace {
            speed: self.bytes.per_second().filter(|&speed| speed > 0),
            left: left.filter(|_| settled),
        }
    }

    pub(super) fn ended(self, now: Instant) -> Ended {
        let mut ended = Ended {
            took: now.saturating_duration_since(self.since),
            ..Ended::default()
        };
        for end in self.ends.into_values() {
            match end.outcome {
                Outcome::Done => ended.arrived += 1,
                Outcome::Failed(_) => ended.failed += 1,
                Outcome::AwaitsDirect(_) => ended.waiting += 1,
                Outcome::Cancelled => continue,
            }
            ended.uploads |= end.upload;
            ended.downloads |= !end.upload;
            ended.servers.push(end.server);
        }
        ended.servers.sort();
        ended.servers.dedup();
        ended
    }
}
