//! The keys of the editor that are not the text area's own.

use gpui_kit::{Context, KeyDownEvent, Window};
use sluice_core::Chord;

use super::{EditorView, popup::Popup};
use crate::views::keys;

const FIND: Chord = Chord::ctrl("f");
const REPLACE: Chord = Chord::ctrl("h");
const GO_TO: Chord = Chord::ctrl("g");

impl EditorView {
    /// Runs on the way down to what has the keyboard, so that Escape closes what is on top
    /// of the text before it closes the editor.
    pub(super) fn key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(open) = &self.open else {
            return;
        };
        // A question and an open menu have keys of their own.
        if open.ask.is_some() || open.code.is_none() || matches!(open.popup, Some(Popup::Types(_)))
        {
            return;
        }
        let stroke = &event.keystroke;
        if keys::matches(&FIND, stroke) {
            self.open_search(false, window, cx);
        } else if keys::matches(&REPLACE, stroke) {
            self.open_search(true, window, cx);
        } else if keys::matches(&GO_TO, stroke) {
            self.open_jump(window, cx);
        } else if stroke.key == "escape" && open.popup.is_some() {
            self.close_popup(cx);
            self.take_keyboard(window, cx);
        } else if stroke.key == "escape" && open.search.is_some() {
            self.close_search(window, cx);
        } else {
            return;
        }
        cx.stop_propagation();
    }
}
