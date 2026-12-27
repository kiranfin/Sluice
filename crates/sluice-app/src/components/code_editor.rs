//! The text area of the built-in editor: the kit's editor with our syntax colors.

use std::sync::Arc;

use gpui_kit::{
    App, AppContext as _, Context, Entity, FontFeatures, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, RenderOnce, SharedString, Styled, Window, base::input::EditorState,
    component::input::Editor, div, prelude::FluentBuilder as _, relative,
};

use super::text_menu::editor_menu;
use crate::model::highlighter_factory;

/// The content, cursor and history of a code editor. Views own one per open file.
pub type CodeState = EditorState;

/// The content of a new editor. `language` is the name of a syntax or a file ending; without
/// one, or with one that is not known, the text has no colors. `wrap` breaks long lines.
pub fn code_state<T: 'static>(
    text: impl Into<SharedString>,
    language: Option<&str>,
    wrap: bool,
    window: &mut Window,
    cx: &mut Context<T>,
) -> Entity<CodeState> {
    let text = text.into();
    cx.new(|cx| {
        // The kit's search bar has no German texts.
        let mut state = EditorState::new(window, cx)
            .searchable(false)
            .folding(false)
            .soft_wrap(wrap)
            .default_value(text);
        // Also without a language, so that one can still be picked.
        state.set_highlighter_factory(highlighter_factory(), cx);
        state.set_highlighter(language.unwrap_or("txt").to_owned(), cx);
        state
    })
}

/// A [`CodeState`] with line numbers, filling the room it gets.
#[derive(IntoElement)]
pub struct CodeEditor {
    state: Entity<CodeState>,
    size: Option<Pixels>,
}

impl CodeEditor {
    /// The editor of `state`.
    #[must_use]
    pub fn new(state: &Entity<CodeState>) -> Self {
        Self {
            state: state.clone(),
            size: None,
        }
    }

    /// The size of the letters; without one it is the theme's.
    #[must_use]
    pub fn text_size(mut self, size: Pixels) -> Self {
        self.size = Some(size);
        self
    }
}

/// Every character as it is in the file, not `<!--` or `=>` drawn as one sign.
pub(super) fn without_ligatures() -> FontFeatures {
    let off = ["calt", "liga", "clig"].map(|feature| (feature.to_owned(), 0));
    FontFeatures(Arc::new(off.into()))
}

impl RenderOnce for CodeEditor {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let editor = Editor::new(&self.state)
            .context_menu(editor_menu(&self.state))
            .appearance(false)
            .bordered(false)
            .h(relative(1.))
            .when_some(self.size, Styled::text_size);
        div()
            .id("code-editor")
            .size_full()
            .font_features(without_ligatures())
            .child(editor)
    }
}
