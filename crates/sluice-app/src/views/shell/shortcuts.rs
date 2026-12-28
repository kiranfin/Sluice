//! The keys that work wherever the keyboard is. They are caught before anything on screen
//! sees them.

use gpui_kit::{Context, Keystroke, Window};

use super::{Shell, closing::Leave};
use crate::views::{
    files::{Command, Side},
    keys::{self, Action, PREVIOUS_TAB},
    settings::SettingsPage,
};

/// Whether the keyboard is in a text field or a menu, where a key without Control means
/// something of its own.
fn typing_or_choosing(window: &Window) -> bool {
    let contexts = window.context_stack();
    contexts
        .iter()
        .any(|context| context.contains("Input") || context.contains("PopupMenu"))
}

impl Shell {
    /// Whether a dialog is in front, which has to be answered first.
    pub(super) fn asks(&self, cx: &Context<Self>) -> bool {
        let asked = self.edits.read(cx).question().is_some();
        asked || self.asks_first(cx) || self.editor.read(cx).on_screen(cx)
    }

    /// Whether the editor is on top, so that the keys are its own.
    fn editor_on_top(&self, cx: &Context<Self>) -> bool {
        let asked = self.edits.read(cx).question().is_some();
        self.editor.read(cx).on_screen(cx) && !asked && !self.asks_first(cx)
    }

    /// Whether a dialog is open that a question about an edit waits behind.
    pub(super) fn asks_first(&self, cx: &Context<Self>) -> bool {
        let tab = self.tabs.front();
        let about_tab = tab.session.read(cx).awaits_user()
            || self.sudo.read(cx).is_open(cx)
            || tab.files.read(cx).has_question()
            || tab.files.read(cx).is_comparing()
            || tab.files.read(cx).is_searching(cx)
            || tab.files.read(cx).is_previewing(cx)
            || self.transfers.read(cx).awaiting_direct().next().is_some();
        self.managing
            || self.closing.is_some()
            || self.settings.read(cx).is_open()
            || self.search.read(cx).is_open()
            || self.overview.read(cx).is_open()
            || self.changelog.read(cx).is_open()
            || self.updating.dialog.read(cx).is_open()
            || self.diff.read(cx).is_open()
            || self.versions.read(cx).is_open()
            || (!tab.detached.is_detached() && tab.terminal.read(cx).asks())
            || about_tab
    }

    /// The keys that a dialog takes before anything else: the one that is being chosen in
    /// the settings, and those that move through the search. Escape is left to the dialogs.
    fn taken_by_dialog(
        &mut self,
        stroke: &Keystroke,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.settings.read(cx).is_capturing() && stroke.key != "escape" {
            self.settings
                .update(cx, |settings, cx| settings.capture(stroke, cx));
            return true;
        }
        self.search
            .update(cx, |search, cx| search.take_key(stroke, window, cx))
    }

    pub(super) fn shortcut(
        &mut self,
        stroke: &Keystroke,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Keys are caught for the whole app; a terminal window has rules of its own.
        if window.window_handle() != self.main {
            return self.away_shortcut(stroke, window, cx);
        }
        if self.taken_by_dialog(stroke, window, cx) {
            cx.stop_propagation();
            return;
        }
        // The editor gets every key; those for saving and its tabs are meant for it, not
        // for the window.
        if self.editor_on_top(cx) {
            let editor = self.editor.clone();
            if editor.update(cx, |editor, cx| editor.shortcut(stroke, window, cx)) {
                cx.stop_propagation();
            }
            return;
        }
        if self.terminal_has_keyboard(window, cx) && !self.asks(cx) {
            return self.terminal_shortcut(stroke, window, cx);
        }
        let back = keys::matches(&PREVIOUS_TAB, stroke);
        let action = Action::ALL
            .into_iter()
            .find(|action| action.takes(stroke, cx))
            .or(back.then_some(Action::NextTab));
        if let Some(action) = action {
            cx.stop_propagation();
            if !self.asks(cx) {
                self.act(action, back, window, cx);
            }
            return;
        }
        self.file_command(stroke, window, cx);
    }

    /// Runs what a key of the file list does, also with the keyboard outside of it.
    fn file_command(&mut self, stroke: &Keystroke, window: &mut Window, cx: &mut Context<Self>) {
        let command = Command::ALL
            .into_iter()
            .find(|command| command.works_everywhere(cx) && command.takes(stroke, cx));
        let files = self.tabs.front().files.clone();
        // A field being typed in keeps the keys it is typed with.
        if let Some(command) = command
            && !self.asks(cx)
            && self.shows_files(cx)
            && !files.read(cx).is_typing(window, cx)
            && (command.held_with_control(cx) || !typing_or_choosing(window))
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
        let back = keys::matches(&PREVIOUS_TAB, stroke);
        let own = [Action::NextTab, Action::Terminal, Action::DetachTerminal]
            .into_iter()
            .find(|action| action.takes(stroke, cx))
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

    /// In a terminal window every key goes to the shell. The key of the terminal leads back
    /// to the main window.
    fn away_shortcut(&mut self, stroke: &Keystroke, window: &mut Window, cx: &mut Context<Self>) {
        let Some(index) = self.tab_in(window) else {
            return;
        };
        let (id, terminal) = (
            self.tabs.list[index].id,
            self.tabs.list[index].terminal.clone(),
        );
        // The question about a paste takes its own keys.
        if terminal.read(cx).asks() {
            return;
        }
        if Action::Terminal.takes(stroke, cx) {
            cx.stop_propagation();
            // The main window is there as long as the shell is.
            self.main
                .update(cx, |_, main, _| main.activate_window())
                .ok();
        } else if Action::DetachTerminal.takes(stroke, cx) {
            cx.stop_propagation();
            // Once this window's key is done with.
            let (main, shell) = (self.main, cx.entity());
            cx.defer(move |cx| {
                main.update(cx, |_, main, cx| {
                    shell.update(cx, |shell, cx| shell.dock_terminal(id, main, cx));
                })
                .ok();
            });
        } else if terminal.read(cx).has_keyboard(window)
            && terminal.update(cx, |terminal, cx| terminal.take_key(stroke, window, cx))
        {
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
            Action::MoveTabLeft => self.move_tab(front, front.saturating_sub(1), cx),
            Action::MoveTabRight => self.move_tab(front, front + 1, cx),
            Action::Search => self.open_search(window, cx),
            Action::Servers => self.manage_chosen(window, cx),
            Action::NewServer => self.manage(None, window, cx),
            Action::Import => self.import(window, cx),
            Action::Settings => self.settings.update(cx, |settings, cx| {
                settings.show(SettingsPage::Look, window, cx);
            }),
            Action::ShowHidden => self.toggle_hidden(cx),
            Action::Terminal => self.go_to_terminal(window, cx),
            Action::Sidebar => self.toggle_sidebar_narrow(cx),
            Action::DetachTerminal => self.toggle_detached(window, cx),
            Action::Editor => self.bring_editor(window, cx),
            Action::FocusLocal => self.focus_files(Side::Local, window, cx),
            Action::FocusRemote => self.focus_files(Side::Remote, window, cx),
            Action::FocusLower => self.focus_lower(window, cx),
            Action::Overview => self
                .overview
                .update(cx, |overview, cx| overview.show(window, cx)),
            Action::Changelog => self.show_changelog(window, cx),
            Action::CheckUpdates => self.check_for_updates(cx),
        }
    }
}
