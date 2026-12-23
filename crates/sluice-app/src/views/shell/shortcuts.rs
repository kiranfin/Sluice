//! The keys for tabs. They are caught before anything on screen sees them, so that they
//! work wherever the keyboard is.

use gpui_kit::{Context, Keystroke, Window};

use super::{Page, Shell};

impl Shell {
    /// Whether a dialog is in front, which has to be answered before the tabs change.
    fn asks(&self, cx: &Context<Self>) -> bool {
        let tab = self.tabs.front();
        let about_tab = self.page == Page::Files
            && (tab.session.read(cx).awaits_user()
                || tab.files.read(cx).has_question()
                || self.transfers.read(cx).awaiting_direct().next().is_some());
        self.managing || self.closing.is_some() || about_tab
    }

    pub(super) fn shortcut(
        &mut self,
        stroke: &Keystroke,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let held = stroke.modifiers;
        // With Alt it is AltGr, which types characters.
        if !held.control || held.alt || held.platform {
            return;
        }
        let ours = stroke.key == "tab" || (!held.shift && matches!(&*stroke.key, "t" | "w"));
        if !ours {
            return;
        }
        cx.stop_propagation();
        if self.asks(cx) {
            return;
        }
        let (front, count) = (self.tabs.front, self.tabs.list.len());
        match &*stroke.key {
            "t" => self.add_tab(None, window, cx),
            "w" => self.close_tab(front, window, cx),
            _ => {
                let step = if held.shift { count - 1 } else { 1 };
                self.show_tab((front + step) % count, window, cx);
            }
        }
    }
}
