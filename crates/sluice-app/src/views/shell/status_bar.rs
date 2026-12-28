//! The last line of the window: the connection, the folders and what is under way.

use gpui_kit::{
    AnyElement, App, Context, Div, InteractiveElement as _, IntoElement as _, ParentElement as _,
    Rgba, Role, Stateful, StatefulInteractiveElement as _, Styled as _, base::TestSupportExt as _,
    div, prelude::FluentBuilder as _, px,
};
use sluice_core::{Protocol, TimeLeft};

use super::{Shell, queue};
use crate::{
    components::{connection_dot, live_chip, root_known, told},
    format,
    model::Phase,
    strings, theme,
};

/// One piece of the status bar.
pub(super) fn part() -> Div {
    div()
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap(px(8.))
        .px(px(10.))
}

/// How safe the way to the server is.
fn safety(protocol: Protocol, bad: Rgba) -> Stateful<Div> {
    let text = match protocol {
        Protocol::Sftp => strings::SAFE_SFTP,
        Protocol::Ftps => strings::SAFE_FTPS,
        Protocol::Ftp => strings::HOW_FTP,
    };
    told(part().id("safety"), text)
        .when(protocol == Protocol::Ftp, |this| this.text_color(bad))
        .child(text)
}

/// A piece that gives its room away before any other when the window is narrow.
fn yielding() -> Div {
    part().flex_shrink(100.).min_w_0().overflow_hidden()
}

impl Shell {
    pub(super) fn status_bar(&self, cx: &mut Context<Self>) -> AnyElement {
        let colors = &theme::current(cx).colors;
        let (muted, bad) = (colors.muted, colors.bad);
        let session = self.tabs.front().session.read(cx);
        let live = session.is_live();
        let server = session.server(cx).filter(|_| live);
        let text = match (session.phase(), server) {
            (_, Some(server)) => session.jump_host().map_or_else(
                || strings::connected_to(&server.host),
                |jump| strings::connected_via(&server.host, jump),
            ),
            (Phase::Connecting, _) => strings::CONNECTING.into(),
            _ => strings::NOT_CONNECTED.into(),
        };
        let how = server.map(|server| safety(server.protocol, bad));
        let words = div()
            .id("connection-status")
            .test_support()
            .role(Role::Status)
            .aria_label(text.clone())
            .child(text);
        let chip = server
            .is_some_and(|server| server.production)
            .then(|| live_chip("status-live", cx));
        let connection = part()
            .child(connection_dot(live, cx))
            .child(words)
            .children(chip);
        let known = self.root_status(cx);
        let edit = self.edit_status(cx);
        let editor = self.editor_status(cx);
        // What the editor has matters more than how the folders stand.
        let folders = if self.shows_files(cx) && edit.is_none() && editor.is_none() {
            let files = &self.tabs.front().files;
            files.update(cx, |files, cx| files.status(cx))
        } else {
            Vec::new()
        };
        let saving = self.save_status(cx);
        let follower = self.follower_status(cx);
        let running = self.transfer_status(cx);
        let waiting = self.login_status(cx);
        div()
            .h(px(30.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .px(px(8.))
            .text_size(px(12.))
            .text_color(muted)
            .child(connection)
            .children(how)
            .children(known)
            .child(yielding().children(folders))
            .children(edit)
            .children(saving)
            .child(div().flex_1())
            .children(editor)
            .children(follower)
            .children(running)
            .children(waiting)
            .into_any_element()
    }

    /// Says that the password for `sudo` is kept, while it is.
    fn root_status(&self, cx: &App) -> Option<AnyElement> {
        let session = self.tabs.front().session.read(cx);
        let kept = matches!(session.phase(), Phase::Connected(files)
            if session.is_live() && files.knows_root_password());
        kept.then(|| {
            part()
                .child(root_known("status-root", cx))
                .into_any_element()
        })
    }

    /// What is under way, how fast and for how long.
    fn transfer_status(&self, cx: &App) -> Option<AnyElement> {
        let transfers = self.transfers.read(cx);
        // What waits for a login is not under way.
        let active = transfers.active() - transfers.awaiting_login();
        let pace = transfers.pace();
        let speed = pace.speed.map(format::speed);
        let left = pace.left.map(TimeLeft::of);
        let text = strings::under_way(active, speed.as_deref(), left);
        (active > 0).then(|| {
            part()
                .id("transfer-status")
                .test_support()
                .role(Role::Status)
                .aria_label(text.clone())
                .child(text)
                .into_any_element()
        })
    }

    /// What waits for the user to log in again, with the button for it.
    fn login_status(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let transfers = self.transfers.read(cx);
        let server = transfers.login_needed()?.clone();
        let text = strings::awaiting_login(transfers.awaiting_login());
        let color = theme::current(cx).colors.status_changed;
        let log_in = queue::tool("status-log-in", strings::LOG_IN.get()).on_click(
            cx.listener(move |this, _, window, cx| this.log_in_again(&server, window, cx)),
        );
        let words = div()
            .id("login-status")
            .test_support()
            .role(Role::Status)
            .aria_label(text.clone())
            .text_color(color)
            .child(text);
        Some(part().child(words).child(log_in).into_any_element())
    }
}
