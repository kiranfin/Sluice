//! The text of one edit on screen, and what it needs besides the kit's editor.

use gpui_kit::{
    Context, Entity, Subscription, Window,
    base::input::{InputEvent, Rope},
};
use sluice_core::TextFile;

use super::EditorView;
use crate::components::{CodeState, code_state};

/// The text area and what was last saved of it.
pub(super) struct Code {
    pub(super) state: Entity<CodeState>,
    /// The text as it was last saved; a rope is cheap to keep and to compare.
    pub(super) saved: Rope,
    pub(super) dirty: bool,
    _changes: Subscription,
    _moves: Subscription,
}

impl Code {
    /// The text of `file`, or `draft` if something typed earlier was never saved.
    pub(super) fn new(
        file: &TextFile,
        draft: Option<String>,
        syntax: Option<&str>,
        window: &mut Window,
        cx: &mut Context<EditorView>,
    ) -> Self {
        let dirty = draft.is_some();
        let text = draft.unwrap_or_else(|| file.text.clone());
        let state = code_state(text, syntax, window, cx);
        let changes = cx.subscribe(&state, |this, state, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change)
                && let Some(code) = this.open.as_mut().and_then(|open| open.code.as_mut())
            {
                code.dirty = *state.read(cx).text() != code.saved;
                this.draft_soon(cx);
                cx.notify();
            }
        });
        // The line and column below the text follow the cursor.
        let moves = cx.observe(&state, |_, _, cx| cx.notify());
        Self {
            saved: Rope::from(file.text.as_str()),
            state,
            dirty,
            _changes: changes,
            _moves: moves,
        }
    }
}
