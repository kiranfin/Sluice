//! The text of one edit on screen, and what it needs besides the kit's editor.

use gpui_kit::{
    Context, Entity, Subscription, Window,
    base::input::{InputEvent, Rope},
};
use sluice_core::{Language, Opening, TextFile};

use super::EditorView;
use crate::components::{CodeState, code_state};

/// The text area and what was last saved of it.
pub(super) struct Code {
    pub(super) state: Entity<CodeState>,
    /// The text as it was last saved; a rope is cheap to keep and to compare.
    pub(super) saved: Rope,
    pub(super) dirty: bool,
    /// The type the text is colored as. A text too long for colors has none.
    pub(super) language: Option<Language>,
    /// Whether long lines are broken right now.
    pub(super) wrap: bool,
    _changes: Subscription,
    _moves: Subscription,
}

impl Code {
    /// The text of `file`, named `name`, for the edit `id`; or `draft` if something typed
    /// earlier was never saved.
    pub(super) fn new(
        id: u64,
        file: &TextFile,
        name: &str,
        draft: Option<String>,
        wrap: bool,
        window: &mut Window,
        cx: &mut Context<EditorView>,
    ) -> Self {
        let first = file.text.lines().next().unwrap_or_default();
        let colored = Opening::of(file.text.len() as u64) == Opening::Colored;
        let language = colored.then(|| Language::of(name, first));
        let syntax = language.and_then(|language| language.syntax);
        let dirty = draft.is_some();
        let text = draft.unwrap_or_else(|| file.text.clone());
        let state = code_state(text, syntax, wrap, window, cx);
        let changes = cx.subscribe(&state, move |this, state, event: &InputEvent, cx| {
            let code = this.file_mut(id).and_then(|open| open.code.as_mut());
            if matches!(event, InputEvent::Change)
                && let Some(code) = code
            {
                code.dirty = *state.read(cx).text() != code.saved;
                this.draft_soon(id, cx);
                cx.notify();
            }
        });
        // The line and column below the text follow the cursor.
        let moves = cx.observe(&state, |_, _, cx| cx.notify());
        Self {
            saved: Rope::from(file.text.as_str()),
            state,
            dirty,
            language,
            wrap,
            _changes: changes,
            _moves: moves,
        }
    }

    /// Colors the text as `language`.
    pub(super) fn paint(&mut self, language: Language, cx: &mut Context<EditorView>) {
        self.language = Some(language);
        let syntax = language.syntax.unwrap_or("txt");
        self.state
            .update(cx, |state, cx| state.set_highlighter(syntax, cx));
    }
}
