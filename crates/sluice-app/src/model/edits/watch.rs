//! Looking at the copies every second to notice saves.

use std::time::Duration;

use gpui_kit::Context;
use sluice_core::FileState;

use super::{Edit, EditState, Edits};

/// How often the copies are looked at.
const LOOK: Duration = Duration::from_secs(1);

/// Whether saving this edit uploads it right now.
fn takes_saves(edit: &Edit) -> bool {
    edit.files.is_some()
        && matches!(
            edit.state,
            EditState::Open | EditState::Held | EditState::Failed(_)
        )
}

impl Edits {
    /// Starts watching, unless it already runs.
    pub(super) fn watch(&mut self, cx: &mut Context<Self>) {
        if self.watching {
            return;
        }
        self.watching = true;
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(LOOK).await;
                let watching = this.update(cx, |this, cx| {
                    this.look(cx);
                    this.watching = this.list.iter().any(|edit| edit.watch.is_some());
                    this.watching
                });
                if !matches!(watching, Ok(true)) {
                    break;
                }
            }
        })
        .detach();
    }

    /// Uploads what has been saved.
    fn look(&mut self, cx: &mut Context<Self>) {
        let mut saved = Vec::new();
        for edit in self.list.iter_mut().filter(|edit| takes_saves(edit)) {
            let now = FileState::read(&edit.file());
            if edit.watch.as_mut().is_some_and(|watch| watch.look(now)) {
                saved.push(edit.id);
            }
        }
        for id in saved {
            self.upload(id, cx);
        }
    }
}
