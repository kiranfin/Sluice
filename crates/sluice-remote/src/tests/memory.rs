//! A server that lives in memory and fails on request.

mod stream;
mod wire;

use std::{
    collections::{BTreeMap, HashSet},
    sync::{Arc, Mutex, MutexGuard},
};

use sluice_core::{RemotePath, TerminalSize};
use wire::MemoryWire;

use crate::{
    Control, Execution, RemoteError, Shell,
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
    /// Folders that cannot be listed.
    pub(super) locked: HashSet<String>,
    /// Files that cannot be read.
    pub(super) secret: HashSet<String>,
    pub(super) can_replace: bool,
    /// Links look like what they lead to, as on Pure-FTPd with `-b`.
    pub(super) hides_links: bool,
    pub(super) keeps_times: bool,
    pub(super) continues_uploads: bool,
    /// The connection drops once after this many more bytes.
    pub(super) cut_after: Option<usize>,
    /// The user cancels after this many more bytes.
    pub(super) cancel_after: Option<(usize, Arc<Control>)>,
    pub(super) unreachable: bool,
    /// The connection drops right after this many more renames; the last one still happens.
    pub(super) drop_after_renames: Option<usize>,
    /// How many logins fail after a dropped connection.
    pub(super) away_after_drop: usize,
    away: usize,
    /// Owners and rights cannot be changed.
    pub(super) refuses_attributes: bool,
    /// Entries of another user, whose rights cannot be changed.
    pub(super) foreign: HashSet<String>,
    /// The server does not know how to change rights.
    pub(super) no_chmod: bool,
    /// Bits the server silently leaves off.
    pub(super) drops_bits: u32,
    /// Whose rights were changed, in order.
    pub(super) chmodded: Vec<String>,
    /// The rights new files come with; `None` if the server does not tell.
    pub(super) new_mode: Option<u32>,
    /// Every mode a file had while content was written into it.
    pub(super) written_under: Vec<Option<u32>>,
    /// Bytes that travelled, in either direction.
    pub(super) moved: usize,
    pub(super) dials: usize,
    /// How many further sessions the server accepts, if it limits them.
    pub(super) sessions: Option<usize>,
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
            owner: None,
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
            locked: HashSet::new(),
            secret: HashSet::new(),
            can_replace: true,
            hides_links: false,
            keeps_times: true,
            continues_uploads: true,
            cut_after: None,
            cancel_after: None,
            unreachable: false,
            drop_after_renames: None,
            away_after_drop: 0,
            away: 0,
            refuses_attributes: false,
            foreign: HashSet::new(),
            no_chmod: false,
            drops_bits: 0,
            chmodded: Vec::new(),
            new_mode: Some(0o644),
            written_under: Vec::new(),
            moved: 0,
            dials: 0,
            sessions: None,
            generation: 0,
        };
        Self(Arc::new(Mutex::new(state)))
    }

    /// Gives a file the rights and the owner a test wants it to have.
    pub(super) fn rights(&self, path: &str, mode: u32, owner: Option<(u32, u32)>) {
        let mut state = self.state();
        let node = &mut state.items.get_mut(path).unwrap().node;
        (node.permissions, node.owner) = (Some(mode), owner);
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

impl State {
    /// Loses every connection there is.
    pub(super) fn drop_connections(&mut self) {
        self.generation += 1;
        self.away = self.away_after_drop;
    }
}

pub(super) struct MemoryDialer {
    server: Memory,
    account: &'static str,
    /// Set for a login that only the user can renew: the connections there had been
    /// dropped when it was made.
    shared: Option<usize>,
}

impl MemoryDialer {
    /// Logs in again by itself whenever a connection is needed.
    pub(super) fn own(server: &Memory) -> Self {
        Self {
            server: server.clone(),
            account: "deploy",
            shared: None,
        }
    }

    /// A login to `account` that the user was asked about.
    pub(super) fn shared(server: &Memory, account: &'static str) -> Self {
        Self {
            server: server.clone(),
            account,
            shared: Some(server.state().generation),
        }
    }
}

/// How long a session that the server accepts takes to open; a refusal is faster.
const OPENING_STEPS: usize = 8;

impl Dialer for MemoryDialer {
    type Wire = MemoryWire;

    fn is_lost(&self) -> bool {
        let generation = self.server.state().generation;
        self.shared.is_some_and(|made| made != generation)
    }

    fn same_account(&self, other: &Self) -> bool {
        self.account == other.account
    }

    async fn dial(&self) -> Result<MemoryWire, RemoteError> {
        if self.is_lost() {
            return Err(RemoteError::Disconnected);
        }
        let unreachable = {
            let mut state = self.server.state();
            state.dials += 1;
            let away = state.away > 0;
            state.away = state.away.saturating_sub(1);
            away || state.unreachable
        };
        if unreachable {
            return Err(RemoteError::Unreachable("off".into()));
        }
        let limited = {
            let mut state = self.server.state();
            if state.sessions == Some(0) {
                return Err(RemoteError::NoChannel);
            }
            state.sessions = state.sessions.map(|left| left - 1);
            state.sessions.is_some()
        };
        for _ in 0..if limited { OPENING_STEPS } else { 0 } {
            tokio::task::yield_now().await;
        }
        Ok(self.server.wire())
    }

    #[expect(clippy::unused_async_trait_impl, reason = "the fake answers at once")]
    async fn shell(&self, _: TerminalSize, _: Option<RemotePath>) -> Result<Shell, RemoteError> {
        Err(RemoteError::NoShell)
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "the trait asks for a future"
    )]
    async fn execute(&self, _: String, _: Option<RemotePath>) -> Result<Execution, RemoteError> {
        Err(RemoteError::NoShell)
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "the trait asks for a future"
    )]
    async fn follow(&self, _: RemotePath) -> Result<Execution, RemoteError> {
        Err(RemoteError::NoShell)
    }
}
