//! Releases from a folder instead of GitHub, in builds that can be driven by a script: for
//! screenshots and for a whole update tried on one PC. Set `SLUICE_RELEASES` to the folder.
//! It holds `latest.json` as GitHub would answer, the files of the release, `update-key.pub`,
//! and, to see the progress, an empty file `slow`.

use std::{
    fs,
    io::{Read as _, Write as _},
    path::PathBuf,
    sync::Arc,
    thread,
    time::Duration,
};

use sluice_core::Release;
use sluice_remote::{Fetching, Progress, PublicKey, Releases, UpdateError};

const PIECE: usize = 64 * 1024;
/// How long each piece takes when the folder holds `slow`.
const PAUSE: Duration = Duration::from_millis(60);

/// The folder of releases that stands in for GitHub.
pub(super) struct LocalReleases(pub(super) PathBuf);

impl LocalReleases {
    /// The key of the folder, which signs its files.
    pub(super) fn key(&self) -> PublicKey {
        let pem = fs::read_to_string(self.0.join("update-key.pub")).unwrap_or_default();
        PublicKey::from_pem(&pem)
    }
}

fn done<T: Send + 'static>(result: Result<T, UpdateError>) -> Fetching<T> {
    Box::pin(std::future::ready(result))
}

impl Releases for LocalReleases {
    fn latest(&self) -> Fetching<Release> {
        let answer = fs::read(self.0.join("latest.json"));
        let answer = answer.map_err(|error| UpdateError::Unreachable(error.to_string()));
        done(answer.and_then(|json| Release::from_answer(&json).ok_or(UpdateError::Answer)))
    }

    fn small_file(&self, _: &Release, name: &'static str) -> Fetching<Vec<u8>> {
        done(fs::read(self.0.join(name)).map_err(UpdateError::File))
    }

    fn installer(&self, release: &Release, into: PathBuf, progress: Arc<Progress>) -> Fetching<()> {
        let from = self.0.join(release.installer_name());
        let slow = self.0.join("slow").exists();
        // Runs where the download runs, in the background.
        Box::pin(async move { copy(&from, &into, slow, &progress) })
    }
}

fn copy(
    from: &std::path::Path,
    into: &std::path::Path,
    slow: bool,
    progress: &Progress,
) -> Result<(), UpdateError> {
    let total = fs::metadata(from)?.len();
    let (mut from, mut into) = (fs::File::open(from)?, fs::File::create(into)?);
    let mut piece = vec![0; PIECE];
    let mut done = 0;
    loop {
        if progress.is_cancelled() {
            return Err(UpdateError::Cancelled);
        }
        let read = from.read(&mut piece)?;
        if read == 0 {
            return Ok(());
        }
        into.write_all(&piece[..read])?;
        done += read as u64;
        progress.note(done, Some(total));
        if slow {
            thread::sleep(PAUSE);
        }
    }
}
