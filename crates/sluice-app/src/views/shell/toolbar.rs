//! The toolbar below the title line.

use gpui_kit::{
    AnyElement, App, Context, IntoElement as _, ParentElement as _, Styled as _, Window, div, px,
};

use super::{Page, Shell};
use crate::{
    components::{ToolButton, tool_separator},
    strings,
    views::{
        files::Command,
        keys::{Action, Keys},
    },
};

/// Below this window width the less used tools lose their labels.
const LABELS_FROM: f32 = 1320.;

/// The icon of a command in the toolbar.
fn icon(command: Command) -> &'static str {
    match command {
        Command::UploadAll => "upload-all",
        Command::Upload => "upload",
        Command::Download => "download",
        Command::Edit => "edit",
        Command::Rename => "rename",
        Command::Delete => "trash",
        Command::NewFolder => "new-folder",
        _ => "retry",
    }
}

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
        ToolButton::new(command.id(), icon(command), command.label(), run)
            .keys(command.keys().map(Keys::label))
            .enabled(self.can(command, cx))
    }

    pub(super) fn toolbar(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let narrow = window.viewport_size().width < px(LABELS_FROM);
        let servers = ToolButton::new(
            "nav-servers",
            "server",
            strings::SERVER,
            cx.listener(|this, _, window, cx| this.manage_chosen(window, cx)),
        )
        .keys(Some(Action::Servers.keys().label()))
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
        .keys(Some(Action::Terminal.keys().label()))
        .switched_on(self.terminal_shown(cx))
        .enabled(self.can_terminal(cx));
        let queue = ToolButton::new(
            "queue",
            "transfers",
            strings::TRANSFERS,
            cx.listener(|this, _, window, cx| this.toggle_queue(window, cx)),
        )
        .switched_on(self.queue_shown(cx))
        .enabled(self.page == Page::Files);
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
            .into_any_element()
    }
}
