//! The saved servers on the left.

use gpui_kit::{
    AnyElement, Context, InteractiveElement as _, IntoElement as _, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, div, px,
};

use super::{Page, Shell};
use crate::{
    components::{IconButton, NavEntry, server_icon},
    model::Phase,
    strings, theme,
};

impl Shell {
    fn server_entries(&self, cx: &mut Context<Self>) -> Vec<NavEntry> {
        let live = matches!(self.session.read(cx).phase(), Phase::Connected(_));
        let servers = self.catalog.read(cx).servers().to_vec();
        servers
            .into_iter()
            .enumerate()
            .map(|(index, server)| {
                let chosen = self.connected_to(&server.id, cx);
                let mark = server_icon(server.color, cx);
                let open = cx.listener(move |this, _, _, cx| this.connect(server.id.clone(), cx));
                NavEntry::new(("nav-server", index), mark, server.name, open)
                    .current(chosen && self.page == Page::Files)
                    .connected(chosen && live)
            })
            .collect()
    }

    pub(super) fn sidebar(&self, cx: &mut Context<Self>) -> AnyElement {
        let muted = theme::current(cx).colors.muted;
        let add = IconButton::new(
            "new-server",
            "plus",
            strings::NEW_CONNECTION,
            cx.listener(|this, _, _, cx| this.show(Page::Servers, cx)),
        );
        let caption = div()
            .h(px(32.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_between()
            .pl(px(18.))
            .pr(px(8.))
            .text_size(px(12.))
            .text_color(muted)
            .child(strings::SERVER)
            .child(add);
        let servers = div()
            .id("nav")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(px(1.))
            .px(px(8.))
            .children(self.server_entries(cx));
        div()
            .id("sidebar")
            .w(px(184.))
            .flex_shrink_0()
            .flex()
            .flex_col()
            .child(caption)
            .child(servers)
            .into_any_element()
    }
}
