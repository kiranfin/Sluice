//! All saved servers on the left, and the offer to import more.

use gpui_kit::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, div, px,
};
use jiff::tz::TimeZone;
use sluice_core::{Login, Protocol, ServerProfile};

use super::{Servers, ServersEvent};
use crate::{
    components::{ActionButton, ButtonKind, ServerRow, ServerSummary, notice, server_icon},
    format, strings, theme,
};

fn how(server: &ServerProfile) -> &'static str {
    match (server.protocol, &server.login) {
        (Protocol::Ftps, _) => strings::HOW_FTPS,
        (Protocol::Ftp, _) => strings::HOW_FTP,
        (Protocol::Sftp, Login::Password) => strings::HOW_PASSWORD,
        (Protocol::Sftp, Login::KeyFile { .. }) => strings::HOW_KEY,
        (Protocol::Sftp, Login::Ask) => strings::HOW_ASK,
    }
}

impl Servers {
    fn row(index: usize, server: &ServerProfile, cx: &mut Context<Self>) -> ServerRow {
        let (now, zone) = (crate::model::now(), TimeZone::system());
        let summary = ServerSummary {
            name: server.name.clone().into(),
            address: server.address().into(),
            how: how(server).into(),
            unsafe_protocol: server.protocol == Protocol::Ftp,
            last: server.last_connected.map_or_else(
                || strings::NEVER.into(),
                |time| format::date(time, now, &zone).into(),
            ),
        };
        let mark = server_icon(server.color, cx);
        let (connect, edit) = (server.id.clone(), server.id.clone());
        ServerRow::new(
            index,
            mark,
            summary,
            cx.listener(move |_, _, _, cx| cx.emit(ServersEvent::Connect(connect.clone()))),
            cx.listener(move |this, _, window, cx| this.edit(&edit, window, cx)),
        )
    }

    fn import_banner(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let c = theme::current(cx).colors.clone();
        let banner = div()
            .flex_shrink_0()
            .mt(px(6.))
            .pl(px(14.))
            .pr(px(10.))
            .py(px(10.))
            .rounded(px(8.))
            .bg(c.control)
            .flex()
            .items_center()
            .gap(px(14.));
        if self.filezilla_failed {
            let text = div().text_color(c.bad).child(strings::IMPORT_FAILED);
            return Some(banner.child(text).into_any_element());
        }
        let count = self.new_in_filezilla(cx).len();
        if count == 0 {
            return None;
        }
        let text = div()
            .flex_1()
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(strings::found_in_filezilla(count)),
            )
            .child(div().text_color(c.muted).child(strings::YOU_DECIDE));
        let pick = ActionButton::new("pick-import", strings::PICK, ButtonKind::Primary)
            .on_click(cx.listener(|this, _, window, cx| this.open_import(window, cx)));
        Some(banner.child(text).child(pick).into_any_element())
    }

    pub(super) fn list(&self, cx: &mut Context<Self>) -> AnyElement {
        let c = theme::current(cx).colors.clone();
        let servers = self.catalog.read(cx).servers().to_vec();
        let rows: Vec<_> = servers
            .iter()
            .enumerate()
            .map(|(index, server)| Self::row(index, server, cx))
            .collect();
        let empty = rows.is_empty().then(|| {
            div()
                .h(px(120.))
                .child(notice(strings::NO_SERVERS, false, None, cx))
        });
        div()
            .size_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .rounded(px(11.))
            .bg(c.panel)
            .p(px(8.))
            .child(
                div()
                    .id("servers")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .children(empty)
                    .children(rows),
            )
            .children(self.import_banner(cx))
            .into_any_element()
    }
}
