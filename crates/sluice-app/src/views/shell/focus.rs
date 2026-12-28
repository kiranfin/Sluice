//! Where the keyboard is in the window when nothing else claims it, and how it moves
//! between the areas.

use gpui_kit::{Context, Window};

use super::{Shell, dock::Lower};
use crate::views::files::Side;

impl Shell {
    /// Puts the keyboard on the files of one side.
    pub(super) fn focus_files(&self, side: Side, window: &mut Window, cx: &mut Context<Self>) {
        if self.shows_files(cx) {
            let files = &self.tabs.front().files;
            files.update(cx, |files, cx| files.focus_side(side, window, cx));
        }
    }

    /// Puts the keyboard below the files: into the terminal if that is there, or else on
    /// the area, which opens with the transfers if it is closed.
    pub(super) fn focus_lower(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.terminal_below(cx) {
            return self.focus_terminal(window, cx);
        }
        if !self.transfers.read(cx).is_open() {
            self.open_lower(Lower::Transfers, cx);
        }
        self.lower_focus.focus(window, cx);
    }

    /// Keeps the keyboard on the files when what had it goes away, such as a closed
    /// dialog, and hands the stop of the lower area on to a terminal in it.
    pub(super) fn keep_keyboard(&self, window: &mut Window, cx: &mut Context<Self>) {
        cx.on_focus_lost(window, |this, window, cx| {
            if window.window_handle() == this.main && !this.asks(cx) && this.shows_files(cx) {
                let files = &this.tabs.front().files;
                files.update(cx, |files, cx| files.take_keyboard(window, cx));
            }
        })
        .detach();
        cx.on_focus(&self.lower_focus, window, |this, window, cx| {
            if this.terminal_below(cx) {
                this.focus_terminal(window, cx);
            }
        })
        .detach();
    }
}
