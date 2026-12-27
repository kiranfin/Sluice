//! Copying single files between this PC and a server.

mod control;
mod copy;
mod download;
mod local;
mod pool;
mod run;
mod turn;
mod upload;
mod way;

use std::path::PathBuf;

use sluice_core::{RemotePath, Stamp};

pub use control::{Control, Phase};
pub(crate) use local::{open_source, part_beside, put_in_place, remove_part};
pub(crate) use pool::Pool;
pub(crate) use upload::no_room;
pub use upload::{Keep, Unkept};

use crate::{
    RemoteError,
    wire::{Dialer, Wire},
};

/// One file to copy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Job {
    /// From this PC to the server.
    Upload {
        /// The file on this PC.
        from: PathBuf,
        /// Where it goes.
        to: RemotePath,
        /// How the content gets into its place.
        writing: Writing,
        /// What may be replaced.
        replace: Replace,
        /// Save the old file on this PC first.
        keep: Option<Keep>,
    },
    /// From the server to this PC.
    Download {
        /// The file on the server.
        from: RemotePath,
        /// Where it goes.
        to: PathBuf,
        /// Read it with `sudo`, because the account may not.
        root: bool,
    },
}

impl Job {
    /// Whether only `sudo` can do it.
    pub(crate) fn needs_root(&self) -> bool {
        matches!(
            self,
            Self::Upload {
                writing: Writing::Root,
                ..
            } | Self::Download { root: true, .. }
        )
    }
}

/// How an upload gets the content into its place. Anything but the first only on the user's
/// word.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Writing {
    /// Into a temporary file beside the target, which then takes its place.
    Beside,
    /// Into the file itself: an interrupted transfer then leaves half a file.
    Direct,
    /// Beside the target, with `sudo`.
    Root,
}

/// What an upload may replace.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Replace {
    /// Whatever is there.
    Any,
    /// Only the file in exactly this state, as it was last seen.
    Only(Stamp),
    /// Nothing: the name has to be free.
    Nothing,
}

impl Replace {
    /// Whether what is there now may be replaced.
    pub(crate) fn allows(self, found: Option<Stamp>) -> bool {
        match self {
            Self::Any => true,
            Self::Only(expected) => found == Some(expected),
            Self::Nothing => found.is_none(),
        }
    }
}

/// Both sides as a finished transfer left them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Receipt {
    /// The file on this PC.
    pub local: Stamp,
    /// The file on the server.
    pub server: Stamp,
    /// Set if an upload replaced a file although versions are kept, without keeping one.
    pub unkept: Option<Unkept>,
}

/// Copies the file of `job`, with a connection from `pool`.
pub(crate) async fn transfer<D: Dialer>(
    pool: &Pool<D>,
    job: Job,
    control: &Control,
) -> Result<Receipt, RemoteError> {
    match job {
        Job::Upload {
            from,
            to,
            writing,
            replace,
            keep,
        } => {
            // A job for `sudo` does not come this way, so anything else writes beside.
            let direct = writing == Writing::Direct;
            let task = upload::Upload::new(from, to, direct, replace, keep);
            run::run(pool, task, control).await
        }
        Job::Download { from, to, .. } => {
            run::run(pool, download::Download::new(from, to), control).await
        }
    }
}

/// What the retry loop needs from one direction.
pub(crate) trait Task<W: Wire>: Send {
    /// What [`Task::commit`] needs to know about the copy.
    type Sent: Send;

    /// Finishes or undoes what a lost connection left half done. A receipt means that the
    /// copy is in place.
    fn settle(
        &mut self,
        _wire: &W,
    ) -> impl Future<Output = Result<Option<Receipt>, RemoteError>> + Send {
        std::future::ready(Ok(None))
    }

    /// Copies the content, resuming what an earlier attempt left. May be dropped at any
    /// point, when the user cancels.
    fn send(
        &mut self,
        wire: &W,
        control: &Control,
    ) -> impl Future<Output = Result<Self::Sent, RemoteError>> + Send;

    /// Puts the copy in place. Runs to its end.
    fn commit(
        &mut self,
        wire: &W,
        sent: Self::Sent,
    ) -> impl Future<Output = Result<Receipt, RemoteError>> + Send;

    /// Removes an unfinished copy on this PC.
    fn discard_local(&mut self) -> impl Future<Output = ()> + Send {
        std::future::ready(())
    }

    /// Whether something on the server has to be tidied up.
    fn has_leftover(&self) -> bool {
        false
    }

    /// Removes the unfinished copy on the server, as well as that works.
    fn discard(&mut self, _wire: &W) -> impl Future<Output = ()> + Send {
        std::future::ready(())
    }

    /// What the user has to know if the server could not be tidied up.
    fn stranded(&self) -> Option<RemoteError> {
        None
    }
}

/// A name for a temporary file that nothing else uses.
pub(crate) fn part_name() -> String {
    format!(".sluice-{}.part", sluice_core::unique_id())
}

/// A name for an old file that waits until its successor is in place.
fn aside_name() -> String {
    format!(".sluice-{}.old", sluice_core::unique_id())
}

/// Whether a name is one of Sluice's own temporary files, which an upload puts beside its
/// target for a while.
#[must_use]
pub fn is_temporary(name: &str) -> bool {
    let own = name.strip_prefix(".sluice-");
    let ending = own.and_then(|rest| rest.rsplit_once('.'));
    matches!(ending, Some((_, "part" | "old")))
}
