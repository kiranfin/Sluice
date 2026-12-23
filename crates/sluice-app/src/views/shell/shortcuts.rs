//! The keys that work wherever the keyboard is. They are caught before anything on screen
//! sees them.

use gpui_kit::{Context, Keystroke, Window};

use super::{Page, Shell, closing::Leave};
use crate::views::{
    files::Command,
    keys::{Action, Keys},
    settings::SettingsPage,
};

/// Goes through the tabs the other way round.
const PREVIOUS_TAB: Keys = Keys::ctrl_shift("tab");

impl Shell {
    /// Whether a dialog is in front, which has to be answered first.
    fn asks(&self, cx: &Context<Self>) -> bool {
        self.asks_first(cx) || self.edits.read(cx).question().is_some()
    }

    /// Whether a dialog is open that a question about an edit waits behind.
    pub(super) fn asks_first(&self, cx: &Context<Self>) -> bool {
        let tab = self.tabs.front();
        let about_tab = self.page == Page::Files
            && (tab.session.read(cx).awaits_user()
                || tab.files.read(cx).has_question()
                || self.transfers.read(cx).awaiting_direct().next().is_some());
        self.managing
            || self.closing.is_some()
            || self.settings.read(cx).is_open()
            || tab.terminal.read(cx).asks()
            || about_tab
    }

    pub(super) fn shortcut(
        &mut self,
        stroke: &Keystroke,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.terminal_has_keyboard(window, cx) && !self.asks(cx) {
            return self.terminal_shortcut(stroke, window, cx);
        }
        let back = PREVIOUS_TAB.matches(stroke);
        let action = Action::ALL
            .into_iter()
            .find(|action| action.keys().matches(stroke))
            .or(back.then_some(Action::NextTab));
        if let Some(action) = action {
            cx.stop_propagation();
            if !self.asks(cx) {
                self.act(action, back, window, cx);
            }
            return;
        }
        let command = Command::ALL.into_iter().find(|command| {
            command.works_everywhere() && command.keys().is_some_and(|keys| keys.matches(stroke))
        });
        let files = self.tabs.front().files.clone();
        // A field being typed in keeps the keys it is typed with.
        if let Some(command) = command
            && !self.asks(cx)
            && self.shows_files(cx)
            && !files.read(cx).is_typing(window, cx)
        {
            cx.stop_propagation();
            files.update(cx, |files, cx| files.run(command, window, cx));
        }
    }

    /// With the keyboard in the terminal every key goes to the shell, except those that
    /// lead out of it.
    fn terminal_shortcut(
        &mut self,
        stroke: &Keystroke,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let back = PREVIOUS_TAB.matches(stroke);
        let own = [Action::NextTab, Action::Terminal]
            .into_iter()
            .find(|action| action.keys().matches(stroke))
            .or(back.then_some(Action::NextTab));
        if let Some(action) = own {
            cx.stop_propagation();
            return self.act(action, back, window, cx);
        }
        let terminal = self.tabs.front().terminal.clone();
        if terminal.update(cx, |terminal, cx| terminal.take_key(stroke, window, cx)) {
            cx.stop_propagation();
        }
    }

    /// Does what a key or a menu entry stands for; `back` turns round the way through the
    /// tabs.
    pub(super) fn act(
        &mut self,
        action: Action,
        back: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (front, count) = (self.tabs.front, self.tabs.list.len());
        match action {
            Action::NewTab => self.add_tab(None, window, cx),
            Action::CloseTab => self.leave(front, Leave::Close, window, cx),
            Action::NextTab => {
                let step = if back { count - 1 } else { 1 };
                self.show_tab((front + step) % count, window, cx);
            }
            Action::Servers => self.manage_chosen(window, cx),
            Action::Settings => self.settings.update(cx, |settings, cx| {
                settings.show(SettingsPage::Look, window, cx);
            }),
            Action::ShowHidden => self.toggle_hidden(cx),
            Action::Terminal => self.go_to_terminal(window, cx),
        }
    }
}
