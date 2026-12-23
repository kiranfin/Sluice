//! The toolbar below the title line.

use gpui_kit::{
    AnyElement, App, Context, IntoElement as _, ParentElement as _, Pixels, Styled as _, Window,
    div, px,
};

use super::{Page, Shell};
use crate::{
    components::{ToolButton, search_button, tool_separator},
    strings,
    views::{files::Command, keys::Action},
};

/// Below this window width the less used tools lose their labels, so that the search fits.
const LABELS_FROM: f32 = 1440.;
/// The transfers are named only from here: the mockup has no such button to make room for.
const TRANSFERS_LABEL_FROM: f32 = 1600.;

impl Shell {
    /// Whether the file lists are on screen, and not a question about the server.
    pub(super) fn shows_files(&self, cx: &App) -> bool {
        let asking = self.tabs.front().session.read(cx).awaits_user();
        self.page == Page::Files && !asking && !self.managing
    }

    pub(super) fn can(&self, command: Command, cx: &App) -> bool {
        self.shows_files(cx) && self.tabs.front().files.read(cx).can(command, cx)
    }

    fn tool(&self, command: Command, cx: &mut Context<Self>) -> ToolButton {
        let run = cx.listener(move |this, _, window, cx| {
            let files = &this.tabs.front().files;
            files.update(cx, |files, cx| files.run(command, window, cx));
        });
        ToolButton::new(command.id(), command.icon(), command.label(), run)
            .keys(command.written(cx))
            .enabled(self.can(command, cx))
    }

    /// What stands at the right end: the transfers and the search.
    fn end_tools(&self, width: Pixels, cx: &mut Context<Self>) -> (ToolButton, AnyElement) {
        let queue = ToolButton::new(
            "queue",
            "transfers",
            strings::TRANSFERS,
            cx.listener(|this, _, window, cx| this.toggle_queue(window, cx)),
        )
        .switched_on(self.queue_shown(cx))
        .enabled(self.page == Page::Files)
        .icon_only(width < px(TRANSFERS_LABEL_FROM));
        let search = search_button(
            "nav-search",
            strings::SEARCH,
            Action::Search.written(cx),
            cx.listener(|this, _, window, cx| this.open_search(window, cx)),
        );
        (queue, search)
    }

    pub(super) fn toolbar(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let width = window.viewport_size().width;
        let narrow = width < px(LABELS_FROM);
        let servers = ToolButton::new(
            "nav-servers",
            "server",
            strings::SERVER,
            cx.listener(|this, _, window, cx| this.manage_chosen(window, cx)),
        )
        .keys(Action::Servers.written(cx))
        .switched_on(self.managing);
        let pending = self.tabs.front().files.read(cx).pending_count(cx);
        let upload_all = self.tool(Command::UploadAll, cx).main(pending);
        let send = [Command::Upload, Command::Download].map(|command| self.tool(command, cx));
        let change = [
            Command::Edit,
            Command::Rename,
            Command::Delete,
            Command::NewFolder,
            Command::Refresh,
        ]
        .map(|command| self.tool(command, cx).icon_only(narrow));
        let terminal = ToolButton::new(
            "nav-terminal",
            "term",
            strings::TERMINAL,
            cx.listener(|this, _, window, cx| this.toggle_terminal(window, cx)),
        )
        .keys(Action::Terminal.written(cx))
        .switched_on(self.terminal_shown(cx))
        .enabled(self.can_terminal(cx));
        let (queue, search) = self.end_tools(width, cx);
        div()
            .h(px(42.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap(px(3.))
            .px(px(12.))
            .pb(px(6.))
            .child(servers)
            .child(tool_separator(cx))
            .child(upload_all)
            .children(send)
            .child(tool_separator(cx))
            .children(change)
            .children(self.offers_terminal(cx).then_some(terminal))
            .child(div().flex_1())
            .child(queue)
            .child(search)
            .into_any_element()
    }
}
