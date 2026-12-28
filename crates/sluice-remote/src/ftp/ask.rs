//! The single questions an FTP server is asked, and what it can answer.

use sluice_core::RemotePath;
use suppaftp::{FtpError, FtpResult};

use super::{
    line::{Ftp, Turn, answer, explain},
    listing::seconds,
};
use crate::{
    RemoteError,
    wire::{Node, NodeKind},
};

/// What the server can do beyond the basics.
pub(super) struct Abilities {
    /// Exact listings and details.
    pub(super) mlsd: bool,
    /// Setting file times.
    pub(super) mfmt: bool,
}

impl Abilities {
    /// Asks the server; one that does not answer has only the basics.
    pub(super) async fn ask(ftp: &mut Ftp) -> Result<Self, RemoteError> {
        let features = match answer(ftp.feat()).await {
            Ok(features) => features,
            Err(FtpError::UnexpectedResponse(_)) => std::collections::HashMap::new(),
            Err(error) => return Err(explain(error)),
        };
        let has = |name: &str| features.keys().any(|key| key.eq_ignore_ascii_case(name));
        if has("UTF8") {
            // Names are read as UTF-8 either way; a server that refuses keeps its own.
            if let Err(error) = answer(ftp.opts("UTF8", Some("ON"))).await {
                tracing::debug!(%error, "UTF-8 was not switched on");
            }
        }
        Ok(Self {
            mlsd: has("MLST"),
            mfmt: has("MFMT"),
        })
    }
}

pub(super) fn folder_node() -> Node {
    Node {
        kind: NodeKind::Folder,
        size: 0,
        modified: None,
        permissions: None,
        owner: None,
    }
}

/// `None` for what the server refuses to say, which mostly means that nothing is there.
pub(super) fn refusal_is_nothing<T>(result: FtpResult<T>) -> FtpResult<Option<T>> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(FtpError::UnexpectedResponse(reply)) if reply.status.code() != 421 => Ok(None),
        Err(error) => Err(error),
    }
}

/// The time of a file to the second, if the server tells it.
pub(super) async fn exact_time(ftp: &mut Turn<'_>, path: &RemotePath) -> FtpResult<Option<i64>> {
    let told = refusal_is_nothing(answer(ftp.mdtm(path.as_str())).await)?;
    Ok(told.and_then(seconds))
}

/// Where the server says `above` and `folder` really are, asked by going into them.
pub(super) async fn places(
    ftp: &mut Turn<'_>,
    above: &RemotePath,
    folder: &RemotePath,
) -> FtpResult<(String, String)> {
    answer(ftp.cwd(above.as_str())).await?;
    let above = answer(ftp.pwd()).await?;
    answer(ftp.cwd(folder.as_str())).await?;
    Ok((above, answer(ftp.pwd()).await?))
}

/// Lines of `LIST`, with the hidden files where the server takes `-a`. The folder is entered
/// first, because servers read patterns into the argument of `LIST`.
pub(super) async fn long_list(ftp: &mut Turn<'_>, folder: &RemotePath) -> FtpResult<Vec<String>> {
    answer(ftp.cwd(folder.as_str())).await?;
    match answer(ftp.list(Some("-a"))).await {
        Err(FtpError::UnexpectedResponse(_)) => answer(ftp.list(None)).await,
        listed => listed,
    }
}

/// Asks for a path one question at a time.
pub(super) async fn ask_about(ftp: &mut Turn<'_>, path: &RemotePath) -> FtpResult<Option<Node>> {
    if let Some(size) = refusal_is_nothing(answer(ftp.size(path.as_str())).await)? {
        return Ok(Some(Node {
            kind: NodeKind::File,
            size: size as u64,
            modified: exact_time(ftp, path).await?,
            permissions: None,
            owner: None,
        }));
    }
    let entered = refusal_is_nothing(answer(ftp.cwd(path.as_str())).await)?;
    Ok(entered.map(|()| folder_node()))
}
