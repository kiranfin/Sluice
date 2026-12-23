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
        let servers = self.catalog.read(cx).servers().to_vec();
        servers
            .into_iter()
            .enumerate()
            .map(|(index, server)| {
                let chosen = self.chosen_in_front(&server.id, cx);
                let live = self.tabs.list.iter().any(|tab| {
                    let session = tab.session.read(cx);
                    session.chosen() == Some(&server.id)
                        && matches!(session.phase(), Phase::Connected(_))
                });
                let mark = server_icon(server.color, cx);
                let (id, menu_id) = (server.id.clone(), server.id);
                let open = cx.listener(move |this, _, window, cx| {
                    this.connect(id.clone(), false, window, cx);
                });
                let view = cx.entity();
                NavEntry::new(("nav-server", index), mark, server.name, open)
                    .current(chosen && self.page == Page::Files)
                    .connected(live)
                    .on_menu(move |position, window, cx| {
                        view.update(cx, |this, cx| {
                            this.open_server_menu(&menu_id, position, window, cx);
                        });
                    })
            })
            .collect()
    }

    pub(super) fn sidebar(&self, cx: &mut Context<Self>) -> AnyElement {
        let muted = theme::current(cx).colors.muted;
        let add = IconButton::new(
            "new-server",
            "plus",
            strings::NEW_SERVER,
            cx.listener(|this, _, window, cx| this.manage(None, window, cx)),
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
