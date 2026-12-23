//! Copying out of the terminal and pasting into it, with a question before a paste that
//! could run something at once.

use gpui_kit::{
    AnyElement, ClipboardItem, Context, IntoElement as _, MouseDownEvent, ParentElement as _,
    Styled as _, Window, div,
};
use sluice_core::{paste_asks, pasted_lines};

use super::TerminalView;
use crate::{
    components::{ActionButton, ButtonKind, Dialog, MenuItem, MenuLine, OpenMenu, mono_box},
    model::{Screen, ShellStatus},
    strings, theme,
    views::keys::{self, TerminalKey},
};

/// How many pasted lines the question shows before it only counts the rest.
const SHOWN_LINES: usize = 100;

impl TerminalView {
    /// Whether the question about a paste is open.
    pub(crate) fn asks(&self) -> bool {
        self.paste.is_some()
    }

    fn selected(&self, cx: &Context<Self>) -> Option<String> {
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
    pub(super) fn drop_question(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let open = *self.terminal.read(cx).status() == ShellStatus::Open;
        if !open && self.paste.take().is_some() && self.paste_focus.is_focused(window) {
            self.take_keyboard(window, cx);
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
            .child(strings::PASTE_BODY);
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

    fn menu_item(
        key: TerminalKey,
        run: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
        cx: &Context<Self>,
    ) -> MenuItem {
        let view = cx.entity();
        MenuItem::new(key.label(), move |window, cx| {
            view.update(cx, |this, cx| run(this, window, cx));
        })
        .shortcut(Some(keys::label(&key.keys())))
    }

    /// The menu of the right mouse button.
    pub(super) fn open_menu(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.take_keyboard(window, cx);
        let copy = |this: &mut Self, _: &mut Window, cx: &mut Context<Self>| this.copy(cx);
        let copy =
            Self::menu_item(TerminalKey::Copy, copy, cx).enabled(self.selected(cx).is_some());
        let open = *self.terminal.read(cx).status() == ShellStatus::Open;
        let paste = Self::menu_item(TerminalKey::Paste, Self::paste_clipboard, cx).enabled(open);
        let close = |this: &mut Self, cx: &mut Context<Self>| {
            this.menu = None;
            cx.notify();
        };
        let lines = vec![MenuLine::Item(copy), MenuLine::Item(paste)];
        self.menu = Some(OpenMenu::new(
            lines,
            Some(event.position),
            close,
            window,
            cx,
        ));
        cx.notify();
    }
}
