//! The queue of all transfers, of every tab together.

mod item;

use std::{sync::Arc, time::Duration};

use gpui_kit::{Context, Entity, EventEmitter};
use sluice_core::ServerId;
use sluice_remote::{Control, Job, PlannedFile, Receipt, RemoteError, RemoteFs};

pub use item::{Outcome, TransferItem};

use super::Catalog;
use crate::strings;

/// How often the progress on screen is brought up to date.
const TICK: Duration = Duration::from_millis(100);

/// A file has arrived at its target.
pub struct Arrived {
    /// Server it was transferred with.
    pub server: ServerId,
    /// What was copied.
    pub job: Job,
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
}

impl EventEmitter<Arrived> for Transfers {}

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
        }
    }

    /// Every entry, oldest first.
    #[must_use]
    pub fn items(&self) -> &[TransferItem] {
        &self.items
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
            .retain(|item| item.is_active() || item.outcome == Some(Outcome::AwaitsDirect));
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
        if self.active() == 0 {
            self.items.retain(needs_attention);
        }
        let name = self.catalog.read(cx).server(server);
        let name = name.map_or_else(String::new, |server| server.name.clone());
        for file in planned {
            // Two copies into one target at the same time would only get in each other's way.
            if self
                .items
                .iter()
                .any(|item| item.is_active() && item.same_target(server, &file.job))
            {
                continue;
            }
            // A new attempt replaces the finished entry for the same target.
            self.items
                .retain(|item| item.is_active() || !item.same_target(server, &file.job));
            self.next_id += 1;
            let owner = (server.clone(), name.clone());
            let item = TransferItem::new(self.next_id, owner, files.clone(), file);
            self.items.push(item);
            self.start(self.next_id, cx);
        }
        self.open |= !self.dismissed;
        cx.notify();
    }

    /// Stops one transfer.
    pub fn cancel(&mut self, id: u64, cx: &mut Context<Self>) {
        if let Some(item) = self.item(id) {
            item.control.cancel();
            if matches!(item.outcome, Some(Outcome::AwaitsDirect)) {
                item.outcome = Some(Outcome::Cancelled);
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
        let pending =
            |item: &TransferItem| item.is_active() || item.outcome == Some(Outcome::AwaitsDirect);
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
        let asking = |item: &&TransferItem| item.outcome == Some(Outcome::AwaitsDirect);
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
        self.items.iter_mut().find(|item| item.id == id)
    }

    fn start(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(item) = self.item(id) else {
            return;
        };
        let control = Arc::clone(&item.control);
        let work = item.files.transfer(item.job.clone(), Arc::clone(&control));
        cx.spawn(async move |this, cx| {
            let result = work.await;
            // The queue is gone when the window closes; then nobody waits for this.
            this.update(cx, |this, cx| this.finish(id, &control, &result, cx))
                .ok();
        })
        .detach();
        self.tick(cx);
    }

    fn finish(
        &mut self,
        id: u64,
        control: &Arc<Control>,
        result: &Result<Receipt, RemoteError>,
        cx: &mut Context<Self>,
    ) {
        // A restarted entry has a new control; then this answer is stale.
        let Some(item) = self
            .item(id)
            .filter(|item| Arc::ptr_eq(&item.control, control))
        else {
            return;
        };
        item.outcome = Some(match result {
            Ok(_) => Outcome::Done,
            Err(RemoteError::Cancelled) => Outcome::Cancelled,
            Err(RemoteError::NeedsDirectWrite) => Outcome::AwaitsDirect,
            Err(error) => {
                tracing::warn!(%error, name = item.name, "transfer failed");
                Outcome::Failed(strings::transfer_error(error))
            }
        });
        let troubled = needs_attention(item);
        if let Ok(receipt) = result {
            let (server, job) = (item.server.clone(), item.job.clone());
            self.record(&server, &job, receipt, cx);
            cx.emit(Arrived { server, job });
        }
        self.open |= troubled;
        cx.notify();
    }

    fn record(&self, server: &ServerId, job: &Job, receipt: &Receipt, cx: &mut Context<Self>) {
        let path = match job {
            Job::Upload { to, .. } => to,
            Job::Download { from, .. } => from,
        };
        let stamps = (receipt.local, receipt.server);
        self.catalog.update(cx, |catalog, cx| {
            catalog.record_transfer(server, path, stamps, cx);
        });
    }

    /// Redraws the progress while anything runs.
    fn tick(&mut self, cx: &mut Context<Self>) {
        if self.ticking {
            return;
        }
        self.ticking = true;
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(TICK).await;
                let running = this.update(cx, |this, cx| {
                    cx.notify();
                    this.ticking = this.active() > 0;
                    this.ticking
                });
                if !matches!(running, Ok(true)) {
                    break;
                }
            }
        })
        .detach();
    }
}
