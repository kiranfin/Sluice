//! The keys of the editor that are not the text area's own.

use gpui_kit::{Context, KeyDownEvent, Keystroke, Window};
use sluice_core::Chord;

use super::{EditorView, popup::Popup};
use crate::views::keys::{self, Action};

pub(crate) const FIND: Chord = Chord::ctrl("f");
pub(crate) const REPLACE: Chord = Chord::ctrl("h");
pub(crate) const GO_TO: Chord = Chord::ctrl("g");
/// Saves the text in front.
pub(crate) const SAVE: Chord = Chord::ctrl("s");

impl EditorView {
    /// The keys of the window that mean something else while the editor is on top; true if
    /// the stroke is one of them.
    pub(crate) fn shortcut(
        &mut self,
        stroke: &Keystroke,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let refusal = self.edits.read(cx).too_large().is_some();
        let Some(id) = self.front.filter(|_| !refusal) else {
            return false;
        };
        let save = keys::matches(&SAVE, stroke);
        let close = Action::CloseTab.takes(stroke, cx);
        let back = keys::matches(&keys::PREVIOUS_TAB, stroke);
        let turn = back || Action::NextTab.takes(stroke, cx);
        let left = Action::MoveTabLeft.takes(stroke, cx);
        let moved = left || Action::MoveTabRight.takes(stroke, cx);
        if !(save || close || turn || moved) {
            return false;
        }
        // A question is answered first.
        if !self.asking() {
            if save {
                self.save(id, window, cx);
            } else if close {
                self.close(id, window, cx);
            } else if moved {
                self.shift_tab(!left, cx);
            } else {
                self.step(!back, cx);
            }
        }
        true
    }

    /// Runs on the way down to what has the keyboard, so that Escape closes what is on top
    /// of the text before it closes the editor.
    pub(super) fn key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(open) = self.front() else {
            return;
        };
        // A question and an open menu have keys of their own.
        if self.asking() || open.code.is_none() || matches!(open.popup, Some(Popup::Types(_))) {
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
