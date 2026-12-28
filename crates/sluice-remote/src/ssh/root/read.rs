//! Fetching a file that only root may read.

use std::{path::Path, sync::Arc};

use sluice_core::RemotePath;
use tokio::{fs::File, io::AsyncWriteExt as _};

use super::{RootWord, seen, talk};
use crate::{Control, Receipt, RemoteError, ssh::Connection, transfer};

/// Says what is at its second word, and for a file writes its content, so many bytes as it
/// had then.
const READ: &str = r#"echo "$1"; echo "$1" >&2; LC_ALL=C; export LC_ALL; [ -f "$2" ] || { if [ -e "$2" ]; then echo o; else echo n; fi; exit 0; }; s=$(stat -L -c "%s %Y" -- "$2") || exit 3; echo "f $s"; head -c "${s% *}" -- "$2""#;

/// Copies the file `from` to `to` on this PC, as `sudo` reads it.
pub(crate) async fn read(
    connection: Arc<Connection>,
    from: &RemotePath,
    to: &Path,
    word: Arc<RootWord>,
    control: &Control,
) -> Result<Receipt, RemoteError> {
    let words = vec![from.as_str().to_owned()];
    let mut script = control
        .guard(talk::enter(connection, READ, words, word))
        .await??;
    script.close();
    let Some(line) = script.line().await else {
        return Err(script.failure(failed).await);
    };
    let source = seen(&line)?.ok_or(RemoteError::NotFound)?;
    let (target, written) = transfer::part_beside(to).await?;
    let fetched = async {
        let mut file = File::create(&written).await.map_err(RemoteError::local)?;
        control.start(0, source.size);
        while let Some(piece) = control.guard(script.piece(u64::MAX)).await? {
            file.write_all(&piece).await.map_err(RemoteError::local)?;
            control.advance(piece.len());
        }
        file.flush().await.map_err(RemoteError::local)?;
        drop(file);
        transfer::put_in_place(&written, &target, source).await
    };
    let receipt = fetched.await;
    if receipt.is_err() {
        transfer::remove_part(&written).await;
    }
    receipt
}

fn failed(_: u32, said: &str) -> RemoteError {
    RemoteError::Protocol(said.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn login_shells_read_the_script_as_it_is() {
        assert!(!READ.contains(['\'', '\\', '!', '\n']), "{READ}");
    }
}
