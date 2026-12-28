//! The queue of all transfers, of every tab together.

mod batch;
mod item;
mod login;
mod run;
mod uploads;

use std::{collections::HashSet, sync::Arc};

use gpui_kit::{Context, Entity, EventEmitter};
use sluice_core::{ServerId, Stamp};
use sluice_remote::{Job, PlannedFile, RemoteFs};

use batch::Batch;
pub use batch::{Ended, Pace};
pub use item::{Outcome, TransferItem};
use item::{Request, Target};
pub use login::LoginWanted;
pub use uploads::UploadEnded;

use super::Catalog;

/// A file has arrived at its target.
pub struct Arrived {
    /// Server it was transferred with.
    pub server: ServerId,
    /// What was copied.
    pub job: Job,
    /// The file on this PC as the copy left or found it.
    pub local: Stamp,
}

/// All transfers since the queue was last idle, plus what failed before.
pub struct Transfers {
    catalog: Entity<Catalog>,
    items: Vec<TransferItem>,
    next_id: u64,
    open: bool,
    /// The user closed the list. New transfers respect that, problems do not.
    dismissed: bool,
    ticking: bool,
    /// What runs now, `None` while nothing does.
    batch: Option<Batch>,
    pace: Pace,
}

impl EventEmitter<Arrived> for Transfers {}
impl EventEmitter<Ended> for Transfers {}

/// Ids only grow, and the list keeps the order in which they were given.
fn find(items: &mut [TransferItem], id: u64) -> Option<&mut TransferItem> {
    let at = items.binary_search_by_key(&id, |item| item.id).ok()?;
    items.get_mut(at)
}

fn needs_attention(item: &TransferItem) -> bool {
    item.outcome.as_ref().is_some_and(Outcome::needs_attention)
}

impl Transfers {
    /// An empty queue, on screen if it was last time.
    #[must_use]
    pub fn new(catalog: Entity<Catalog>, cx: &mut Context<Self>) -> Self {
        let open = catalog.read(cx).settings().layout.bottom_open;
        Self {
            catalog,
            items: Vec::new(),
            next_id: 0,
            open,
            dismissed: false,
            ticking: false,
            batch: None,
            pace: Pace::default(),
        }
    }

    /// Every entry, oldest first.
    #[must_use]
    pub fn items(&self) -> &[TransferItem] {
        &self.items
    }

    /// How fast everything goes and how long it still takes.
    #[must_use]
    pub fn pace(&self) -> Pace {
        self.pace
    }

    /// How many are still waiting or running.
    #[must_use]
    pub fn active(&self) -> usize {
        self.items.iter().filter(|item| item.is_active()).count()
    }

    /// How many of `server` are still waiting or running.
    #[must_use]
    pub fn active_for(&self, server: &ServerId) -> usize {
        let of_server = |item: &&TransferItem| item.is_active() && item.server == *server;
        self.items.iter().filter(of_server).count()
    }

    /// Whether the list of transfers is on screen.
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Shows or hides the lower area with the list, and remembers it for the next start.
    pub fn set_open(&mut self, open: bool, cx: &mut Context<Self>) {
        if open == self.open {
            return;
        }
        self.open = open;
        self.dismissed = !open;
        self.catalog.update(cx, |catalog, cx| {
            catalog.change_settings(|settings| settings.layout.bottom_open = open, cx);
        });
        cx.notify();
    }

    /// Takes out what has ended.
    pub fn clear_finished(&mut self, cx: &mut Context<Self>) {
        self.items
            .retain(|item| item.is_active() || item.direct_reason().is_some());
        cx.notify();
    }

    /// Queues the files of a plan and shows the list.
    pub fn add(
        &mut self,
        server: &ServerId,
        files: &Arc<dyn RemoteFs>,
        planned: Vec<PlannedFile>,
        cx: &mut Context<Self>,
    ) {
        if planned.is_empty() {
            return;
        }
        self.open |= !self.dismissed;
        self.add_quietly(server, files, planned, cx);
    }

    /// Queues files without bringing the list on screen, for uploads nobody clicked for. A
    /// failure still shows it.
    pub fn add_quietly(
        &mut self,
        server: &ServerId,
        files: &Arc<dyn RemoteFs>,
        planned: Vec<PlannedFile>,
        cx: &mut Context<Self>,
    ) {
        if self.active() == 0 {
            self.items.retain(needs_attention);
        }
        let name = self.catalog.read(cx).server(server);
        let name = name.map_or_else(String::new, |server| server.name.clone());
        // Gathered once: a long plan must not walk the growing list for each of its files.
        let mut listed: HashSet<Target> = self.items.iter().map(TransferItem::target).collect();
        for planned in planned {
            let new = listed.insert(Target::of(server, &planned.job));
            let request = Request {
                server: server.clone(),
                server_name: name.clone(),
                files: files.clone(),
                planned,
            };
            self.enqueue(request, !new, cx);
        }
        cx.notify();
    }

    /// `listed` says whether the list may hold its target already.
    fn enqueue(&mut self, request: Request, listed: bool, cx: &mut Context<Self>) {
        if listed {
            let (server, job) = (&request.server, &request.planned.job);
            // Two copies into one target at the same time would only get in each other's way.
            let same = |item: &&mut TransferItem| item.is_active() && item.same_target(server, job);
            if let Some(item) = self.items.iter_mut().find(same) {
                return item.ask_again(request);
            }
            // A new attempt replaces the finished entry for the same target.
            let batch = &mut self.batch;
            self.items.retain(|item| {
                let stays = item.is_active() || !item.same_target(server, job);
                if !stays && let Some(batch) = batch {
                    batch.forget(item.id);
                }
                stays
            });
        }
        self.next_id += 1;
        self.items.push(TransferItem::new(self.next_id, request));
        self.start(self.next_id, cx);
    }

    /// Stops one transfer.
    pub fn cancel(&mut self, id: u64, cx: &mut Context<Self>) {
        if let Some(item) = self.items.iter_mut().find(|item| item.id == id) {
            item.control.cancel();
            item.forget_again();
            if item.direct_reason().is_some() {
                item.outcome = Some(Outcome::Cancelled);
                // The question is answered, so the run must not report it as open.
                if let Some(batch) = &mut self.batch {
                    batch.forget(id);
                }
            }
        }
        cx.notify();
    }

    /// Stops everything that is not done.
    pub fn cancel_all(&mut self, cx: &mut Context<Self>) {
        self.cancel_where(TransferItem::is_active, cx);
    }

    /// Stops what `server` still has under way or is asking about.
    pub fn cancel_for(&mut self, server: &ServerId, cx: &mut Context<Self>) {
        let pending = |item: &TransferItem| item.is_active() || item.direct_reason().is_some();
        self.cancel_where(|item| item.server == *server && pending(item), cx);
    }

    fn cancel_where(&mut self, stop: impl Fn(&TransferItem) -> bool, cx: &mut Context<Self>) {
        let chosen = self.items.iter().filter(|item| stop(item));
        let ids: Vec<u64> = chosen.map(|item| item.id).collect();
        for id in ids {
            self.cancel(id, cx);
        }
    }

    /// Starts a failed or cancelled transfer again.
    pub fn retry(&mut self, id: u64, cx: &mut Context<Self>) {
        if let Some(item) = self.item(id) {
            item.restart();
            self.start(id, cx);
        }
        cx.notify();
    }

    /// Uploads that may only happen by writing into the file itself.
    pub fn awaiting_direct(&self) -> impl Iterator<Item = &TransferItem> {
        let asking = |item: &&TransferItem| item.direct_reason().is_some();
        self.items.iter().filter(asking)
    }

    /// The user's answer for those uploads.
    pub fn answer_direct(&mut self, ids: &[u64], allow: bool, cx: &mut Context<Self>) {
        for &id in ids {
            if !allow {
                self.cancel(id, cx);
            } else if let Some(item) = self.item(id) {
                item.write_directly();
                self.retry(id, cx);
            }
        }
    }

    fn item(&mut self, id: u64) -> Option<&mut TransferItem> {
        find(&mut self.items, id)
    }
}
