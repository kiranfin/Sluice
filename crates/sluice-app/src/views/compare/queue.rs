//! What the transfers are doing to the compared files while the comparison is open.

use gpui_kit::{App, Context, Entity, Subscription};
use sluice_core::{RemotePath, ServerId};
use sluice_remote::Job;

use super::CompareView;
use crate::model::{Arrived, Transfers};

/// The uploads to the compared server, as far as they matter for the lines.
pub(super) struct Uploads {
    transfers: Entity<Transfers>,
    server: ServerId,
    /// Targets that are waiting or running.
    running: Vec<RemotePath>,
    /// Targets that have arrived since the folders were last read.
    arrived: Vec<RemotePath>,
    _events: [Subscription; 2],
}

impl Uploads {
    pub(super) fn new(
        transfers: Entity<Transfers>,
        server: ServerId,
        cx: &mut Context<CompareView>,
    ) -> Self {
        let events = [
            cx.observe(&transfers, |this, _, cx| this.queue_changed(cx)),
            cx.subscribe(&transfers, |this, _, arrived, cx| this.arrived(arrived, cx)),
        ];
        let mut this = Self {
            transfers,
            server,
            running: Vec::new(),
            arrived: Vec::new(),
            _events: events,
        };
        this.running = this.targets(cx);
        this
    }

    /// Forgets what has arrived, because the folders are read again.
    pub(super) fn start_over(&mut self) {
        self.arrived.clear();
    }

    fn targets(&self, cx: &App) -> Vec<RemotePath> {
        let items = self.transfers.read(cx).items().iter();
        items
            .filter(|item| item.is_active() && item.server == self.server)
            .filter_map(|item| match &item.job {
                Job::Upload { to, .. } => Some(to.clone()),
                Job::Download { .. } => None,
            })
            .collect()
    }
}

impl CompareView {
    fn queue_changed(&mut self, cx: &mut Context<Self>) {
        let running = self.uploads.targets(cx);
        // The queue also reports progress, which changes no line.
        if running != self.uploads.running {
            self.uploads.running = running;
            self.follow_uploads(cx);
        }
    }

    fn arrived(&mut self, arrived: &Arrived, cx: &mut Context<Self>) {
        if let Job::Upload { to, .. } = &arrived.job
            && arrived.server == self.uploads.server
        {
            self.uploads.arrived.push(to.clone());
            self.follow_uploads(cx);
        }
    }

    /// Brings the lines up to date with the uploads, also right after reading the folders.
    pub(super) fn follow_uploads(&mut self, cx: &mut Context<Self>) {
        let (running, arrived) = (self.uploads.running.clone(), self.uploads.arrived.clone());
        self.change_review(
            |review| {
                review.arrived(&arrived);
                review.mark_under_way(&running);
            },
            cx,
        );
    }
}
