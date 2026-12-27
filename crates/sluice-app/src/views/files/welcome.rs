//! The server side while nothing is connected: the ways to connect.

use gpui_kit::{
    AnyElement, App, Context, ElementId, InteractiveElement as _, IntoElement as _,
    ParentElement as _, StatefulInteractiveElement as _, Styled as _, base::TestSupportExt as _,
    div, px,
};
use sluice_core::ServerId;

use super::{
    column::ColumnView,
    side::{Request, Side},
};
use crate::{
    components::{ActionButton, ButtonKind, logo, notice},
    model::Phase,
    strings, theme,
};

/// Width of the column of server buttons, unless a name needs more.
const BUTTONS_WIDTH: f32 = 180.;
/// The logo that greets before the first server is saved.
const LOGO_SIZE: f32 = 56.;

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
        ActionButton::new(id, label, ButtonKind::Secondary)
            .on_click(cx.listener(move |_, _, _, cx| cx.emit(Request::Connect(server.clone()))))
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
            return Self::first_server(cx);
        }
        let buttons: Vec<_> = servers
            .into_iter()
            .enumerate()
            .map(|(index, server)| {
                Self::connect_button(("server", index), server.name, server.id, cx)
            })
            .collect();
        let ways = div()
            .min_w(px(BUTTONS_WIDTH))
            .flex()
            .flex_col()
            .gap(px(6.))
            .children(buttons);
        let choose = words(strings::CHOOSE_CONNECTION.get(), cx);
        centered([choose, ways.into_any_element()])
    }

    /// Before any server is saved: the logo and the way to the first one.
    fn first_server(cx: &mut Context<Self>) -> AnyElement {
        let mark = logo(LOGO_SIZE, cx).id("welcome-logo").test_support();
        let add = ActionButton::new("welcome-new", strings::NEW_SERVER, ButtonKind::Secondary)
            .on_click(cx.listener(|_, _, _, cx| cx.emit(Request::NewServer)));
        centered([
            mark.into_any_element(),
            words(strings::NO_SERVERS.get(), cx),
            add.into_any_element(),
        ])
    }
}

/// A muted line above the ways to connect.
fn words(text: &'static str, cx: &App) -> AnyElement {
    div()
        .px(px(24.))
        .text_center()
        .text_color(theme::current(cx).colors.muted)
        .child(text)
        .into_any_element()
}

/// `parts` below each other in the middle. Scrolls when they are higher than the column.
fn centered(parts: impl IntoIterator<Item = AnyElement>) -> AnyElement {
    let middle = div()
        .w_full()
        .min_h_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(10.))
        .py(px(20.))
        .children(parts);
    div()
        .id("welcome")
        .size_full()
        .overflow_y_scroll()
        .child(middle)
        .into_any_element()
}
