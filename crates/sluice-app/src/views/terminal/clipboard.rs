//! Copying out of the terminal and pasting into it, with a question before a paste that
//! could run something at once.

use gpui_kit::{
    AnyElement, ClipboardItem, Context, IntoElement as _, ParentElement as _, Styled as _, Window,
    div,
};
use sluice_core::{paste_asks, pasted_lines};

use super::TerminalView;
use crate::{
    components::{ActionButton, ButtonKind, Dialog, mono_box, said},
    model::{Screen, ShellStatus},
    strings, theme,
};

/// How many pasted lines the question shows before it only counts the rest.
const SHOWN_LINES: usize = 100;

impl TerminalView {
    /// Whether the question about a paste is open.
    pub(crate) fn asks(&self) -> bool {
        self.paste.is_some()
    }

    pub(super) fn selected(&self, cx: &Context<Self>) -> Option<String> {
        self.terminal
            .read(cx)
            .screen()
            .and_then(Screen::selected_text)
    }

    pub(super) fn copy(&mut self, cx: &mut Context<Self>) {
        if let Some(text) = self.selected(cx) {
            cx.write_to_clipboard(ClipboardItem::new_string(text));
        }
    }

    pub(super) fn paste_clipboard(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
            self.offer(text, window, cx);
        }
    }

    /// Pastes a text, or asks first if it has line breaks.
    pub(super) fn offer(&mut self, text: String, window: &mut Window, cx: &mut Context<Self>) {
        if text.is_empty() || *self.terminal.read(cx).status() != ShellStatus::Open {
            return;
        }
        if !paste_asks(&text) {
            return self.terminal.update(cx, |t, cx| t.paste(&text, cx));
        }
        self.paste = Some(text);
        let focus = self.paste_focus.clone();
        // After this frame, so that the dialog is there to take the keyboard.
        window.defer(cx, move |window, cx| focus.focus(window, cx));
        cx.notify();
    }

    /// Nothing can be pasted into a shell that is no longer open.
    pub(super) fn drop_question(&mut self, cx: &Context<Self>) {
        let open = *self.terminal.read(cx).status() == ShellStatus::Open;
        if !open && self.paste.take().is_some() {
            self.question_dropped = true;
        }
    }

    /// Takes the keyboard back from a question that is gone, in the window it was in.
    pub(super) fn return_keyboard(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if std::mem::take(&mut self.question_dropped) && self.paste_focus.is_focused(window) {
            let focus = self.focus.clone();
            window.defer(cx, move |window, cx| focus.focus(window, cx));
        }
    }

    fn answer(&mut self, yes: bool, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(text) = self.paste.take().filter(|_| yes) {
            self.terminal.update(cx, |t, cx| t.paste(&text, cx));
        }
        self.take_keyboard(window, cx);
    }

    /// The question, while a paste waits.
    pub(crate) fn dialog(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let text = self.paste.as_ref()?;
        let count = pasted_lines(text);
        let mut preview: Vec<&str> = text.lines().take(SHOWN_LINES).collect();
        let more = strings::more_lines(count.saturating_sub(SHOWN_LINES));
        if count > SHOWN_LINES {
            preview.push(&more);
        }
        let body = div()
            .text_color(theme::current(cx).colors.muted)
            .child(said(strings::PASTE_BODY));
        let confirm = ActionButton::new("dialog-confirm", strings::PASTE, ButtonKind::Primary)
            .on_click(cx.listener(|this, _, window, cx| this.answer(true, window, cx)));
        let cancel = ActionButton::new("dialog-cancel", strings::CANCEL, ButtonKind::Secondary)
            .on_click(cx.listener(|this, _, window, cx| this.answer(false, window, cx)));
        let view = cx.entity();
        let title = strings::paste_title(count);
        let dialog = Dialog::new(title, &self.paste_focus, move |window, cx| {
            view.update(cx, |this, cx| this.answer(false, window, cx));
        });
        Some(
            dialog
                .width(520.)
                .child(body)
                .child(mono_box(preview.join("\n"), cx))
                .buttons([confirm, cancel])
                .into_any_element(),
        )
    }
}
