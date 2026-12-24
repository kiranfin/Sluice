//! What the user wants done with the ticked lines.

use std::collections::HashSet;

use gpui_kit::{Context, SharedString};

use super::{CompareEvent, CompareView, Deletion};
use crate::model::Review;

impl CompareView {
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
