//! Replacing a file as root with the same guarantees as an upload: a link stays a link, only
//! what was last seen is replaced, the old content is kept on this PC, and the new one takes
//! the place in one step with the owner and rights of the old file.

mod script;

use std::{path::PathBuf, sync::Arc};

use sluice_core::{RemotePath, Stamp};
use tokio::{fs::File, io::AsyncReadExt as _, io::AsyncWriteExt as _};

use self::script::{WRITE, failed};
use super::{RootWord, rooted::Rooted, seen, talk, unclear};
use crate::{
    Control, Receipt, RemoteError, Replace,
    ssh::Connection,
    transfer::{self, Keep, Unkept},
};

/// How much of the file is read and sent per step.
const PIECE: usize = 256 * 1024;

/// One upload that needs root.
#[derive(Debug, Clone)]
pub(crate) struct RootUpload {
    pub(crate) from: PathBuf,
    pub(crate) to: RemotePath,
    pub(crate) replace: Replace,
    pub(crate) keep: Option<Keep>,
}

/// Sends the file of `upload`. An interrupted one leaves nothing behind on the server.
pub(crate) async fn write(
    connection: Arc<Connection>,
    upload: RootUpload,
    word: Arc<RootWord>,
    control: &Control,
) -> Result<Receipt, RemoteError> {
    let (mut file, source) = transfer::open_source(&upload.from).await?;
    // The name of the temporary file, which nothing else uses.
    let words = vec![upload.to.as_str().to_owned(), transfer::part_name()];
    let mut script = control
        .guard(talk::enter(connection, WRITE, words, word))
        .await??;
    let found = state(&mut script).await?;
    if !upload.replace.allows(found) {
        return Err(RemoteError::Changed(found));
    }
    let unkept = match (&upload.keep, found) {
        (Some(keep), Some(old)) => {
            let kept = keep_old(&mut script, keep, &upload.to, old);
            control.guard(kept).await??
        }
        _ => None,
    };
    script.send(order(found, source).into_bytes()).await?;
    control.start(0, source.size);
    control
        .guard(send(&mut script, &mut file, control))
        .await??;
    script.close();
    let server = outcome(&mut script).await?;
    Ok(Receipt {
        local: source,
        server,
        unkept,
    })
}

/// The next thing the script says is at the target.
async fn state(script: &mut Rooted) -> Result<Option<Stamp>, RemoteError> {
    match script.line().await {
        Some(line) => seen(&line),
        None => Err(script.failure(failed).await),
    }
}

/// Saves the old file on this PC before anything is written.
async fn keep_old(
    script: &mut Rooted,
    keep: &Keep,
    path: &RemotePath,
    old: Stamp,
) -> Result<Option<Unkept>, RemoteError> {
    let draft = match keep.draft(old.size)? {
        Ok(draft) => draft,
        Err(unkept) => return Ok(Some(unkept)),
    };
    script
        .send(format!("keep {}\n", old.size).into_bytes())
        .await?;
    let mut file = File::create(draft.path())
        .await
        .map_err(transfer::no_room)?;
    let mut left = old.size;
    while left > 0 {
        let Some(piece) = script.piece(left).await else {
            return Err(script.failure(failed).await);
        };
        file.write_all(&piece).await.map_err(transfer::no_room)?;
        left -= piece.len() as u64;
    }
    file.flush().await.map_err(transfer::no_room)?;
    drop(file);
    // What has changed while it was read is no version of anything.
    let now = state(script).await?;
    if now != Some(old) {
        return Err(RemoteError::Changed(now));
    }
    keep.store(draft, path, old.modified).await?;
    Ok(None)
}

/// The line that asks the script to write: how much, its time and what it may replace.
fn order(found: Option<Stamp>, source: Stamp) -> String {
    let time = source
        .modified
        .map_or_else(|| "-".to_owned(), |time| time.to_string());
    let was = found.map_or_else(
        || "n".to_owned(),
        |old| format!("f {} {}", old.size, old.modified.unwrap_or_default()),
    );
    format!("put {} {time} {was}\n", source.size)
}

async fn send(script: &mut Rooted, file: &mut File, control: &Control) -> Result<(), RemoteError> {
    loop {
        let mut piece = vec![0; PIECE];
        let filled = file.read(&mut piece).await.map_err(RemoteError::local)?;
        if filled == 0 {
            return Ok(());
        }
        piece.truncate(filled);
        script.send(piece).await?;
        control.advance(filled);
    }
}

/// What the script says once it has tried: the file as it is now, or why not.
async fn outcome(script: &mut Rooted) -> Result<Stamp, RemoteError> {
    let Some(line) = script.line().await else {
        return Err(script.failure(failed).await);
    };
    match line.split_once(' ') {
        Some(("done", state)) => seen(state)?.ok_or(RemoteError::NotFound),
        Some(("changed", state)) => Err(RemoteError::Changed(seen(state)?)),
        _ => Err(unclear(&line)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_order_names_size_time_and_what_may_be_replaced() {
        let stamp = |size, modified| Stamp { size, modified };

        assert_eq!(
            order(Some(stamp(3, Some(7))), stamp(10, Some(9))),
            "put 10 9 f 3 7\n"
        );
        assert_eq!(order(None, stamp(0, None)), "put 0 - n\n");
    }
}
