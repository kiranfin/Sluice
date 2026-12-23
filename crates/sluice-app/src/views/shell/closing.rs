//! Closing a tab, and the question before something would be lost with it.

use gpui_kit::{
    AnyElement, Context, IntoElement as _, ParentElement as _, SharedString, Styled as _, Window,
    div,
};

use super::Shell;
use crate::{
    components::{ActionButton, ButtonKind, Dialog},
    model::Transfers,
    strings, theme,
};

/// The tab the question is about.
pub(super) struct Closing {
    tab: u64,
    body: SharedString,
}

impl Shell {
    /// How many transfers would be cancelled with the tab: those of its server, if no other
    /// tab has it.
    fn lost_transfers(&self, index: usize, cx: &Context<Self>) -> usize {
        let Some(server) = self.tabs.list[index].session.read(cx).chosen() else {
            return 0;
        };
        let holds = |tab: &&super::tabs::Tab| tab.session.read(cx).chosen() == Some(server);
        if self.tabs.list.iter().filter(holds).count() > 1 {
            return 0;
        }
        self.transfers.read(cx).active_for(server)
    }

    /// Closes a tab, after asking if something is under way in it.
    pub(super) fn close_tab(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(tab) = self.tabs.list.get(index) else {
            return;
        };
        let id = tab.id;
        let changing = tab.files.read(cx).is_changing();
        let transfers = self.lost_transfers(index, cx);
        let mut reasons = Vec::new();
        if transfers > 0 {
            reasons.push(strings::close_while_transferring(transfers));
        }
        if changing {
            reasons.push(strings::CLOSE_WHILE_CHANGING.to_owned());
        }
        if reasons.is_empty() {
            return self.finish_close(index, window, cx);
        }
        self.closing = Some(Closing {
            tab: id,
            body: reasons.join(" ").into(),
        });
        let focus = self.closing_focus.clone();
        // After this frame, so that the dialog is there to take the keyboard.
        window.defer(cx, move |window, cx| focus.focus(window, cx));
        cx.notify();
    }

    fn finish_close(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let server = self.tabs.list[index].session.read(cx).chosen().cloned();
        let lost = self.lost_transfers(index, cx) > 0;
        if let Some(server) = server.filter(|_| lost) {
            self.transfers.update(cx, |transfers: &mut Transfers, cx| {
                transfers.cancel_for(&server, cx);
            });
        }
        self.drop_tab(index, window, cx);
    }

    /// The answer to the question.
    fn answer_close(&mut self, close: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(closing) = self.closing.take() else {
            return;
        };
        if let Some(index) = self.tabs.position(closing.tab).filter(|_| close) {
            self.finish_close(index, window, cx);
        } else {
            let files = &self.tabs.front().files;
            files.update(cx, |files, cx| files.take_keyboard(window, cx));
        }
        cx.notify();
    }

    /// The dialog, while a tab waits to be closed.
    pub(super) fn closing_dialog(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let closing = self.closing.as_ref()?;
        let index = self.tabs.position(closing.tab)?;
        let title = strings::close_title(&self.tab_name(index, cx));
        let body = div()
            .text_color(theme::current(cx).colors.muted)
            .child(closing.body.clone());
        let confirm = ActionButton::new("dialog-confirm", strings::CLOSE_TAB, ButtonKind::Danger)
            .on_click(cx.listener(|this, _, window, cx| this.answer_close(true, window, cx)));
        let cancel = ActionButton::new("dialog-cancel", strings::CANCEL, ButtonKind::Secondary)
            .on_click(cx.listener(|this, _, window, cx| this.answer_close(false, window, cx)));
        let view = cx.entity();
        let dialog = Dialog::new(title, &self.closing_focus, move |window, cx| {
            view.update(cx, |this, cx| this.answer_close(false, window, cx));
        });
        Some(
            dialog
                .child(body)
                .buttons([confirm, cancel])
                .into_any_element(),
        )
    }
}
