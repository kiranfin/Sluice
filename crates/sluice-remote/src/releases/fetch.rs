//! Loads the installer of a release and only keeps it if it is what was signed.

use std::{
    fs,
    path::{Path, PathBuf},
    sync::Arc,
};

use sluice_core::{Release, SIGNATURE_FILE, SUMS_FILE, checksum_of};

use super::{Progress, PublicKey, Releases, UpdateError, verify::has_hash};

/// Loads the installer of `release` into `folder` and checks it against the signed checksums.
/// The signature is checked before the installer is loaded. Anything that does not hold
/// leaves no file behind.
///
/// Reads and writes files, so it belongs on a background task.
///
/// # Errors
///
/// Says why there is no installer that may be started.
pub async fn load_installer(
    releases: Arc<dyn Releases>,
    release: Release,
    folder: PathBuf,
    key: PublicKey,
    progress: Arc<Progress>,
) -> Result<PathBuf, UpdateError> {
    let sums = releases.small_file(&release, SUMS_FILE).await?;
    let signature = releases.small_file(&release, SIGNATURE_FILE).await?;
    key.verify(&sums, &signature)?;
    // The version is in the name, so the checksums of an old release do not name it.
    let name = release.installer_name();
    let listed = std::str::from_utf8(&sums).ok();
    let expected = listed
        .and_then(|sums| checksum_of(sums, &name))
        .ok_or(UpdateError::NotListed)?;

    fs::create_dir_all(&folder)?;
    let path = folder.join(name);
    let loaded = releases
        .installer(&release, path.clone(), progress.clone())
        .await;
    let checked = loaded.and_then(|()| {
        if progress.is_cancelled() {
            return Err(UpdateError::Cancelled);
        }
        has_hash(&path, &expected)
    });
    match checked {
        Ok(()) => Ok(path),
        Err(error) => {
            discard(&path);
            Err(error)
        }
    }
}

fn discard(path: &Path) {
    if let Err(error) = fs::remove_file(path)
        && error.kind() != std::io::ErrorKind::NotFound
    {
        tracing::warn!(%error, "a download that failed stays");
    }
}

#[cfg(test)]
mod tests {
    use std::{fmt::Write as _, future::ready};

    use aws_lc_rs::{
        digest::{SHA256, digest},
        signature::{Ed25519KeyPair, KeyPair as _},
    };

    use super::*;
    use crate::releases::Fetching;

    /// A source with whatever a test puts into it.
    struct Source {
        sums: Vec<u8>,
        signature: Vec<u8>,
        installer: Vec<u8>,
    }

    impl Releases for Source {
        fn latest(&self) -> Fetching<Release> {
            unreachable!("not asked for here")
        }

        fn small_file(&self, _: &Release, name: &'static str) -> Fetching<Vec<u8>> {
            let file = if name == SUMS_FILE {
                self.sums.clone()
            } else {
                self.signature.clone()
            };
            Box::pin(ready(Ok(file)))
        }

        fn installer(&self, _: &Release, into: PathBuf, _: Arc<Progress>) -> Fetching<()> {
            let written = fs::write(into, &self.installer).map_err(UpdateError::File);
            Box::pin(ready(written))
        }
    }

    fn release() -> Release {
        Release::from_answer(br#"{"tag_name":"v1.1.0"}"#).unwrap()
    }

    fn key_pair() -> (Ed25519KeyPair, PublicKey) {
        let pair = Ed25519KeyPair::generate().unwrap();
        let spki = [
            &[
                0x30, 0x2a, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x03, 0x21, 0x00,
            ][..],
            pair.public_key().as_ref(),
        ]
        .concat();
        let pem = format!(
            "-----BEGIN PUBLIC KEY-----\n{}\n-----END PUBLIC KEY-----\n",
            base64(&spki)
        );
        (pair, PublicKey::from_pem(&pem))
    }

    fn base64(bytes: &[u8]) -> String {
        const LETTERS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut out = String::new();
        for chunk in bytes.chunks(3) {
            let mut block = [0; 4];
            block[1..=chunk.len()].copy_from_slice(chunk);
            let number = u32::from_be_bytes(block);
            for index in 0..4 {
                if index <= chunk.len() {
                    let at = (number >> (18 - 6 * index)) & 63;
                    out.push(char::from(LETTERS[at as usize]));
                } else {
                    out.push('=');
                }
            }
        }
        out
    }

    fn sums_for(name: &str, content: &[u8]) -> Vec<u8> {
        let hash = digest(&SHA256, content)
            .as_ref()
            .iter()
            .fold(String::new(), |mut hex, byte| {
                let _ = write!(hex, "{byte:02x}");
                hex
            });
        format!("{hash}  {name}\n").into_bytes()
    }

    /// A signed release as the workflow makes it.
    fn signed(pair: &Ed25519KeyPair) -> Source {
        let installer = b"the new Sluice".to_vec();
        let sums = sums_for("Sluice-1.1.0-setup.exe", &installer);
        let signature = pair.sign(&sums).as_ref().to_vec();
        Source {
            sums,
            signature,
            installer,
        }
    }

    /// Runs the whole load and says what happened and whether a file is left.
    async fn load(source: Source, key: &PublicKey) -> (Result<PathBuf, UpdateError>, bool) {
        let folder =
            std::env::temp_dir().join(format!("sluice-fetch-{}-{:p}", std::process::id(), &source));
        let result = load_installer(
            Arc::new(source),
            release(),
            folder.clone(),
            key.clone(),
            Arc::default(),
        )
        .await;
        let left = folder.join("Sluice-1.1.0-setup.exe").exists();
        let _ = fs::remove_dir_all(folder);
        (result, left)
    }

    #[tokio::test]
    async fn a_signed_installer_is_kept() {
        let (pair, key) = key_pair();

        let (result, left) = load(signed(&pair), &key).await;

        assert!(result.is_ok() && left, "{result:?}");
    }

    #[tokio::test]
    async fn another_key_or_a_wrong_signature_starts_nothing() {
        let (pair, key) = key_pair();
        let (_, other) = key_pair();
        let mut broken = signed(&pair);
        broken.signature[0] ^= 1;

        for (source, key) in [(signed(&pair), &other), (broken, &key)] {
            let (result, left) = load(source, key).await;
            assert!(matches!(result, Err(UpdateError::Signature)), "{result:?}");
            assert!(!left);
        }
    }

    #[tokio::test]
    async fn a_key_that_cannot_be_read_accepts_nothing() {
        let (pair, _) = key_pair();

        let (result, _) = load(signed(&pair), &PublicKey::from_pem("not a key")).await;

        assert!(matches!(result, Err(UpdateError::Signature)));
    }

    #[tokio::test]
    async fn a_changed_installer_is_deleted() {
        let (pair, key) = key_pair();
        let mut source = signed(&pair);
        source.installer = b"something else".to_vec();

        let (result, left) = load(source, &key).await;

        assert!(matches!(result, Err(UpdateError::Checksum)), "{result:?}");
        assert!(!left);
    }

    #[tokio::test]
    async fn checksums_of_an_older_release_do_not_name_the_new_installer() {
        let (pair, key) = key_pair();
        let installer = b"the old Sluice".to_vec();
        let sums = sums_for("Sluice-1.0.0-setup.exe", &installer);
        let signature = pair.sign(&sums).as_ref().to_vec();
        let source = Source {
            sums,
            signature,
            installer,
        };

        let (result, left) = load(source, &key).await;

        assert!(matches!(result, Err(UpdateError::NotListed)), "{result:?}");
        assert!(!left);
    }
}
