//! What the user wants done with the ticked lines.

use std::{collections::HashSet, sync::Arc};

use gpui_kit::{Context, SharedString};
use sluice_core::RemotePath;
use sluice_remote::RemoteFs;

use super::{CompareEvent, CompareView, Deletion};
use crate::{
    model::{Origin, Review, Version, Versions},
    strings,
};

impl CompareView {
    /// The two versions of the shown line at `index`, if there is something to compare.
    fn versions(&self, index: usize) -> Option<Versions> {
        let review = self.review()?;
        let line = review.line(index).filter(|line| review.can_differ(line))?;
        let remote = review.server_path(&line.path)?;
        let folder = remote.parent()?;
        Some(Versions {
            name: remote.name().to_owned(),
            place: folder.as_str().to_owned().into(),
            old: Version {
                title: self.compared.server.clone(),
                stamp: line.server,
                source: Origin::Server(self.files.clone(), remote),
            },
            new: Version {
                title: strings::THIS_PC.into(),
                stamp: line.local,
                source: Origin::Local(review.local_path(&line.path)),
            },
        })
    }

    pub(super) fn show_differences(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(versions) = self.versions(index) {
            self.current = index;
            cx.emit(CompareEvent::Differences(Box::new(versions)));
            cx.notify();
        }
    }

    pub(super) fn upload(&mut self, cx: &mut Context<Self>) {
        if let Some(plan) = self.review().map(Review::plan) {
            cx.emit(CompareEvent::Upload(Box::new(plan)));
        }
    }

    pub(super) fn delete(&mut self, cx: &mut Context<Self>) {
        let Some(review) = self.review() else {
            return;
        };
        let deletions = review
            .deletions()
            .filter_map(|line| {
                Some(Deletion {
                    line: line.path.clone(),
                    target: review.server_path(&line.path)?,
                    kind: line.kind,
                    contains: line.contains,
                })
            })
            .collect();
        cx.emit(CompareEvent::Delete(deletions));
    }

    /// The folder on the server that is compared.
    pub(crate) fn folder(&self) -> &RemotePath {
        &self.compared.remote
    }

    /// The server is asked whether it is there; the buttons wait until it has answered.
    pub(crate) fn checking(&mut self, cx: &mut Context<Self>) {
        self.checking = true;
        self.trouble = None;
        cx.notify();
    }

    /// Nothing was sent, and the ticks stay.
    pub(crate) fn not_sent(&mut self, reason: &str, cx: &mut Context<Self>) {
        self.checking = false;
        self.trouble = Some(strings::nothing_sent(reason).into());
        cx.notify();
    }

    /// Goes on with a newer connection to the same server.
    pub(crate) fn adopt(&mut self, files: Arc<dyn RemoteFs>, cx: &mut Context<Self>) {
        self.files = files;
        self.checking = false;
        self.trouble = None;
        cx.notify();
    }

    /// Deleting has begun; the buttons wait until [`Self::deleted`].
    pub(crate) fn deleting(&mut self, cx: &mut Context<Self>) {
        self.deleting = true;
        self.trouble = None;
        cx.notify();
    }

    /// Takes out the lines that are gone now and says why others are not.
    pub(crate) fn deleted(
        &mut self,
        lines: &HashSet<String>,
        trouble: Option<SharedString>,
        cx: &mut Context<Self>,
    ) {
        self.deleting = false;
        self.trouble = trouble;
        self.change_review(|review| review.remove(lines), cx);
    }
}
