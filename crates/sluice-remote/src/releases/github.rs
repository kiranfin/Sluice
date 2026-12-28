//! The releases of the project on GitHub. No token is sent. Each call runs on a thread of its
//! own, HTTPS only, with limits for time and size.

use std::{
    fs::File,
    io::{self, Read, Write},
    path::PathBuf,
    sync::Arc,
    thread,
    time::Duration,
};

use rustls::crypto::aws_lc_rs;
use sluice_core::Release;
use tokio::sync::oneshot;
use ureq::{
    Agent,
    tls::{Certificate, RootCerts, TlsConfig, TlsProvider},
};

use super::{Fetching, Progress, Releases, UpdateError};

const LATEST: &str = "https://api.github.com/repos/kiranfin/Sluice/releases/latest";
/// GitHub asks every client to name itself.
const AGENT: &str = "Sluice";

const CONNECT: Duration = Duration::from_secs(15);
const SMALL: Duration = Duration::from_secs(30);
/// The installer may take long on a slow line, but not forever.
const LARGE: Duration = Duration::from_mins(20);

const MOST_ANSWER_BYTES: u64 = 1024 * 1024;
const MOST_SMALL_BYTES: u64 = 64 * 1024;
const MOST_INSTALLER_BYTES: u64 = 200 * 1024 * 1024;
const PIECE: usize = 64 * 1024;

/// Asks GitHub.
#[derive(Debug, Default, Clone, Copy)]
pub struct GitHubReleases;

impl Releases for GitHubReleases {
    fn latest(&self) -> Fetching<Release> {
        in_background(|| {
            let answer = get(LATEST, SMALL, MOST_ANSWER_BYTES)?;
            Release::from_answer(&answer).ok_or(UpdateError::Answer)
        })
    }

    fn small_file(&self, release: &Release, name: &'static str) -> Fetching<Vec<u8>> {
        let address = release.file_address(name);
        in_background(move || get(&address, SMALL, MOST_SMALL_BYTES))
    }

    fn installer(&self, release: &Release, into: PathBuf, progress: Arc<Progress>) -> Fetching<()> {
        let address = release.file_address(&release.installer_name());
        in_background(move || {
            let mut response = agent(LARGE)
                .get(&address)
                .call()
                .map_err(|error| unreachable(&error))?;
            let total = response.body().content_length();
            let file = File::create(into)?;
            let body = response.body_mut().as_reader();
            copy(body, file, total, MOST_INSTALLER_BYTES, &progress)
        })
    }
}

fn in_background<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, UpdateError> + Send + 'static,
) -> Fetching<T> {
    let (sender, receiver) = oneshot::channel();
    let started = thread::Builder::new()
        .name("sluice-releases".into())
        // Nobody may be waiting any more; then the answer is of no use to anyone.
        .spawn(move || drop(sender.send(work())));
    Box::pin(async move {
        started?;
        let lost = || UpdateError::Unreachable("the request ended without an answer".into());
        receiver.await.unwrap_or_else(|_| Err(lost()))
    })
}

/// A client that trusts the certificates Windows trusts, with our own crypto library.
fn agent(limit: Duration) -> Agent {
    let loaded = rustls_native_certs::load_native_certs();
    for error in &loaded.errors {
        tracing::warn!(%error, "a root certificate cannot be read");
    }
    let roots = loaded
        .certs
        .iter()
        .map(|certificate| Certificate::from_der(certificate.as_ref()).to_owned());
    let tls = TlsConfig::builder()
        .provider(TlsProvider::Rustls)
        .root_certs(RootCerts::Specific(Arc::new(roots.collect())))
        .unversioned_rustls_crypto_provider(Arc::new(aws_lc_rs::default_provider()))
        .build();
    let config = Agent::config_builder()
        .https_only(true)
        .user_agent(AGENT)
        .tls_config(tls)
        .timeout_connect(Some(CONNECT))
        .timeout_global(Some(limit))
        .build();
    config.into()
}

fn get(address: &str, time: Duration, most: u64) -> Result<Vec<u8>, UpdateError> {
    let mut response = agent(time)
        .get(address)
        .call()
        .map_err(|error| unreachable(&error))?;
    let mut answer = Vec::new();
    let body = response.body_mut().as_reader();
    copy(body, &mut answer, None, most, &Progress::default())?;
    Ok(answer)
}

fn unreachable(error: &ureq::Error) -> UpdateError {
    UpdateError::Unreachable(error.to_string())
}

/// Copies piece by piece, so that the progress moves and a cancel is heard, and no more than
/// `most` bytes.
fn copy(
    mut from: impl Read,
    mut into: impl Write,
    total: Option<u64>,
    most: u64,
    progress: &Progress,
) -> Result<(), UpdateError> {
    let mut piece = vec![0; PIECE];
    let mut done = 0;
    loop {
        if progress.is_cancelled() {
            return Err(UpdateError::Cancelled);
        }
        let read = match from.read(&mut piece) {
            Ok(0) => break,
            Ok(read) => read,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(UpdateError::Unreachable(error.to_string())),
        };
        done += read as u64;
        if done > most {
            return Err(UpdateError::TooLarge);
        }
        into.write_all(&piece[..read])?;
        progress.note(done, total);
    }
    into.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_copy_counts_and_stops_when_asked() {
        let progress = Progress::default();
        let data = vec![7; PIECE * 2];
        let mut out = Vec::new();

        let size = data.len() as u64;
        copy(data.as_slice(), &mut out, Some(size), size, &progress).unwrap();

        assert_eq!(out, data);
        assert_eq!(progress.percent(), Some(100));

        progress.cancel();
        let stopped = copy(data.as_slice(), &mut Vec::new(), None, size, &progress);
        assert!(matches!(stopped, Err(UpdateError::Cancelled)));
    }

    #[test]
    fn an_answer_that_is_too_large_is_refused() {
        let data = vec![7; PIECE + 1];
        let most = PIECE as u64;

        let result = copy(
            data.as_slice(),
            &mut Vec::new(),
            None,
            most,
            &Progress::default(),
        );

        assert!(matches!(result, Err(UpdateError::TooLarge)));
    }

    #[test]
    fn a_line_that_breaks_is_no_file_problem() {
        struct Broken;
        impl Read for Broken {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                Err(io::ErrorKind::ConnectionReset.into())
            }
        }

        let result = copy(Broken, &mut Vec::new(), None, 1, &Progress::default());

        assert!(matches!(result, Err(UpdateError::Unreachable(_))));
    }

    #[test]
    fn only_https_is_asked() {
        let error = get("http://127.0.0.1:9/", SMALL, 10).unwrap_err();

        assert!(
            error.to_string().to_lowercase().contains("https"),
            "{error}"
        );
    }
}
