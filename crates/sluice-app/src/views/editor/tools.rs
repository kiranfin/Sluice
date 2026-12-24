//! The buttons in the title line: the history, the search and the line breaks.

use gpui_kit::{
    Action, AnyElement, Context, IntoElement as _, Window,
    component::input::{Redo, Undo},
};

use super::EditorView;
use crate::{
    components::{IconButton, tool_separator},
    strings,
};

impl EditorView {
    /// The buttons for the text on screen; a page without text has none.
    pub(super) fn tools(&self, cx: &Context<Self>) -> Vec<AnyElement> {
        let Some(open) = &self.open else {
            return Vec::new();
        };
        let Some(code) = &open.code else {
            return Vec::new();
        };
        let undo = cx.listener(|this, _, window, cx| this.history(Box::new(Undo), window, cx));
        let redo = cx.listener(|this, _, window, cx| this.history(Box::new(Redo), window, cx));
        let find = cx.listener(|this, _, window, cx| this.toggle_search(window, cx));
        let wrap = cx.listener(|this, _, window, cx| this.toggle_wrap(window, cx));
        vec![
            IconButton::new("editor-undo", "undo", strings::UNDO_TIP, undo).into_any_element(),
            IconButton::new("editor-redo", "redo", strings::REDO_TIP, redo).into_any_element(),
            tool_separator(cx).into_any_element(),
            IconButton::new("editor-find", "find", strings::FIND_TIP, find)
                .pressed(open.search.is_some())
                .into_any_element(),
            IconButton::new("editor-wrap", "wrap", strings::WRAP_TIP, wrap)
                .pressed(code.wrap)
                .into_any_element(),
            tool_separator(cx).into_any_element(),
        ]
    }

    /// The kit takes undo and redo only as actions, which go to what has the keyboard.
    fn history(&self, action: Box<dyn Action>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(code) = self.open.as_ref().and_then(|open| open.code.as_ref()) else {
            return;
        };
        code.state.update(cx, |state, cx| state.focus(window, cx));
        window.dispatch_action(action, cx);
    }

    fn toggle_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.open.as_ref().is_some_and(|open| open.search.is_some()) {
            self.close_search(window, cx);
        } else {
            self.open_search(false, window, cx);
        }
    }

    /// The button and the setting are the same switch.
    fn toggle_wrap(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let on = !self.catalog.read(cx).settings().editor_wrap;
        self.catalog.update(cx, |catalog, cx| {
            catalog.change_settings(move |settings| settings.editor_wrap = on, cx);
        });
        self.take_keyboard(window, cx);
    }
}
