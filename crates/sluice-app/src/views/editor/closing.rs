//! Closing files, one or all of them. Nothing that was typed goes away without the user's
//! word.

use gpui_kit::{Context, Window};

use super::{EditorView, ask::Ask};
use crate::model::{EditState, Outside};

impl EditorView {
    /// What the cross of a tab, Ctrl+W and the button do: ends, after asking about unsaved
    /// text.
    pub(super) fn close(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_dirty(id) {
            self.turn_to(id, cx);
            self.ask(id, Ask::Close, window, cx);
        } else {
            self.end(id, cx);
        }
    }

    /// What the cross of the frame does: closes every file, after one question about those
    /// that hold changes.
    pub(super) fn close_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let [only] = self.open.as_slice() {
            return self.close(only.id, window, cx);
        }
        if self.needing_word(cx).is_empty() {
            for id in self.ids() {
                self.end(id, cx);
            }
        } else {
            self.closing_all = true;
            self.focus_question(window, cx);
        }
    }

    /// The files that hold changes which are not where they belong.
    pub(super) fn needing_word(&self, cx: &Context<Self>) -> Vec<u64> {
        let edits = self.edits.read(cx);
        let stuck = |id: u64| {
            edits.item(id).is_some_and(|edit| {
                let failed = matches!(
                    edit.state,
                    EditState::Failed(_) | EditState::Held | EditState::AwaitsRoot
                );
                failed && edit.has_unsent()
            })
        };
        let ids = self.ids().into_iter();
        ids.filter(|&id| self.is_dirty(id) || stuck(id)).collect()
    }

    fn ids(&self) -> Vec<u64> {
        self.open.iter().map(|open| open.id).collect()
    }

    /// Ends the edit of a file; `Edits` asks first if that would leave a save behind.
    pub(super) fn end(&mut self, id: u64, cx: &mut Context<Self>) {
        self.edits.update(cx, |edits, cx| edits.finish(id, cx));
    }

    pub(super) fn save_and_close(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(open) = self.file_mut(id) {
            open.closing = true;
        }
        self.save(id, window, cx);
        self.close_when_sent(cx);
    }

    /// Saves what has to be saved and closes every file that has arrived.
    pub(super) fn save_all_and_close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        for id in self.ids() {
            self.save_and_close(id, window, cx);
        }
    }

    /// Ends the edits that wait for their server to have the last save.
    pub(super) fn close_when_sent(&mut self, cx: &mut Context<Self>) {
        for id in self.ids() {
            let dirty = self.is_dirty(id);
            let Some(open) = self.file_mut(id) else {
                continue;
            };
            if !open.closing || open.ask.is_some() {
                continue;
            }
            // Typed on in the meantime: that is not saved, so it stays open.
            if dirty {
                open.closing = false;
                continue;
            }
            let edits = self.edits.read(cx);
            if let Some(edit) = edits.local(id) {
                if edit.is_writing() {
                    continue;
                }
                // It stays open and says why.
                let changed = matches!(edit.outside(), Some(Outside::Changed(..)));
                let stays = changed || edit.failed().is_some();
                if let Some(open) = self.file_mut(id) {
                    open.closing = false;
                }
                if !stays {
                    self.end(id, cx);
                }
                continue;
            }
            let Some(edit) = edits.item(id) else {
                continue;
            };
            let end = match edit.state {
                EditState::Open => !edit.has_unsent(),
                // Nothing of it is here yet that could be lost.
                EditState::Downloading => true,
                // It stays open and says why.
                EditState::Failed(_) | EditState::Held | EditState::AwaitsRoot => {
                    if let Some(open) = self.file_mut(id) {
                        open.closing = false;
                    }
                    false
                }
                _ => false,
            };
            if end {
                if let Some(open) = self.file_mut(id) {
                    open.closing = false;
                }
                self.end(id, cx);
            }
        }
    }

    /// Throws away what was typed since the last save, and ends the edit.
    pub(super) fn discard(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        let Some(open) = self.file_mut(id) else {
            return;
        };
        open.drafting = None;
        open.closing = false;
        if let Some(code) = &mut open.code
            && code.dirty
        {
            // Back to what was saved, should the edit stay because that was never sent.
            let saved = code.saved.to_string();
            code.state
                .update(cx, |state, cx| state.set_value(saved, window, cx));
            code.dirty = false;
        }
        self.edits.update(cx, |edits, cx| {
            edits.drop_draft(id);
            edits.finish(id, cx);
        });
    }

    pub(super) fn discard_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        for id in self.ids() {
            self.discard(id, window, cx);
        }
    }
}
