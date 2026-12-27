//! Asking the server what an archive holds, and judging it before anything is unpacked.

use sluice_core::{ArchiveKind, ArchiveReading, ListingFormat, Refusal, RemotePath};

use super::{
    ArchiveFailure, Listed,
    said::{Errors, Lines},
};
use crate::{
    Execution, ExecutionEvent, Finish, RemoteError, files::with_room, transfer::Pool, wire::Dialer,
};

/// Lists the file `name` of `folder`.
pub(crate) async fn list<D: Dialer>(
    pool: &Pool<D>,
    folder: RemotePath,
    name: String,
) -> Result<Listed, RemoteError> {
    let Some((archive, kind)) = folder.join(&name).zip(ArchiveKind::of(&name)) else {
        return Err(RemoteError::Protocol(format!("not an archive: {name}")));
    };
    let kind = match kind {
        ArchiveKind::Zip => "zip",
        ArchiveKind::TarGz => "tar",
    };
    let open = || {
        let dialer = pool.dialer();
        let (archive, folder) = (archive.clone(), folder.clone());
        async move {
            let connection = dialer.ssh().await?;
            connection
                .list_archive(archive.as_str(), folder.as_str(), kind)
                .await
        }
    };
    Ok(read(with_room(pool, open).await?).await)
}

/// What the script has said so far.
#[derive(Default)]
struct Listing {
    stamp: String,
    free: Option<u64>,
    reading: Option<ArchiveReading>,
}

impl Listing {
    fn line(&mut self, line: &str) -> Result<(), Refusal> {
        if let Some(reading) = &mut self.reading {
            return reading.line(line);
        }
        if let Some(stamp) = line.strip_prefix("sluice-stamp ") {
            stamp.clone_into(&mut self.stamp);
        } else if let Some(df) = line.strip_prefix("sluice-free ") {
            self.free = free(df);
        } else if let Some(word) = line.strip_prefix("sluice-format ") {
            self.reading = ListingFormat::from_word(word).map(ArchiveReading::new);
        }
        Ok(())
    }

    /// What the whole listing amounts to.
    fn finish(self) -> Listed {
        let Some(reading) = self.reading else {
            let unclear = "the listing did not start".to_owned();
            return Listed::Not(ArchiveFailure::Program(unclear));
        };
        match reading.finish() {
            Ok(contents) => Listed::Ready {
                contents,
                stamp: self.stamp,
                free: self.free,
            },
            Err(refusal) => refused(refusal),
        }
    }
}

const fn refused(refusal: Refusal) -> Listed {
    Listed::Not(ArchiveFailure::Refused(refusal))
}

/// The bytes that the line of `df -Pk` says are free: the column before the percentage.
fn free(df: &str) -> Option<u64> {
    let words: Vec<&str> = df.split_whitespace().collect();
    let percent = words.iter().position(|word| word.ends_with('%'))?;
    let free: u64 = words.get(percent.checked_sub(1)?)?.parse().ok()?;
    Some(free.saturating_mul(1024))
}

async fn read(mut execution: Execution) -> Listed {
    let mut output = Lines::default();
    let mut errors = Errors::default();
    let mut listing = Listing::default();
    while let Some(event) = execution.events.next().await {
        match event {
            ExecutionEvent::Output { bytes, error: true } => errors.take(&bytes),
            ExecutionEvent::Output { bytes, .. } => {
                let Some(lines) = output.take(&bytes) else {
                    return refused(Refusal::Unreadable(String::new()));
                };
                // Leaving closes the channel, which ends the program.
                if let Some(refusal) = lines.iter().find_map(|line| listing.line(line).err()) {
                    return refused(refusal);
                }
            }
            // `unzip` ends with 1 if it only has something to remark.
            ExecutionEvent::Ended(Finish::Code(0 | 1)) if listing.reading.is_some() => {
                return listing.finish();
            }
            ExecutionEvent::Ended(finish) => return Listed::Not(errors.failure(&finish)),
        }
    }
    Listed::Not(ArchiveFailure::Remote(RemoteError::Disconnected))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn free_room_is_the_column_before_the_percentage() {
        let line = "overlay  1055762868 38161816 963897580  4% /";
        assert_eq!(free(line), Some(963_897_580 * 1024));
        assert_eq!(free("C:/Program Files 10 5 5 50% /c"), Some(5 * 1024));
        assert_eq!(free(""), None);
    }
}
