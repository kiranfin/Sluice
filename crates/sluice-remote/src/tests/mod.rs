//! Transfers, folder changes and planning against a server in memory.

mod browse;
mod chmod;
mod compare;
mod login;
mod memory;
mod ops;
mod plan;
mod replace;
mod transfer;
mod versions;

use std::{
    fs,
    path::{Path, PathBuf},
    sync::Arc,
};

use sluice_core::{CompareRules, IgnoreRules, RemotePath, ServerId, Synced};
use tokio::runtime::Handle;

use crate::{
    Control, DirectWrite, Job, Receipt, RemoteError, RemoteFs, Replace, Writing, files::Files,
};
use memory::{Memory, MemoryDialer};

/// A folder below the system temp folder, removed when dropped.
struct TempFolder(PathBuf);

impl TempFolder {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("sluice-remote-{}", sluice_core::unique_id()));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn file(&self, name: &str, data: &[u8]) -> PathBuf {
        let path = self.0.join(name);
        fs::create_dir_all(path.parent().unwrap_or(Path::new("."))).unwrap();
        fs::write(&path, data).unwrap();
        path
    }

    fn names(&self) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(&self.0)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }
}

impl Drop for TempFolder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Gives a file of this PC the time the files in memory have.
fn keep_time(path: &Path) {
    let time = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_000);
    let file = fs::File::options().write(true).open(path).unwrap();
    file.set_modified(time).unwrap();
}

/// What comparisons take into account in tests.
fn rules() -> CompareRules {
    CompareRules {
        server: ServerId("test".into()),
        ignore: IgnoreRules::default(),
        synced: Synced::default(),
    }
}

/// A connected account on `server`.
fn files(server: &Memory) -> Files<MemoryDialer> {
    Files::new(Handle::current(), server.wire(), MemoryDialer::own(server))
}

/// A connected account whose login the user was asked about.
fn asked_files(server: &Memory, account: &'static str) -> Files<MemoryDialer> {
    let dialer = MemoryDialer::shared(server, account);
    Files::new(Handle::current(), server.wire(), dialer)
}

fn path(text: &str) -> RemotePath {
    RemotePath::parse(text)
}

/// Content that shows when bytes end up in the wrong place.
fn pattern(length: usize) -> Vec<u8> {
    (0..length)
        .map(|index| u8::try_from(index % 251).unwrap_or(0))
        .collect()
}

async fn run(server: &Memory, job: Job) -> Result<Receipt, RemoteError> {
    files(server)
        .transfer(job, Arc::new(Control::default()))
        .await
}

fn upload(from: &Path, to: &str) -> Job {
    Job::Upload {
        from: from.to_owned(),
        to: path(to),
        writing: Writing::Beside,
        replace: Replace::Any,
        keep: None,
    }
}

fn download(from: &str, to: &Path) -> Job {
    Job::Download {
        from: path(from),
        to: to.to_owned(),
        root: false,
    }
}
