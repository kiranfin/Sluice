//! What each command needs, what it does, and the menu of the right mouse button.

use gpui_kit::{App, Context, Window};

use super::{
    super::Files, super::column::ColumnView, super::copy::Sending, super::side::Side, Command,
};
use crate::{
    components::MenuLine,
    model::{Column, Listing},
    strings,
};

impl Files {
    /// Whether a command would do something right now.
    pub(crate) fn can(&self, command: Command, cx: &App) -> bool {
        let column = self.column(self.active, cx).read(cx);
        let selection = self.selection(cx);
        let selected = selection
            .as_ref()
            .map_or(0, |(_, _, entries)| entries.len());
        let from = selection.map(|(side, ..)| side);
        match command {
            Command::Refresh | Command::ChooseFolder => true,
            Command::TypePath | Command::CopyPath => column.place().is_some(),
            Command::Filter => *column.listing() == Listing::Ready,
            Command::CopyScp => self.scp(cx).is_some(),
            Command::CopyWeb => selected < 2 && self.web_address(cx).is_some(),
            Command::TerminalHere => self.terminal_folder(cx).is_some(),
            Command::SelectAll => !column.shown().is_empty(),
            Command::Deselect => selected > 0,
            Command::Preview => self.previewable(cx).is_some(),
            Command::Edit => self.can_edit(cx),
            Command::FollowLog => self.followable(cx).is_some(),
            // It only reads, so it need not wait for a change to end.
            Command::SearchServer => self.search_folder(cx).is_some(),
            // One change after the other.
            _ if self.busy.is_some() => false,
            Command::UploadAll => self.pending_count(cx) > 0,
            Command::Compare => self.joined(cx).is_some(),
            Command::Upload => from == Some(Side::Local) && self.can_send(Side::Remote, cx),
            Command::Download => from == Some(Side::Remote) && self.can_send(Side::Local, cx),
            Command::Unpack => self.unpackable(cx).is_some(),
            Command::Pack => self.picked_on_server(cx).is_some(),
            Command::Rename => selected == 1,
            Command::Move | Command::Delete => selected > 0,
            Command::Permissions => self.has_rights_to_change(cx),
            Command::NewFolder => {
                matches!(column.listing(), Listing::Ready | Listing::Missing)
            }
            Command::LinkFolders => self.linkable(cx).is_some(),
        }
    }

    fn can_send(&self, to: Side, cx: &App) -> bool {
        self.connection(cx).is_some() && self.place(to, cx).is_some()
    }

    /// How many entries "upload all" would send.
    pub(crate) fn pending_count(&self, cx: &App) -> usize {
        let local = self.column(Side::Local, cx).read(cx);
        let uploadable = local.differing().uploadable;
        self.joined(cx).map_or(0, |_| uploadable)
    }

    /// Does it, unless it is not possible right now.
    pub(crate) fn run(&mut self, command: Command, window: &mut Window, cx: &mut Context<Self>) {
        if !self.can(command, cx) {
            return;
        }
        match command {
            Command::UploadAll => self.upload_all(cx),
            Command::Compare => self.start_comparison(window, cx),
            Command::SearchServer => self.start_search(window, cx),
            Command::Upload | Command::Download => self.send_selection(cx),
            Command::Rename => {
                if let Some((side, ..)) = self.selection(cx) {
                    self.view(side)
                        .update(cx, |view, cx| view.start_rename(window, cx));
                }
            }
            Command::Move => self.ask_move_to(window, cx),
            Command::Delete => self.ask_delete(cx),
            Command::Permissions => self.ask_permissions(window, cx),
            Command::TerminalHere => self.open_terminal_here(cx),
            Command::Preview => self.show_preview(window, cx),
            Command::Edit => self.edit_selection(cx),
            Command::FollowLog => self.follow_selection(cx),
            Command::Unpack => self.ask_unpack(cx),
            Command::Pack => self.ask_pack(window, cx),
            Command::NewFolder => self
                .view(self.active)
                .update(cx, |view, cx| view.start_folder(window, cx)),
            Command::ChooseFolder => self.local.update(cx, |_, cx| ColumnView::choose_folder(cx)),
            Command::TypePath => self
                .view(self.active)
                .update(cx, |view, cx| view.edit_path(window, cx)),
            Command::Filter => self
                .view(self.active)
                .update(cx, |view, cx| view.open_filter(window, cx)),
            Command::CopyPath => self.copy_paths(cx),
            Command::CopyScp => self.copy_scp(cx),
            Command::CopyWeb => self.copy_web(cx),
            Command::LinkFolders => self.link_folders(cx),
            Command::SelectAll => self.column(self.active, cx).update(cx, Column::select_all),
            Command::Deselect => self.deselect(cx),
            Command::Refresh => self.refresh(cx),
        }
    }

    fn upload_all(&mut self, cx: &mut Context<Self>) {
        let pending = self.pending(cx);
        if let Some((from, into)) = self.joined(cx) {
            let paths = pending.iter().map(|entry| from.join(&entry.name)).collect();
            self.upload(paths, into, Sending::Everything, cx);
        }
    }

    fn send_selection(&mut self, cx: &mut Context<Self>) {
        if let Some((side, from, entries)) = self.selection(cx)
            && let Some(into) = self.place(side.other(), cx)
        {
            self.copy(&from, entries.to_vec(), &into, cx);
        }
    }

    pub(in crate::views::files) fn deselect(&mut self, cx: &mut Context<Self>) {
        for side in [Side::Local, Side::Remote] {
            self.column(side, cx).update(cx, Column::deselect);
        }
    }

    /// How the selection can be looked at: pictures are shown rather than edited, and only
    /// vector graphics can be both.
    fn open_lines(&self, cx: &Context<Self>) -> Vec<MenuLine> {
        let view = cx.entity();
        let edit = self.can(Command::Edit, cx);
        if !self.can(Command::Preview, cx) {
            return vec![Command::Edit.line(&view, edit, cx)];
        }
        let mut lines = vec![Command::Preview.line(&view, true, cx)];
        if self.selects_vector(cx) {
            lines.push(Command::Edit.line_as(strings::EDIT_AS_TEXT.get(), &view, edit, cx));
        }
        lines
    }

    /// The menu of the right mouse button, for the selection in the active column.
    pub(in crate::views::files) fn context_menu(&self, cx: &mut Context<Self>) -> Vec<MenuLine> {
        let send = match self.active {
            Side::Local => Command::Upload,
            Side::Remote => Command::Download,
        };
        let open = self.open_lines(cx);
        let view = cx.entity();
        let line = |command: Command| command.line(&view, self.can(command, cx), cx);
        let mut lines = vec![line(send)];
        lines.extend(open);
        // On this PC it is the only entry that would go under "Erweitert", so it stays here.
        if self.active == Side::Local {
            lines.extend(self.outside_line(cx));
        }
        lines.extend(self.finish_line(cx));
        if self.active == Side::Remote && self.unpackable(cx).is_some() {
            lines.push(line(Command::Unpack));
        }
        if let Some(differences) = self.differences_line(cx) {
            lines.extend([MenuLine::Separator, differences]);
            lines.extend(self.versions_line(cx));
        }
        lines.push(MenuLine::Separator);
        lines.extend(self.copy_lines(cx));
        if self.active == Side::Remote {
            lines.extend([MenuLine::Separator, self.advanced_line(cx)]);
        }
        lines.extend([
            MenuLine::Separator,
            line(Command::Rename),
            line(Command::Move),
            line(Command::Delete),
            MenuLine::Separator,
            line(Command::NewFolder),
            line(Command::SelectAll),
            line(Command::Filter),
            line(Command::Refresh),
        ]);
        lines
    }

    /// What few people need with a server file. It is always there, in the same place.
    fn advanced_line(&self, cx: &Context<Self>) -> MenuLine {
        let view = cx.entity();
        let line = |command: Command| command.line(&view, self.can(command, cx), cx);
        let sftp = self.speaks_sftp(cx);
        let mut lines = Vec::new();
        if self.followable(cx).is_some() {
            lines.push(line(Command::FollowLog));
        }
        if sftp {
            lines.push(line(Command::TerminalHere));
        }
        lines.extend(self.outside_line(cx));
        if sftp {
            lines.extend([line(Command::Pack), line(Command::CopyScp)]);
        }
        lines.push(line(Command::Permissions));
        MenuLine::Submenu(strings::ADVANCED.into(), lines.into())
    }

    /// What of the selection can be put on the clipboard.
    fn copy_lines(&self, cx: &Context<Self>) -> Vec<MenuLine> {
        let view = cx.entity();
        let several = self
            .selection(cx)
            .is_some_and(|(_, _, entries)| entries.len() > 1);
        let label = if several {
            strings::COPY_PATHS
        } else {
            strings::COPY_PATH
        };
        let command = Command::CopyPath;
        let mut lines = vec![command.line_as(label.get(), &view, self.can(command, cx), cx)];
        // Offered only where a pair names a web address.
        if self.web_address(cx).is_some() {
            let command = Command::CopyWeb;
            lines.push(command.line(&view, self.can(command, cx), cx));
        }
        lines
    }

    /// Whether everything that differs is a file, for the wording.
    pub(in crate::views::files) fn only_files_pending(&self, cx: &App) -> bool {
        !self.column(Side::Local, cx).read(cx).differing().folders
    }
}
