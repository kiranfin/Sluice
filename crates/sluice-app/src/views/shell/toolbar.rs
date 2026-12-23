//! The toolbar below the title line.

use gpui_kit::{
    AnyElement, App, Context, IntoElement as _, ParentElement as _, Styled as _, Window, div, px,
};

use super::{Page, Shell};
use crate::{
    components::{ToolButton, tool_separator},
    model::Phase,
    strings,
    views::files::Command,
};

/// Below this window width the less used tools lose their labels.
const LABELS_FROM: f32 = 1320.;

/// The icon of a command in the toolbar.
fn icon(command: Command) -> &'static str {
    match command {
        Command::UploadAll => "upload-all",
        Command::Upload => "upload",
        Command::Download => "download",
        Command::Rename => "rename",
        Command::Delete => "trash",
        Command::NewFolder => "new-folder",
        _ => "retry",
    }
}

impl Shell {
    /// Whether the file lists are on screen, and not a question about the server.
    pub(super) fn shows_files(&self, cx: &App) -> bool {
        let asking = matches!(
            self.session.read(cx).phase(),
            Phase::UnknownKey(_) | Phase::ChangedKey { .. } | Phase::NeedsSecret(_)
        );
        self.page == Page::Files && !asking
    }

    pub(super) fn can(&self, command: Command, cx: &App) -> bool {
        self.shows_files(cx) && self.files.read(cx).can(command, cx)
    }

    fn tool(&self, command: Command, cx: &mut Context<Self>) -> ToolButton {
        let run = cx.listener(move |this, _, _, cx| {
            this.files.update(cx, |files, cx| files.run(command, cx));
        });
        ToolButton::new(command.id(), icon(command), command.label(), run)
            .enabled(self.can(command, cx))
    }

    pub(super) fn toolbar(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let narrow = window.viewport_size().width < px(LABELS_FROM);
        let on_servers = self.page == Page::Servers;
        let servers = ToolButton::new(
            "nav-servers",
            "server",
            strings::SERVER,
            cx.listener(|this, _, _, cx| this.toggle_servers(cx)),
        )
        .switched_on(on_servers);
        let pending = self.files.read(cx).pending_count(cx);
        let upload_all = self.tool(Command::UploadAll, cx).main(pending);
        let send = [Command::Upload, Command::Download].map(|command| self.tool(command, cx));
        let change = [
            Command::Rename,
            Command::Delete,
            Command::NewFolder,
            Command::Refresh,
        ]
        .map(|command| self.tool(command, cx).icon_only(narrow));
        let queue = ToolButton::new(
            "queue",
            "transfers",
            strings::TRANSFERS,
            cx.listener(|this, _, _, cx| this.toggle_queue(cx)),
        )
        .switched_on(self.page == Page::Files && self.transfers.read(cx).is_open())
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
            .child(div().flex_1())
            .child(queue)
            .into_any_element()
    }

    /// Opens the server page, or leads back from it to the files.
    fn toggle_servers(&mut self, cx: &mut Context<Self>) {
        let back = self.page == Page::Servers && self.session.read(cx).server(cx).is_some();
        self.show(if back { Page::Files } else { Page::Servers }, cx);
    }
}
