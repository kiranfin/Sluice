//! The saved servers on the left, as a list with names or as a narrow rail of icons.

use gpui_kit::{
    AnyElement, Context, Div, InteractiveElement as _, IntoElement as _, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, base::TestSupportExt as _, div, px,
};

use super::Shell;
use crate::{
    components::{IconButton, NavEntry, server_icon},
    model::Phase,
    strings, theme,
};

/// Width with names and width of the rail.
const WIDTH: f32 = 184.;
const RAIL_WIDTH: f32 = 48.;

impl Shell {
    pub(super) fn toggle_sidebar_narrow(&mut self, cx: &mut Context<Self>) {
        self.catalog.update(cx, |catalog, cx| {
            catalog.change_settings(
                |settings| settings.layout.sidebar_narrow = !settings.layout.sidebar_narrow,
                cx,
            );
        });
    }

    fn server_entries(&self, narrow: bool, cx: &mut Context<Self>) -> Vec<NavEntry> {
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
                let mark = server_icon(server.icon, server.color, cx);
                let (id, menu_id) = (server.id.clone(), server.id);
                let open = cx.listener(move |this, _, window, cx| {
                    this.connect(id.clone(), false, window, cx);
                });
                let view = cx.entity();
                NavEntry::new(("nav-server", index), mark, server.name, open)
                    .icon_only(narrow)
                    .current(chosen)
                    .connected(live)
                    .on_menu(move |position, window, cx| {
                        view.update(cx, |this, cx| {
                            this.open_server_menu(&menu_id, position, window, cx);
                        });
                    })
            })
            .collect()
    }

    /// The buttons that fold the list and add a server.
    fn sidebar_tools(narrow: bool, cx: &mut Context<Self>) -> [IconButton; 2] {
        let (icon, label) = if narrow {
            ("expand", strings::EXPAND_SIDEBAR)
        } else {
            ("collapse", strings::COLLAPSE_SIDEBAR)
        };
        let fold = IconButton::new(
            "fold-sidebar",
            icon,
            label,
            cx.listener(|this, _, _, cx| this.toggle_sidebar_narrow(cx)),
        );
        let add = IconButton::new(
            "new-server",
            "plus",
            strings::NEW_SERVER,
            cx.listener(|this, _, window, cx| this.manage(None, window, cx)),
        );
        [fold, add]
    }

    /// What stands above the servers: their name and the buttons, or only the buttons.
    fn sidebar_caption(narrow: bool, cx: &mut Context<Self>) -> Div {
        let muted = theme::current(cx).colors.muted;
        let tools = Self::sidebar_tools(narrow, cx);
        let caption = div().flex_shrink_0().flex().items_center();
        if narrow {
            return caption.flex_col().gap(px(2.)).pb(px(6.)).children(tools);
        }
        caption
            .h(px(32.))
            .justify_between()
            .pl(px(18.))
            .pr(px(8.))
            .text_size(px(12.))
            .text_color(muted)
            .child(strings::SERVER)
            .child(div().flex().children(tools))
    }

    pub(super) fn sidebar(&self, cx: &mut Context<Self>) -> AnyElement {
        let narrow = self.catalog.read(cx).settings().layout.sidebar_narrow;
        let servers = div()
            .id("nav")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(px(1.))
            .px(px(8.))
            .children(self.server_entries(narrow, cx));
        div()
            .id("sidebar")
            .test_support()
            .w(px(if narrow { RAIL_WIDTH } else { WIDTH }))
            .flex_shrink_0()
            .flex()
            .flex_col()
            .child(Self::sidebar_caption(narrow, cx))
            .child(servers)
            .into_any_element()
    }
}
