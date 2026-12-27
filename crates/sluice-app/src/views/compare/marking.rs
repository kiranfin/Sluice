//! Ticking several lines at once, by pulling the pointer down their column.

use gpui_kit::Context;

use super::{CompareView, Stage};
use crate::{components::Swept, model::Review};

impl CompareView {
    pub(super) fn swept(&mut self, swept: Swept, cx: &mut Context<Self>) {
        match swept {
            Swept::Began(_) => self.marking = self.review().map(Review::ticks),
            Swept::Reached { from, to } => self.pull_ticks(Some((from, to)), cx),
            Swept::Ended => self.marking = None,
            Swept::Cancelled => {
                self.pull_ticks(None, cx);
                self.marking = None;
            }
            // There is no line to tick below the last one.
            Swept::Below(_) => {}
        }
    }

    fn pull_ticks(&mut self, reached: Option<(usize, usize)>, cx: &mut Context<Self>) {
        let (Some(before), Stage::Done(done)) = (&self.marking, &mut self.stage) else {
            return;
        };
        done.review.sweep_ticks(before, reached);
        // The keys go on from the line under the pointer.
        if let Some((_, to)) = reached {
            self.current = to.min(done.review.len().saturating_sub(1));
        }
        cx.notify();
    }
}
