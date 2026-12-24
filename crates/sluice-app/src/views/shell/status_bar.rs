//! The last line of the window: the connection, the folders and what is under way.

use gpui_kit::{
    AnyElement, App, Context, Div, InteractiveElement as _, IntoElement as _, ParentElement as _,
    Role, StatefulInteractiveElement as _, Styled as _, base::TestSupportExt as _, div, px,
};
use sluice_core::{Protocol, TimeLeft};

use super::Shell;
use crate::{components::connection_dot, format, model::Phase, strings, theme};

fn part() -> Div {
    div()
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap(px(8.))
        .px(px(10.))
}

impl Shell {
    pub(super) fn status_bar(&self, cx: &mut Context<Self>) -> AnyElement {
        let colors = &theme::current(cx).colors;
        let (muted, bad) = (colors.muted, colors.bad);
        let session = self.tabs.front().session.read(cx);
        let live = matches!(session.phase(), Phase::Connected(_));
        let server = session.server(cx).filter(|_| live);
        let text = match (session.phase(), server) {
            (_, Some(server)) => strings::connected_to(&server.host),
            (Phase::Connecting, _) => strings::CONNECTING.to_owned(),
            _ => strings::NOT_CONNECTED.to_owned(),
        };
        let how = server.map(|server| match server.protocol {
            Protocol::Sftp => part().child(strings::SAFE_SFTP),
            Protocol::Ftps => part().child(strings::SAFE_FTPS),
            Protocol::Ftp => part().text_color(bad).child(strings::HOW_FTP),
        });
        let connection = part().child(connection_dot(live, cx)).child(text);
        let edit = self.edit_status(cx);
        // What the editor has matters more than how the folders stand.
        let folders = if self.shows_files(cx) && edit.is_none() {
            let files = &self.tabs.front().files;
            files.update(cx, |files, cx| files.status(cx))
        } else {
            Vec::new()
        };
        let running = self.transfer_status(cx);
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
            .child(part().children(folders))
            .children(edit)
            .child(div().flex_1())
            .children(running)
            .into_any_element()
    }

    /// What is under way, how fast and for how long.
    fn transfer_status(&self, cx: &App) -> Option<AnyElement> {
        let transfers = self.transfers.read(cx);
        let (active, pace) = (transfers.active(), transfers.pace());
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
}
