//! Keeping what is typed but not saved, a moment after the last key, so that a crash does
//! not lose it.

use std::time::Duration;

use gpui_kit::Context;

use super::EditorView;
use crate::strings;

/// How long after the last change the text goes to this PC.
const DRAFT_AFTER: Duration = Duration::from_secs(2);

impl EditorView {
    /// Starts the wait anew.
    pub(super) fn draft_soon(&mut self, cx: &mut Context<Self>) {
        let Some(open) = &mut self.open else {
            return;
        };
        open.drafting = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(DRAFT_AFTER).await;
            // The editor is gone when the window closes; quitting has written it then.
            this.update(cx, Self::keep_draft).ok();
        }));
    }

    /// Writes down now what the wait would write later.
    pub(crate) fn keep_draft(&mut self, cx: &mut Context<Self>) {
        let Some(open) = &mut self.open else {
            return;
        };
        if open.drafting.take().is_none() {
            return;
        }
        let Some(code) = &open.code else {
            return;
        };
        let id = open.id;
        let text = code.dirty.then(|| code.state.read(cx).value());
        let edits = self.edits.read(cx);
        let Some(text) = text else {
            return edits.drop_draft(id);
        };
        if edits.keep_draft(id, &text).is_err() {
            open.trouble = Some(strings::COPY_NOT_WRITTEN);
            cx.notify();
        }
    }
}
