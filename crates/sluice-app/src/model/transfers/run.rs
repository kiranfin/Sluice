//! Carrying a transfer out and taking in how it ended.

use std::{sync::Arc, time::Duration};

use gpui_kit::Context;
use sluice_core::ServerId;
use sluice_remote::{Control, Job, Receipt, RemoteError};

use super::{Arrived, Outcome, Transfers, needs_attention};
use crate::strings;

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
            Err(RemoteError::NeedsDirectWrite(reason)) => Outcome::AwaitsDirect(*reason),
            Err(error) => {
                tracing::warn!(%error, name = item.name, "transfer failed");
                Outcome::Failed(strings::transfer_error(error))
            }
        });
        item.unkept = result.as_ref().ok().and_then(|receipt| receipt.unkept);
        let troubled = needs_attention(item);
        if let Ok(receipt) = result {
            let next = item.follow_up(receipt);
            let (server, job) = (item.server.clone(), item.job.clone());
            self.record(&server, &job, receipt, cx);
            cx.emit(Arrived { server, job });
            if let Some(next) = next {
                self.enqueue(next, cx);
            }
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
