//! Carrying a transfer out and taking in how it ended.

use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use gpui_kit::Context;
use sluice_core::ServerId;
use sluice_remote::{Control, Job, Phase, Receipt, RemoteError};

use super::{
    Arrived, Pace, TransferItem, Transfers, UploadEnded,
    batch::{Batch, End},
    find, needs_attention,
};

/// How often the progress on screen is brought up to date.
const TICK: Duration = Duration::from_millis(100);

impl Transfers {
    pub(super) fn start(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(item) = self.item(id) else {
            return;
        };
        let (control, mut job) = (Arc::clone(&item.control), item.job.clone());
        let (files, server) = (Arc::clone(&item.files), item.server.clone());
        // Asked at the start of each attempt, so that the settings of now count.
        if let Job::Upload { keep, .. } = &mut job {
            *keep = self.catalog.read(cx).keeper(&server);
        }
        let now = cx.background_executor().now();
        self.batch.get_or_insert_with(|| Batch::new(now));
        let work = files.transfer(job, Arc::clone(&control));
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
        let now = cx.background_executor().now();
        // A restarted entry has a new control; then this answer is stale.
        // Only the list is borrowed, as the run is counted beside it.
        let current = find(&mut self.items, id);
        let current = current.filter(|item| Arc::ptr_eq(&item.control, control));
        let Some(item) = current else {
            return;
        };
        let more = item.measure(now);
        item.settle(result);
        if let (Some(batch), Some(end)) = (&mut self.batch, End::of(item)) {
            batch.add(more);
            batch.end(id, end);
        }
        let troubled = needs_attention(item);
        if item.is_upload() {
            cx.emit(UploadEnded(item.server.clone()));
        }
        if let Ok(receipt) = result {
            let next = item.follow_up(receipt);
            let (server, job) = (item.server.clone(), item.job.clone());
            self.record(&server, &job, receipt, cx);
            let local = receipt.local;
            cx.emit(Arrived { server, job, local });
            if let Some(next) = next {
                self.enqueue(next, true, cx);
            }
        }
        self.open |= troubled;
        self.end_batch_if_idle(now, cx);
        cx.notify();
    }

    fn end_batch_if_idle(&mut self, now: Instant, cx: &mut Context<Self>) {
        if self.active() == 0
            && let Some(batch) = self.batch.take()
        {
            self.pace = Pace::default();
            cx.emit(batch.ended(now));
        }
    }

    /// Brings the speeds and the time left up to date.
    fn measure(&mut self, now: Instant) {
        let Some(batch) = &mut self.batch else {
            return;
        };
        let (mut bytes_left, mut files_left) = (0_u64, 0_u64);
        let moving = |item: &&mut TransferItem| item.is_active() && !item.awaits_login();
        for item in self.items.iter_mut().filter(moving) {
            // Waiting for a turn says nothing about the speed.
            if item.control.phase() != Phase::Waiting {
                batch.add(item.measure(now));
            }
            bytes_left = bytes_left.saturating_add(item.left());
            files_left += 1;
        }
        batch.sample(now);
        self.pace = batch.pace(now, bytes_left, files_left);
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
                    let now = cx.background_executor().now();
                    this.measure(now);
                    if this.watch_stall(now, cx) {
                        cx.notify();
                    }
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
