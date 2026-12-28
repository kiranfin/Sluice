//! What one FTP connection can do.
//!
//! FTP has no exact question about one path, so `MLST` and `MLSD` are used where the server
//! knows them. Elsewhere the text of `LIST` tells names, kinds and links, and `SIZE` and
//! `MDTM` tell the rest.

use std::sync::Arc;

use sluice_core::{Entry, EntryKind, RemotePath};
use suppaftp::{FtpError, FtpResult, Status};

use super::{
    ask::{Abilities, ask_about, exact_time, folder_node, long_list, places, refusal_is_nothing},
    line::{Line, answer},
    listing::{Item, format_time, parse_list, parse_mlsd},
    stream::Transfer,
};
use crate::{
    RemoteError,
    ops::lies_directly_below,
    wire::{Node, NodeKind, Reader, Wire, Writer},
};

/// A logged in control connection.
pub(crate) struct FtpWire {
    line: Arc<Line>,
    abilities: Abilities,
    home: RemotePath,
}

impl FtpWire {
    pub(super) fn new(line: Arc<Line>, abilities: Abilities, home: RemotePath) -> Self {
        Self {
            line,
            abilities,
            home,
        }
    }

    /// The listing of a folder, without asking for exact times.
    async fn items(&self, folder: &RemotePath) -> Result<Vec<Item>, RemoteError> {
        let mut ftp = self.line.turn().await?;
        let (lines, parse): (_, fn(&str) -> Option<Item>) = if self.abilities.mlsd {
            let lines = answer(ftp.mlsd(Some(folder.as_str()))).await;
            (lines, parse_mlsd)
        } else {
            (long_list(&mut ftp, folder).await, parse_list)
        };
        let lines = ftp.done(lines)?;
        let items = lines.iter().filter_map(|line| parse(line));
        Ok(items.filter(|item| !item.dots).collect())
    }

    /// The line of `path` in the listing of its folder.
    async fn item(&self, path: &RemotePath) -> Result<Option<Item>, RemoteError> {
        let Some(folder) = path.parent() else {
            return Ok(None);
        };
        match self.items(&folder).await {
            Ok(items) => Ok(items.into_iter().find(|item| item.name == path.name())),
            Err(RemoteError::NotFound) => Ok(None),
            Err(error) => Err(error),
        }
    }

    /// What a path leads to, links followed by the server.
    async fn follow(&self, path: &RemotePath) -> Result<Option<Node>, RemoteError> {
        let mut ftp = self.line.turn().await?;
        let node = ask_about(&mut ftp, path).await;
        ftp.done(node)
    }

    /// The exact time of a listed file, where the listing's own is rough.
    async fn exact(&self, path: &RemotePath, mut node: Node) -> Result<Node, RemoteError> {
        if !self.abilities.mlsd && node.kind == NodeKind::File {
            let mut ftp = self.line.turn().await?;
            let time = exact_time(&mut ftp, path).await;
            node.modified = ftp.done(time)?.or(node.modified);
        }
        Ok(node)
    }

    async fn entry(&self, path: &RemotePath, item: Item) -> Result<Entry, RemoteError> {
        let link = item.node.kind == NodeKind::Link;
        let node = if link {
            // A broken link stays a file.
            self.follow(path).await?.unwrap_or(item.node)
        } else {
            self.exact(path, item.node).await?
        };
        Ok(Entry {
            kind: if node.kind == NodeKind::Folder {
                EntryKind::Folder
            } else {
                EntryKind::File
            },
            size: node.size,
            modified: node.modified,
            hidden: item.name.starts_with('.'),
            link,
            permissions: node.permissions,
            name: item.name,
        })
    }

    /// Renames in the way of the server, which may replace `to`.
    async fn move_to(&self, from: &RemotePath, to: &RemotePath) -> Result<(), RemoteError> {
        let mut ftp = self.line.turn().await?;
        let moved = answer(ftp.rename(from.as_str(), to.as_str())).await;
        ftp.done(moved)
    }
}

/// Whether the server does not know the command at all.
fn not_understood<T>(result: &FtpResult<T>) -> bool {
    matches!(result, Err(FtpError::UnexpectedResponse(reply))
        if matches!(reply.status.code(), 500 | 502 | 504))
}

impl Wire for FtpWire {
    fn is_alive(&self) -> bool {
        self.line.is_alive()
    }

    // One data connection writes in order, so what has arrived has no gaps.
    fn rewind(&self) -> u64 {
        0
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "asked once while logging in"
    )]
    async fn home(&self) -> Result<RemotePath, RemoteError> {
        Ok(self.home.clone())
    }

    async fn list(&self, folder: &RemotePath) -> Result<Vec<Entry>, RemoteError> {
        let mut entries = Vec::new();
        for item in self.items(folder).await? {
            // A name that would lead out of the folder is not shown at all.
            if let Some(path) = folder.join(&item.name) {
                entries.push(self.entry(&path, item).await?);
            }
        }
        Ok(entries)
    }

    async fn peek(&self, path: &RemotePath) -> Result<Option<Node>, RemoteError> {
        if path.parent().is_none() {
            return Ok(Some(folder_node()));
        }
        // Taken from the listing of the folder: only that is sure not to follow a link.
        match self.item(path).await? {
            Some(item) => self.exact(path, item.node).await.map(Some),
            None => Ok(None),
        }
    }

    async fn stat(&self, path: &RemotePath) -> Result<Option<Node>, RemoteError> {
        if path.parent().is_none() {
            return Ok(Some(folder_node()));
        }
        if !self.abilities.mlsd {
            return self.follow(path).await;
        }
        let mut ftp = self.line.turn().await?;
        let facts = refusal_is_nothing(answer(ftp.mlst(Some(path.as_str()))).await);
        let node = ftp.done(facts)?.and_then(|facts| parse_mlsd(&facts));
        match node {
            Some(item) if item.node.kind == NodeKind::Link => self.follow(path).await,
            node => Ok(node.map(|item| item.node)),
        }
    }

    async fn is_linked_folder(&self, folder: &RemotePath) -> Result<bool, RemoteError> {
        let Some(above) = folder.parent() else {
            return Ok(false);
        };
        let mut ftp = self.line.turn().await?;
        let places = places(&mut ftp, &above, folder).await;
        let (above, real) = ftp.done(places)?;
        Ok(!lies_directly_below(&real, &above, folder.name()))
    }

    async fn resolve(&self, path: &RemotePath) -> Result<RemotePath, RemoteError> {
        let target = self.item(path).await?.and_then(|item| item.target);
        let (Some(target), Some(folder)) = (target, path.parent()) else {
            return Err(RemoteError::LinkUnfollowed);
        };
        let real = if target.starts_with('/') {
            RemotePath::parse(&target)
        } else {
            RemotePath::parse(&format!("{}/{target}", folder.as_str()))
        };
        // The server may see other paths than it shows, so both have to lead to the same.
        let same = |node: Option<Node>| node.map(|node| (node.kind, node.size, node.modified));
        if same(self.follow(&real).await?) == same(self.follow(path).await?) {
            Ok(real)
        } else {
            Err(RemoteError::LinkUnfollowed)
        }
    }

    async fn make_folder(&self, folder: &RemotePath) -> Result<(), RemoteError> {
        let mut ftp = self.line.turn().await?;
        let made = answer(ftp.mkdir(folder.as_str())).await;
        ftp.done(made)
    }

    async fn remove_file(&self, path: &RemotePath) -> Result<(), RemoteError> {
        let mut ftp = self.line.turn().await?;
        let removed = answer(ftp.rm(path.as_str())).await;
        ftp.done(removed)
    }

    async fn remove_folder(&self, folder: &RemotePath) -> Result<(), RemoteError> {
        let above = folder.parent().unwrap_or_else(RemotePath::root);
        let mut ftp = self.line.turn().await?;
        // Some servers keep a folder they are in.
        let removed = async {
            answer(ftp.cwd(above.as_str())).await?;
            answer(ftp.rmdir(folder.as_str())).await
        }
        .await;
        ftp.done(removed)
    }

    async fn rename(&self, from: &RemotePath, to: &RemotePath) -> Result<(), RemoteError> {
        // Most servers would replace what is there.
        if self.stat(to).await?.is_some() {
            return Err(RemoteError::AlreadyExists);
        }
        self.move_to(from, to).await
    }

    async fn replace(&self, from: &RemotePath, to: &RemotePath) -> Result<bool, RemoteError> {
        match self.move_to(from, to).await {
            Ok(()) => Ok(true),
            Err(error @ RemoteError::Disconnected) => Err(error),
            Err(_) => Ok(false),
        }
    }

    async fn set_attributes(
        &self,
        path: &RemotePath,
        modified: Option<i64>,
        permissions: Option<u32>,
    ) -> Result<(), RemoteError> {
        let mode = match permissions {
            Some(mode) => {
                let mut ftp = self.line.turn().await?;
                let command = format!("CHMOD {mode:o} {}", path.as_str());
                let set = answer(ftp.site(command)).await;
                let unknown = not_understood(&set);
                let set = ftp.done(set).map(drop);
                if unknown {
                    Err(RemoteError::ChmodUnsupported)
                } else {
                    set
                }
            }
            None => Ok(()),
        };
        if let Some(time) = modified.and_then(format_time) {
            // Without `MFMT` some servers take the time as a first argument of `MDTM`.
            let verb = if self.abilities.mfmt { "MFMT" } else { "MDTM" };
            let command = format!("{verb} {time} {}", path.as_str());
            let mut ftp = self.line.turn().await?;
            let set = answer(ftp.custom_command(command, &[Status::File])).await;
            ftp.done(set)?;
        }
        mode
    }

    async fn reader(&self, path: &RemotePath, offset: u64) -> Result<Reader, RemoteError> {
        let offset = usize::try_from(offset).map_err(RemoteError::local)?;
        let mut ftp = self.line.turn().await?;
        let opened = async {
            // Only asked for when needed, so that a server without it still serves whole files.
            if offset > 0 {
                answer(ftp.resume_transfer(offset)).await?;
            }
            answer(ftp.retr_as_stream(path.as_str())).await
        }
        .await;
        let stream = ftp.done(opened)?;
        Ok(Box::new(Transfer::new(stream, Arc::clone(&self.line))))
    }

    async fn writer(&self, path: &RemotePath, offset: u64) -> Result<Writer, RemoteError> {
        let mut ftp = self.line.turn().await?;
        // With no gaps and no rewind, `offset` is where the file ends, so appending resumes.
        let opened = if offset == 0 {
            answer(ftp.put_with_stream(path.as_str())).await
        } else {
            answer(ftp.append_with_stream(path.as_str())).await
        };
        let stream = ftp.done(opened).map_err(|error| match error {
            // A refused upload is a matter of rights, whatever code the server picks.
            RemoteError::NotFound => RemoteError::PermissionDenied,
            other => other,
        })?;
        Ok(Box::new(Transfer::new(stream, Arc::clone(&self.line))))
    }
}
