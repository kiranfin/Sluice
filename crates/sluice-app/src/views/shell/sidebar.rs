//! The saved servers on the left, as a list with names or as a narrow rail of icons.

use gpui_kit::{
    AnyElement, App, Context, Div, FocusHandle, InteractiveElement as _, IntoElement as _,
    ParentElement as _, Role, ScrollHandle, StatefulInteractiveElement as _, Styled as _, Window,
    base::TestSupportExt as _, div, px,
};
use sluice_core::{ServerId, ServerProfile};

use super::Shell;
use crate::components::{GUTTER, Scrolled};
use crate::{
    components::{IconButton, NavEntry, group_divider, server_icon},
    model::Phase,
    strings, theme,
    views::{
        areas,
        grouped::{ServerLine, server_lines},
        keys::{self, Action},
    },
};

/// Width with names and width of the rail.
const WIDTH: f32 = 184.;
const RAIL_WIDTH: f32 = 48.;

/// What the list keeps for the keyboard.
pub(super) struct Sidebar {
    pub(super) focus: FocusHandle,
    pub(super) scroll: ScrollHandle,
    /// The server the keys have moved to.
    pub(super) cursor: Option<ServerId>,
}

impl Sidebar {
    pub(super) fn new(cx: &mut App) -> Self {
        Self {
            focus: areas::stop(areas::SIDEBAR, cx),
            scroll: ScrollHandle::new(),
            cursor: None,
        }
    }
}

impl Shell {
    pub(super) fn toggle_sidebar_narrow(&mut self, cx: &mut Context<Self>) {
        self.catalog.update(cx, |catalog, cx| {
            let narrow = !catalog.settings().layout.sidebar_narrow;
            catalog.change_settings(|settings| settings.layout.sidebar_narrow = narrow, cx);
        });
    }

    /// Puts a duplicate of the server `id` into the server management.
    pub(super) fn duplicate_server(
        &mut self,
        id: &ServerId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.managing = true;
        self.servers
            .update(cx, |servers, cx| servers.open_copy(id, window, cx));
        cx.notify();
    }

    /// Whether any tab is connected to the server `id`.
    pub(super) fn connected(&self, id: &ServerId, cx: &App) -> bool {
        self.tabs.list.iter().any(|tab| {
            let session = tab.session.read(cx);
            session.chosen() == Some(id) && matches!(session.phase(), Phase::Connected(_))
        })
    }

    fn server_entries(
        &self,
        narrow: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let keys = self.sidebar.focus.is_focused(window) && window.last_input_was_keyboard();
        let ringed = keys.then(|| self.sidebar_cursor(cx)).flatten();
        let stays = |server: &ServerProfile| self.connected(&server.id, cx);
        // The narrow rail has no headings to open a folded group with.
        let lines = server_lines(&self.catalog, "nav-group", !narrow, stays, cx);
        lines
            .into_iter()
            .map(|line| match line {
                ServerLine::Group(heading) => heading.into_any_element(),
                ServerLine::Divider => group_divider(cx).into_any_element(),
                ServerLine::Server(index, server, indented) => {
                    let on_it = ringed.as_ref() == Some(&server.id);
                    let entry = self.server_entry(index, *server, narrow, cx).listed(on_it);
                    entry.indented(indented).into_any_element()
                }
            })
            .collect()
    }

    fn server_entry(
        &self,
        index: usize,
        server: ServerProfile,
        narrow: bool,
        cx: &mut Context<Self>,
    ) -> NavEntry {
        let chosen = self.chosen_in_front(&server.id, cx);
        let live = self.tabs.list.iter().any(|tab| {
            let session = tab.session.read(cx);
            session.chosen() == Some(&server.id) && session.is_live()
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
            .production(server.production)
            .connected(live)
            .on_menu(move |position, window, cx| {
                view.update(cx, |this, cx| {
                    this.open_server_menu(&menu_id, position, window, cx);
                });
            })
    }

    /// The buttons that fold the list and add a server.
    fn sidebar_tools(narrow: bool, cx: &mut Context<Self>) -> [IconButton; 2] {
        let (icon, label) = if narrow {
            ("expand", strings::EXPAND_SIDEBAR)
        } else {
            ("collapse", strings::COLLAPSE_SIDEBAR)
        };
        let label = keys::keyed(label, Action::Sidebar.written(cx));
        let new = keys::keyed(strings::NEW_SERVER, Action::NewServer.written(cx));
        let fold = IconButton::new(
            "fold-sidebar",
            icon,
            label,
            cx.listener(|this, _, _, cx| this.toggle_sidebar_narrow(cx)),
        );
        let add = IconButton::new(
            "new-server",
            "plus",
            new,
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
            .child(strings::SERVERS)
            .child(div().flex().children(tools))
    }

    pub(super) fn sidebar(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let narrow = self.catalog.read(cx).settings().layout.sidebar_narrow;
        let column = div()
            .flex()
            .flex_col()
            .gap(px(1.))
            .pl(px(8.))
            .pr(px(GUTTER))
            .children(self.server_entries(narrow, window, cx));
        let entries = Scrolled::tracked("nav", column, &self.sidebar.scroll)
            .flex_1()
            .min_h_0();
        // One stop of the keyboard, which a screen reader knows by the name of the list.
        let servers = div()
            .id("server-list")
            .role(Role::Group)
            .aria_label(strings::SERVERS.get())
            .track_focus(&self.sidebar.focus)
            .on_key_down(cx.listener(Self::sidebar_key))
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(entries);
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
