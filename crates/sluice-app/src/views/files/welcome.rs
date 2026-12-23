//! The server side while nothing is connected: the ways to connect.

use gpui_kit::{
    AnyElement, App, Context, ElementId, InteractiveElement as _, IntoElement as _,
    ParentElement as _, StatefulInteractiveElement as _, Styled as _, div, px,
};
use sluice_core::ServerId;

use super::{
    column::ColumnView,
    side::{Request, Side},
};
use crate::{
    components::{ActionButton, ButtonKind, notice},
    model::{Phase, Session},
    strings, theme,
};

/// Width of the column of server buttons, unless a name needs more.
const BUTTONS_WIDTH: f32 = 180.;

impl ColumnView {
    /// Whether the server side shows the ways to connect instead of a list.
    pub(super) fn offers_connections(&self, cx: &App) -> bool {
        self.side == Side::Remote && matches!(self.session.read(cx).phase(), Phase::Idle)
    }

    fn connect_button(
        id: impl Into<ElementId>,
        label: String,
        server: ServerId,
        cx: &mut Context<Self>,
    ) -> ActionButton {
        ActionButton::new(id, label, ButtonKind::Secondary).on_click(cx.listener(
            move |this, _, _, cx| {
                this.session.update(cx, |session: &mut Session, cx| {
                    session.connect(server.clone(), cx);
                });
            },
        ))
    }

    /// The server that was left, or else all of them.
    pub(super) fn welcome(&self, cx: &mut Context<Self>) -> AnyElement {
        if let Some(server) = self.session.read(cx).server(cx) {
            let (id, name) = (server.id.clone(), server.name.clone());
            let again = strings::connect_to(&name);
            let button = Self::connect_button("connect-again", again, id, cx);
            let button = Some(button.into_any_element());
            return notice(strings::NOT_CONNECTED, false, button, cx);
        }
        let servers = self.catalog.read(cx).servers().to_vec();
        if servers.is_empty() {
            let add = ActionButton::new("welcome-new", strings::NEW_SERVER, ButtonKind::Secondary)
                .on_click(cx.listener(|_, _, _, cx| cx.emit(Request::NewServer)));
            return notice(strings::NO_SERVERS, false, Some(add.into_any_element()), cx);
        }
        let buttons: Vec<_> = servers
            .into_iter()
            .enumerate()
            .map(|(index, server)| {
                Self::connect_button(("server", index), server.name, server.id, cx)
            })
            .collect();
        let muted = theme::current(cx).colors.muted;
        let ways = div()
            .min_w(px(BUTTONS_WIDTH))
            .flex()
            .flex_col()
            .gap(px(6.))
            .children(buttons);
        // Scrolls when there are more servers than the column is high.
        let centered = div()
            .w_full()
            .min_h_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(10.))
            .py(px(20.))
            .child(div().text_color(muted).child(strings::CHOOSE_CONNECTION))
            .child(ways);
        div()
            .id("welcome")
            .size_full()
            .overflow_y_scroll()
            .child(centered)
            .into_any_element()
    }
}
