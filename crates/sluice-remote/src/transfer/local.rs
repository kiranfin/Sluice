//! The files on this PC: opening what goes up, and putting what came down into its place.

use std::{
    io,
    path::{Path, PathBuf},
    time::{Duration, UNIX_EPOCH},
};

use sluice_core::Stamp;
use tokio::fs::{self, File};

use super::{Receipt, part_name};
use crate::RemoteError;

/// Opens the source and reads its size and time.
pub(crate) async fn open_source(path: &Path) -> Result<(File, Stamp), RemoteError> {
    let file = File::open(path).await.map_err(RemoteError::local)?;
    let metadata = file.metadata().await.map_err(RemoteError::local)?;
    let modified = metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .and_then(|since| i64::try_from(since.as_secs()).ok());
    let stamp = Stamp {
        size: metadata.len(),
        modified,
    };
    Ok((file, stamp))
}

/// The file a link stands for, so that the link stays one.
pub(super) async fn target_of(path: &Path) -> Result<PathBuf, RemoteError> {
    match fs::symlink_metadata(path).await {
        Ok(metadata) if metadata.is_symlink() => {
            fs::canonicalize(path).await.map_err(RemoteError::local)
        }
        _ => Ok(path.to_owned()),
    }
}

/// The file `to` stands for, and a name beside it for what is not complete yet.
pub(crate) async fn part_beside(to: &Path) -> Result<(PathBuf, PathBuf), RemoteError> {
    let target = target_of(to).await?;
    let written = target.with_file_name(part_name());
    Ok((target, written))
}

/// Checks that `written` holds all of the source, gives it its time and moves it to
/// `target`.
pub(crate) async fn put_in_place(
    written: &Path,
    target: &Path,
    source: Stamp,
) -> Result<Receipt, RemoteError> {
    let file = File::options()
        .write(true)
        .open(written)
        .await
        .map_err(RemoteError::local)?;
    let arrived = file.metadata().await.map_err(RemoteError::local)?.len();
    if arrived != source.size {
        return Err(RemoteError::Incomplete {
            expected: source.size,
            actual: arrived,
        });
    }
    let time = source
        .modified
        .and_then(|seconds| u64::try_from(seconds).ok())
        .map(|seconds| UNIX_EPOCH + Duration::from_secs(seconds));
    if let Some(time) = time {
        file.into_std()
            .await
            .set_modified(time)
            .map_err(RemoteError::local)?;
    }
    fs::rename(written, target)
        .await
        .map_err(|error| RemoteError::local(why_kept(target, error)))?;
    Ok(Receipt {
        local: source,
        server: source,
        unkept: None,
    })
}

/// Windows refuses to replace a file that another program holds with "access denied", as
/// if the right were missing. Asking for the right to delete it tells the two apart.
#[cfg(windows)]
fn why_kept(target: &Path, error: io::Error) -> io::Error {
    use std::os::windows::fs::OpenOptionsExt as _;

    const DELETE: u32 = 0x0001_0000;
    const NOT_SHARED: i32 = 32;
    if error.kind() != io::ErrorKind::PermissionDenied {
        return error;
    }
    match std::fs::OpenOptions::new().access_mode(DELETE).open(target) {
        Err(held) if held.raw_os_error() == Some(NOT_SHARED) => held,
        _ => error,
    }
}

#[cfg(not(windows))]
fn why_kept(_: &Path, error: io::Error) -> io::Error {
    error
}

/// Removes a temporary file that will not be completed.
pub(crate) async fn remove_part(path: &Path) {
    if let Err(error) = fs::remove_file(path).await {
        tracing::warn!(%error, path = %path.display(), "temporary file left behind");
    }
}
