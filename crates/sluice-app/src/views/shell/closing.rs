//! Closing and disconnecting a tab, and the question before something would be lost with it.

use gpui_kit::{
    AnyElement, Context, IntoElement as _, ParentElement as _, SharedString, Styled as _, Window,
    div,
};
use sluice_core::ServerId;

use super::Shell;
use crate::{
    components::{ActionButton, ButtonKind, Dialog},
    model::{Edit, Phase, Session, Transfers},
    strings, theme,
};

/// What the user does with a tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Leave {
    Close,
    Disconnect,
}

/// The tab the question is about.
pub(super) struct Closing {
    tab: u64,
    how: Leave,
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

    /// The server of a tab whose edits end with it, because no other tab is connected to it.
    fn edited_alone(&self, index: usize, cx: &Context<Self>) -> Option<ServerId> {
        let server = self.tabs.list[index].session.read(cx).chosen()?.clone();
        let other = self.tabs.list.iter().enumerate().any(|(at, tab)| {
            let session = tab.session.read(cx);
            at != index
                && session.chosen() == Some(&server)
                && matches!(session.phase(), Phase::Connected(_))
        });
        (!other).then_some(server)
    }

    /// Why the user is asked before this is done.
    fn reasons(&self, index: usize, how: Leave, cx: &Context<Self>) -> Vec<String> {
        let mut reasons = Vec::new();
        if how == Leave::Close {
            let transfers = self.lost_transfers(index, cx);
            if transfers > 0 {
                reasons.push(strings::close_while_transferring(transfers));
            }
            if self.tabs.list[index].files.read(cx).is_changing() {
                reasons.push(strings::CLOSE_WHILE_CHANGING.to_owned());
            }
        }
        if let Some(server) = self.edited_alone(index, cx) {
            let edits = self.edits.read(cx);
            let names: Vec<&str> = edits.open_on(&server).map(Edit::name).collect();
            if !names.is_empty() {
                reasons.push(strings::leave_while_editing(&names));
            }
        }
        reasons
    }

    /// Closes or disconnects a tab, after asking if something is under way in it.
    pub(super) fn leave(
        &mut self,
        index: usize,
        how: Leave,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(tab) = self.tabs.list.get(index) else {
            return;
        };
        let id = tab.id;
        let reasons = self.reasons(index, how, cx);
        if reasons.is_empty() {
            return self.finish_leave(index, how, window, cx);
        }
        self.closing = Some(Closing {
            tab: id,
            how,
            body: reasons.join(" ").into(),
        });
        let focus = self.closing_focus.clone();
        // After this frame, so that the dialog is there to take the keyboard.
        window.defer(cx, move |window, cx| focus.focus(window, cx));
        cx.notify();
    }

    /// Gives up the connection of a tab without asking.
    pub(super) fn disconnect_tab(&mut self, id: u64, cx: &mut Context<Self>) {
        if let Some(index) = self.tabs.position(id) {
            self.end_edits(index, cx);
            let session = &self.tabs.list[index].session;
            session.update(cx, Session::disconnect);
        }
        cx.notify();
    }

    fn end_edits(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(server) = self.edited_alone(index, cx) {
            self.edits
                .update(cx, |edits, cx| edits.end_for(&server, cx));
        }
    }

    fn finish_leave(
        &mut self,
        index: usize,
        how: Leave,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if how == Leave::Disconnect {
            return self.disconnect_tab(self.tabs.list[index].id, cx);
        }
        let server = self.tabs.list[index].session.read(cx).chosen().cloned();
        let lost = self.lost_transfers(index, cx) > 0;
        if let Some(server) = server.filter(|_| lost) {
            self.transfers.update(cx, |transfers: &mut Transfers, cx| {
                transfers.cancel_for(&server, cx);
            });
        }
        self.end_edits(index, cx);
        self.drop_tab(index, window, cx);
    }

    /// The answer to the question.
    fn answer_close(&mut self, yes: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(closing) = self.closing.take() else {
            return;
        };
        if let Some(index) = self.tabs.position(closing.tab).filter(|_| yes) {
            self.finish_leave(index, closing.how, window, cx);
        }
        // Closing a tab has moved the keyboard already; otherwise it goes back.
        if !yes || closing.how == Leave::Disconnect {
            let files = &self.tabs.front().files;
            files.update(cx, |files, cx| files.take_keyboard(window, cx));
        }
        cx.notify();
    }

    /// The dialog, while a tab waits to be closed or disconnected.
    pub(super) fn closing_dialog(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let closing = self.closing.as_ref()?;
        let index = self.tabs.position(closing.tab)?;
        let name = self.tab_name(index, cx);
        let (title, label) = match closing.how {
            Leave::Close => (strings::close_title(&name), strings::CLOSE_TAB),
            Leave::Disconnect => (strings::disconnect_title(&name), strings::DISCONNECT),
        };
        let body = div()
            .text_color(theme::current(cx).colors.muted)
            .child(closing.body.clone());
        let confirm = ActionButton::new("dialog-confirm", label, ButtonKind::Danger)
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
