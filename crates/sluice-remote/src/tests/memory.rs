//! A server that lives in memory and fails on request.

mod stream;
mod wire;

use std::{
    collections::{BTreeMap, HashSet},
    sync::{Arc, Mutex, MutexGuard},
};

use sluice_core::TerminalSize;
use wire::MemoryWire;

use crate::{
    Control, RemoteError, Shell,
    wire::{Dialer, Node, NodeKind},
};

#[derive(Debug, Clone)]
pub(super) struct Item {
    pub(super) node: Node,
    pub(super) data: Vec<u8>,
    /// Where a link points.
    pub(super) points_to: Option<String>,
}

/// Everything the server holds, and what goes wrong on it.
#[allow(
    clippy::struct_excessive_bools,
    reason = "independent faults of the fake server"
)]
pub(super) struct State {
    pub(super) items: BTreeMap<String, Item>,
    /// Folders that take no new files.
    pub(super) closed: HashSet<String>,
    pub(super) can_replace: bool,
    pub(super) keeps_times: bool,
    pub(super) continues_uploads: bool,
    /// The connection drops once after this many more bytes.
    pub(super) cut_after: Option<usize>,
    /// The user cancels after this many more bytes.
    pub(super) cancel_after: Option<(usize, Arc<Control>)>,
    pub(super) unreachable: bool,
    /// Bytes that travelled, in either direction.
    pub(super) moved: usize,
    pub(super) dials: usize,
    generation: usize,
}

#[derive(Clone)]
pub(super) struct Memory(pub(super) Arc<Mutex<State>>);

fn item(kind: NodeKind, data: &[u8]) -> Item {
    Item {
        node: Node {
            kind,
            size: 0,
            modified: Some(1_000),
            permissions: Some(0o644),
        },
        data: data.to_vec(),
        points_to: None,
    }
}

impl Memory {
    /// A server with only the top folder.
    pub(super) fn new() -> Self {
        let state = State {
            items: BTreeMap::from([("/".into(), item(NodeKind::Folder, &[]))]),
            closed: HashSet::new(),
            can_replace: true,
            keeps_times: true,
            continues_uploads: true,
            cut_after: None,
            cancel_after: None,
            unreachable: false,
            moved: 0,
            dials: 0,
            generation: 0,
        };
        Self(Arc::new(Mutex::new(state)))
    }

    pub(super) fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap()
    }

    pub(super) fn folder(&self, path: &str) {
        let folder = item(NodeKind::Folder, &[]);
        self.state().items.insert(path.into(), folder);
    }

    pub(super) fn file(&self, path: &str, data: &[u8]) {
        let file = item(NodeKind::File, data);
        self.state().items.insert(path.into(), file);
    }

    pub(super) fn link(&self, path: &str, to: &str) {
        let mut link = item(NodeKind::Link, &[]);
        link.points_to = Some(to.into());
        self.state().items.insert(path.into(), link);
    }

    pub(super) fn data(&self, path: &str) -> Option<Vec<u8>> {
        self.state().items.get(path).map(|item| item.data.clone())
    }

    pub(super) fn paths(&self) -> Vec<String> {
        self.state().items.keys().cloned().collect()
    }

    pub(super) fn wire(&self) -> MemoryWire {
        MemoryWire {
            server: self.clone(),
            generation: self.state().generation,
        }
    }
}

pub(super) struct MemoryDialer(pub(super) Memory);

#[expect(clippy::unused_async_trait_impl, reason = "the fake answers at once")]
impl Dialer for MemoryDialer {
    type Wire = MemoryWire;

    async fn dial(&self) -> Result<MemoryWire, RemoteError> {
        let unreachable = {
            let mut state = self.0.state();
            state.dials += 1;
            state.unreachable
        };
        if unreachable {
            return Err(RemoteError::Unreachable("off".into()));
        }
        Ok(self.0.wire())
    }

    async fn shell(&self, _: TerminalSize) -> Result<Shell, RemoteError> {
        Err(RemoteError::NoShell)
    }
}
