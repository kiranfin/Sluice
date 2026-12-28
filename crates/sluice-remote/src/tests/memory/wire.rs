//! What a connection to the server in memory can do.

use std::sync::MutexGuard;

use sluice_core::{Entry, EntryKind, RemotePath};

use super::{Item, Memory, State, item, stream::Stream};
use crate::{
    RemoteError,
    ops::lies_directly_below,
    wire::{Node, NodeKind, Reader, Wire, Writer},
};

/// One connection to the server in memory.
pub(in crate::tests) struct MemoryWire {
    pub(super) server: Memory,
    pub(super) generation: usize,
}

fn parent(path: &str) -> String {
    RemotePath::parse(path)
        .parent()
        .map_or_else(|| "/".into(), |up| up.as_str().to_owned())
}

fn view(item: &Item) -> Node {
    Node {
        size: item.data.len() as u64,
        ..item.node
    }
}

impl MemoryWire {
    fn state(&self) -> Result<MutexGuard<'_, State>, RemoteError> {
        let state = self.server.state();
        if state.generation == self.generation {
            Ok(state)
        } else {
            Err(RemoteError::Disconnected)
        }
    }

    /// Follows links.
    fn real(state: &State, path: &str) -> String {
        let path = Self::through(state, path);
        match state.items.get(&path).and_then(|i| i.points_to.clone()) {
            Some(to) => Self::real(state, &to),
            None => path,
        }
    }

    /// Follows the links among the folders above, but not a link at `path` itself.
    fn through(state: &State, path: &str) -> String {
        let path = RemotePath::parse(path);
        let Some(above) = path.parent() else {
            return path.as_str().to_owned();
        };
        let above = Self::real(state, above.as_str());
        format!("{}/{}", above.trim_end_matches('/'), path.name())
    }

    fn open_folder(state: &State, path: &str) -> Result<(), RemoteError> {
        let folder = parent(path);
        if state.closed.contains(&folder) {
            return Err(RemoteError::PermissionDenied);
        }
        if state.items.contains_key(&folder) {
            Ok(())
        } else {
            Err(RemoteError::NotFound)
        }
    }

    fn move_item(&self, from: &str, to: &str) -> Result<(), RemoteError> {
        let mut state = self.state()?;
        Self::open_folder(&state, to)?;
        let item = state.items.remove(from).ok_or(RemoteError::NotFound)?;
        state.items.insert(to.into(), item);
        match state.drop_after_renames {
            Some(1) => {
                state.drop_after_renames = None;
                state.drop_connections();
                Err(RemoteError::Disconnected)
            }
            left => {
                state.drop_after_renames = left.map(|left| left - 1);
                Ok(())
            }
        }
    }
}

#[expect(clippy::unused_async_trait_impl, reason = "the fake answers at once")]
impl Wire for MemoryWire {
    fn is_alive(&self) -> bool {
        self.state().is_ok()
    }

    fn rewind(&self) -> u64 {
        8 * 1024 * 1024
    }

    async fn home(&self) -> Result<RemotePath, RemoteError> {
        Ok(RemotePath::root())
    }

    async fn list(&self, folder: &RemotePath) -> Result<Vec<Entry>, RemoteError> {
        let state = self.state()?;
        let path = Self::real(&state, folder.as_str());
        if state.locked.contains(&path) {
            return Err(RemoteError::PermissionDenied);
        }
        if !state.items.contains_key(&path) {
            return Err(RemoteError::NotFound);
        }
        let inside = state
            .items
            .iter()
            .filter(|(child, _)| child.as_str() != "/" && parent(child) == path);
        Ok(inside
            .map(|(child, item)| {
                let target = &state.items[&Self::real(&state, child)];
                let name = RemotePath::parse(child).name().to_owned();
                Entry {
                    kind: if target.node.kind == NodeKind::Folder {
                        EntryKind::Folder
                    } else {
                        EntryKind::File
                    },
                    size: target.data.len() as u64,
                    modified: target.node.modified,
                    hidden: name.starts_with('.'),
                    link: item.node.kind == NodeKind::Link && !state.hides_links,
                    permissions: target.node.permissions,
                    name,
                }
            })
            .collect())
    }

    async fn peek(&self, path: &RemotePath) -> Result<Option<Node>, RemoteError> {
        let state = self.state()?;
        let seen = if state.hides_links {
            Self::real(&state, path.as_str())
        } else {
            Self::through(&state, path.as_str())
        };
        Ok(state.items.get(&seen).map(view))
    }

    async fn stat(&self, path: &RemotePath) -> Result<Option<Node>, RemoteError> {
        let state = self.state()?;
        let real = Self::real(&state, path.as_str());
        Ok(state.items.get(&real).map(view))
    }

    async fn resolve(&self, path: &RemotePath) -> Result<RemotePath, RemoteError> {
        let state = self.state()?;
        Ok(RemotePath::parse(&Self::real(&state, path.as_str())))
    }

    async fn is_linked_folder(&self, folder: &RemotePath) -> Result<bool, RemoteError> {
        let Some(above) = folder.parent() else {
            return Ok(false);
        };
        let state = self.state()?;
        let above = Self::real(&state, above.as_str());
        let real = Self::real(&state, folder.as_str());
        Ok(state.hides_links && !lies_directly_below(&real, &above, folder.name()))
    }

    async fn make_folder(&self, folder: &RemotePath) -> Result<(), RemoteError> {
        let mut state = self.state()?;
        Self::open_folder(&state, folder.as_str())?;
        if state.items.contains_key(folder.as_str()) {
            return Err(RemoteError::Protocol("exists".into()));
        }
        state
            .items
            .insert(folder.as_str().into(), item(NodeKind::Folder, &[]));
        Ok(())
    }

    async fn remove_file(&self, path: &RemotePath) -> Result<(), RemoteError> {
        let mut state = self.state()?;
        let path = Self::through(&state, path.as_str());
        let removed = state.items.remove(&path);
        removed.map(drop).ok_or(RemoteError::NotFound)
    }

    async fn remove_folder(&self, folder: &RemotePath) -> Result<(), RemoteError> {
        let mut state = self.state()?;
        let full = state
            .items
            .keys()
            .any(|child| child.as_str() != "/" && parent(child) == folder.as_str());
        if full {
            return Err(RemoteError::Protocol("not empty".into()));
        }
        let removed = state.items.remove(folder.as_str());
        removed.map(drop).ok_or(RemoteError::NotFound)
    }

    async fn rename(&self, from: &RemotePath, to: &RemotePath) -> Result<(), RemoteError> {
        if self.state()?.items.contains_key(to.as_str()) {
            return Err(RemoteError::Protocol("exists".into()));
        }
        self.move_item(from.as_str(), to.as_str())
    }

    async fn replace(&self, from: &RemotePath, to: &RemotePath) -> Result<bool, RemoteError> {
        if !self.state()?.can_replace {
            return Ok(false);
        }
        self.move_item(from.as_str(), to.as_str())?;
        Ok(true)
    }

    async fn set_owner(&self, path: &RemotePath, owner: (u32, u32)) -> Result<(), RemoteError> {
        let mut state = self.state()?;
        if state.refuses_attributes {
            return Err(RemoteError::PermissionDenied);
        }
        let item = state.items.get_mut(path.as_str());
        item.ok_or(RemoteError::NotFound)?.node.owner = Some(owner);
        Ok(())
    }

    async fn set_attributes(
        &self,
        path: &RemotePath,
        modified: Option<i64>,
        permissions: Option<u32>,
    ) -> Result<(), RemoteError> {
        let mut state = self.state()?;
        if state.refuses_attributes {
            return Err(RemoteError::PermissionDenied);
        }
        if permissions.is_some() && state.no_chmod {
            return Err(RemoteError::ChmodUnsupported);
        }
        if permissions.is_some() && state.foreign.contains(path.as_str()) {
            return Err(RemoteError::PermissionDenied);
        }
        // As real servers do, this changes what a link points to.
        let real = Self::real(&state, path.as_str());
        let (keeps_times, drops_bits) = (state.keeps_times, state.drops_bits);
        let item = state.items.get_mut(&real).ok_or(RemoteError::NotFound)?;
        if keeps_times && modified.is_some() {
            item.node.modified = modified;
        }
        if let Some(mode) = permissions {
            item.node.permissions = Some(mode & !drops_bits);
            state.chmodded.push(path.as_str().to_owned());
        }
        Ok(())
    }

    async fn reader(&self, path: &RemotePath, offset: u64) -> Result<Reader, RemoteError> {
        let state = self.state()?;
        let real = Self::real(&state, path.as_str());
        if state.secret.contains(&real) {
            return Err(RemoteError::PermissionDenied);
        }
        let data = &state.items.get(&real).ok_or(RemoteError::NotFound)?.data;
        let from = usize::try_from(offset).unwrap().min(data.len());
        Ok(Box::new(Stream {
            server: self.server.clone(),
            generation: self.generation,
            path: real.clone(),
            position: from,
        }))
    }

    async fn may_write(&self, path: &RemotePath) -> Result<bool, RemoteError> {
        let state = self.state()?;
        let there = state.items.get(&Self::real(&state, path.as_str()));
        let mode = there.and_then(|item| item.node.permissions);
        Ok(mode.is_none_or(|mode| mode & 0o200 != 0))
    }

    async fn writer(&self, path: &RemotePath, offset: u64) -> Result<Writer, RemoteError> {
        let mut state = self.state()?;
        if offset > 0 && !state.continues_uploads {
            return Err(RemoteError::Protocol("restart not permitted".into()));
        }
        let real = Self::real(&state, path.as_str());
        if let Some(there) = state.items.get(&real) {
            if there.node.permissions.is_some_and(|mode| mode & 0o200 == 0) {
                return Err(RemoteError::PermissionDenied);
            }
        } else {
            Self::open_folder(&state, &real)?;
            let mut file = item(NodeKind::File, &[]);
            file.node.permissions = state.new_mode;
            state.items.insert(real.clone(), file);
        }
        if offset == 0
            && let Some(file) = state.items.get_mut(&real)
        {
            file.data.clear();
        }
        Ok(Box::new(Stream {
            server: self.server.clone(),
            generation: self.generation,
            path: real,
            position: usize::try_from(offset).unwrap(),
        }))
    }
}
