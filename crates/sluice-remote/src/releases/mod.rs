//! Where new versions of Sluice come from, and the check a download has to pass before it may
//! be started. The source is only ever believed as far as the signature reaches.

mod fetch;
mod github;
mod verify;

use std::{
    future::Future,
    io,
    path::PathBuf,
    pin::Pin,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
};

use sluice_core::Release;

pub use fetch::load_installer;
pub use github::GitHubReleases;
pub use verify::PublicKey;

/// Why a newer version could not be found or loaded.
#[derive(Debug, thiserror::Error)]
pub enum UpdateError {
    /// No answer, or a refusal.
    #[error("the release cannot be reached: {0}")]
    Unreachable(String),
    /// The answer is not what GitHub sends.
    #[error("the answer about the release cannot be read")]
    Answer,
    /// The checksums are not signed with our key.
    #[error("the signature of the checksums is wrong")]
    Signature,
    /// The signed checksums do not name the installer.
    #[error("the checksums name no installer")]
    NotListed,
    /// The file differs from what was signed.
    #[error("the installer does not match its checksum")]
    Checksum,
    /// More than a release file may be.
    #[error("the file is too large")]
    TooLarge,
    /// The file cannot be written or read here.
    #[error("the file cannot be written: {0}")]
    File(#[from] io::Error),
    /// The user has given up.
    #[error("the download was cancelled")]
    Cancelled,
}

/// Work on a release that goes on by itself and may be awaited anywhere.
pub type Fetching<T> = Pin<Box<dyn Future<Output = Result<T, UpdateError>> + Send>>;

/// Where releases are.
pub trait Releases: Send + Sync {
    /// The newest release.
    fn latest(&self) -> Fetching<Release>;

    /// A small file of a release, such as the checksums.
    fn small_file(&self, release: &Release, name: &'static str) -> Fetching<Vec<u8>>;

    /// Writes the installer of a release into `into`. `progress` says how far it is and
    /// whether to stop.
    fn installer(&self, release: &Release, into: PathBuf, progress: Arc<Progress>) -> Fetching<()>;
}

/// How far a download has come, and the wish to end it.
#[derive(Debug, Default)]
pub struct Progress {
    done: AtomicU64,
    total: AtomicU64,
    cancelled: AtomicBool,
}

impl Progress {
    /// Notes how many bytes are there, of `total` if the source says how many there are.
    pub fn note(&self, done: u64, total: Option<u64>) {
        self.done.store(done, Ordering::Relaxed);
        self.total.store(total.unwrap_or(0), Ordering::Relaxed);
    }

    /// The share that is there, from 0 to 100, if the size is known.
    #[must_use]
    pub fn percent(&self) -> Option<u64> {
        let total = self.total.load(Ordering::Relaxed);
        let done = self.done.load(Ordering::Relaxed).min(total);
        (total > 0).then(|| done.saturating_mul(100) / total)
    }

    /// Asks the download to stop.
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Relaxed);
    }

    /// Whether it was asked to.
    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Relaxed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_share_is_only_said_when_the_size_is_known() {
        let progress = Progress::default();
        progress.note(10, None);
        assert_eq!(progress.percent(), None);
        progress.note(10, Some(40));
        assert_eq!(progress.percent(), Some(25));
        progress.note(90, Some(40));
        assert_eq!(progress.percent(), Some(100));
    }
}
