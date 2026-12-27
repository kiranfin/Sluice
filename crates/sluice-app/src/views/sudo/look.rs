//! How the window of `sudo` looks, when it asks for the password and when nothing helps.

use gpui_kit::{
    AnyElement, App, Context, InteractiveElement as _, IntoElement as _, ParentElement as _,
    Styled as _, Window, base::TestSupportExt as _, div,
};
use sluice_remote::NoRoot;

use super::SudoDialog;
use crate::{
    components::{ActionButton, ButtonKind, Dialog, TextField, said, told},
    model::{SudoAsk, SudoProblem},
    strings, theme,
};

impl SudoDialog {
    pub(super) fn draw(&self, ask: &SudoAsk, cx: &mut Context<Self>) -> AnyElement {
        let server = self.catalog.read(cx).server(&ask.server);
        let (name, user, live) = server.map_or_else(
            || (String::new(), String::new(), false),
            |server| (server.name.clone(), server.user.clone(), server.production),
        );
        let view = cx.entity();
        let cancel = move |window: &mut Window, cx: &mut App| {
            view.update(cx, |this, cx| this.cancel(window, cx));
        };
        let dialog = match ask.problem {
            SudoProblem::Password { rejected } => {
                let dialog = Dialog::new(strings::SUDO_TITLE, &self.focus, cancel);
                self.password(dialog, (&name, &user), rejected, cx)
            }
            SudoProblem::Unusable(reason) => {
                let dialog = Dialog::new(strings::NO_ROOT_TITLE, &self.focus, cancel);
                Self::unusable(dialog, (&name, &user), reason, cx)
            }
        };
        dialog.live(live).into_any_element()
    }

    fn password(
        &self,
        dialog: Dialog,
        (server, user): (&str, &str),
        rejected: bool,
        cx: &mut Context<Self>,
    ) -> Dialog {
        let colors = theme::current(cx).colors.clone();
        let confirm = ActionButton::new("dialog-confirm", strings::SUDO_GO_ON, ButtonKind::Primary)
            .on_click(cx.listener(|this, _, window, cx| this.submit(window, cx)));
        let cancel = ActionButton::new("dialog-cancel", strings::CANCEL, ButtonKind::Secondary)
            .on_click(cx.listener(|this, _, window, cx| this.cancel(window, cx)));
        let dialog = dialog
            .child(said(strings::sudo_lead(server, user)))
            .child(TextField::new(
                "sudo-secret",
                strings::PASSWORD,
                &self.field,
            ));
        let dialog = if rejected {
            let wrong = told(div().id("sudo-wrong"), strings::SUDO_WRONG).text_color(colors.bad);
            dialog.child(wrong.child(strings::SUDO_WRONG).test_support())
        } else {
            dialog
        };
        dialog
            .child(said(strings::SUDO_KEPT).text_color(colors.muted))
            .buttons([confirm, cancel])
    }

    fn unusable(
        dialog: Dialog,
        (server, user): (&str, &str),
        reason: NoRoot,
        cx: &mut Context<Self>,
    ) -> Dialog {
        let muted = theme::current(cx).colors.muted;
        let by_terminal = matches!(reason, NoRoot::NeedsTerminal | NoRoot::Unanswered);
        let kind = if by_terminal {
            ButtonKind::Secondary
        } else {
            ButtonKind::Primary
        };
        let close = ActionButton::new("dialog-cancel", strings::CLOSE, kind)
            .on_click(cx.listener(|this, _, window, cx| this.cancel(window, cx)));
        let terminal = by_terminal.then(|| {
            ActionButton::new(
                "dialog-confirm",
                strings::OPEN_TERMINAL,
                ButtonKind::Primary,
            )
            .on_click(cx.listener(|this, _, window, cx| this.give_way_to_terminal(window, cx)))
        });
        dialog
            .child(said(strings::no_root_lead(reason, server, user)))
            .child(said(strings::no_root_hint(reason)).text_color(muted))
            .buttons(terminal.into_iter().chain([close]))
    }
}
