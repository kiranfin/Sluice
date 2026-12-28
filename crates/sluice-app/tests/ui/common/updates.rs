//! What stands in for GitHub and Setup: a release with a real signature of a test key, and an
//! installer that only takes notes.

use std::{
    fmt::Write as _,
    fs,
    future::poll_fn,
    io,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    task::{Poll, Waker},
};

use aws_lc_rs::{
    digest::{SHA256, digest},
    signature::{Ed25519KeyPair, KeyPair as _},
};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use sluice_app::services::Installer;
use sluice_core::{Release, SUMS_FILE};
use sluice_remote::{Fetching, Progress, PublicKey, Releases, UpdateError};

const INSTALLER: &[u8] = b"the setup of a newer Sluice";

/// Lets a test decide when a download goes on.
#[derive(Default)]
struct Hold {
    held: AtomicBool,
    waiting: Mutex<Vec<Waker>>,
}

impl Hold {
    async fn wait(&self) {
        poll_fn(|context| {
            if !self.held.load(Ordering::Relaxed) {
                return Poll::Ready(());
            }
            self.waiting.lock().unwrap().push(context.waker().clone());
            Poll::Pending
        })
        .await;
    }
}

/// The releases of the project, as a test wants them.
pub struct FakeReleases {
    key: Ed25519KeyPair,
    /// The version that is offered; an old one, so that nothing shows unless a test says so.
    pub version: Mutex<String>,
    pub notes: Mutex<String>,
    pub offline: AtomicBool,
    /// The installer is not the one that was signed.
    pub tampered: AtomicBool,
    hold: Arc<Hold>,
    pub asked: AtomicUsize,
}

impl Default for FakeReleases {
    fn default() -> Self {
        Self {
            key: Ed25519KeyPair::generate().unwrap(),
            version: Mutex::new("0.0.1".into()),
            notes: Mutex::new("- Something new\n- With `code` in it".into()),
            offline: AtomicBool::new(false),
            tampered: AtomicBool::new(false),
            hold: Arc::default(),
            asked: AtomicUsize::new(0),
        }
    }
}

impl FakeReleases {
    pub fn offer(&self, version: &str) {
        *self.version.lock().unwrap() = version.into();
    }

    pub fn public_key(&self) -> PublicKey {
        // The fixed start of an Ed25519 key in X.509, followed by the key itself.
        let start = [
            0x30, 0x2a, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x03, 0x21, 0x00,
        ];
        let der = [&start[..], self.key.public_key().as_ref()].concat();
        let body = STANDARD.encode(der);
        PublicKey::from_pem(&format!(
            "-----BEGIN PUBLIC KEY-----\n{body}\n-----END PUBLIC KEY-----\n"
        ))
    }

    /// Downloads stop halfway until [`Self::release`].
    pub fn hold(&self) {
        self.hold.held.store(true, Ordering::Relaxed);
    }

    pub fn release(&self) {
        self.hold.held.store(false, Ordering::Relaxed);
        self.hold
            .waiting
            .lock()
            .unwrap()
            .drain(..)
            .for_each(Waker::wake);
    }

    fn sums(&self) -> Vec<u8> {
        let hash = digest(&SHA256, INSTALLER);
        let hex = hash.as_ref().iter().fold(String::new(), |mut hex, byte| {
            let _ = write!(hex, "{byte:02x}");
            hex
        });
        let version = self.version.lock().unwrap();
        format!("{hex}  Sluice-{version}-setup.exe\n").into_bytes()
    }
}

fn done<T: Send + 'static>(result: Result<T, UpdateError>) -> Fetching<T> {
    Box::pin(std::future::ready(result))
}

impl Releases for FakeReleases {
    fn latest(&self) -> Fetching<Release> {
        self.asked.fetch_add(1, Ordering::Relaxed);
        if self.offline.load(Ordering::Relaxed) {
            return done(Err(UpdateError::Unreachable("no network".into())));
        }
        let answer = serde_json::json!({
            "tag_name": format!("v{}", self.version.lock().unwrap()),
            "body": *self.notes.lock().unwrap(),
        });
        let release = Release::from_answer(answer.to_string().as_bytes());
        done(release.ok_or(UpdateError::Answer))
    }

    fn small_file(&self, _: &Release, name: &'static str) -> Fetching<Vec<u8>> {
        let sums = self.sums();
        done(Ok(if name == SUMS_FILE {
            sums
        } else {
            self.key.sign(&sums).as_ref().to_vec()
        }))
    }

    fn installer(&self, _: &Release, into: PathBuf, progress: Arc<Progress>) -> Fetching<()> {
        let hold = self.hold.clone();
        let content = if self.tampered.load(Ordering::Relaxed) {
            b"something else".to_vec()
        } else {
            INSTALLER.to_vec()
        };
        Box::pin(async move {
            let whole = content.len() as u64;
            progress.note(whole / 2, Some(whole));
            hold.wait().await;
            if progress.is_cancelled() {
                return Err(UpdateError::Cancelled);
            }
            fs::write(into, &content)?;
            progress.note(whole, Some(whole));
            Ok(())
        })
    }
}

/// Setup that is never started.
#[derive(Default)]
pub struct FakeInstaller {
    /// Says this Sluice is the portable program.
    pub portable: AtomicBool,
}

impl Installer for FakeInstaller {
    fn is_installed(&self) -> bool {
        !self.portable.load(Ordering::Relaxed)
    }

    fn start(&self, _: &Path) -> io::Result<()> {
        Ok(())
    }
}
