//! What the search can find in this window, and what happens with the hit that is chosen.

use gpui_kit::{Context, SharedString, Window};
use sluice_core::{EntryKind, FileKind};

use super::Shell;
use crate::{
    strings,
    views::{
        files::{Command, Files, mark_text},
        keys::Action,
        search::{Candidate, Picture, Target},
    },
};

/// The commands the search offers, if they would do something right now.
const COMMANDS: [Command; 21] = [
    Command::UploadAll,
    Command::Compare,
    Command::SearchServer,
    Command::Upload,
    Command::Download,
    Command::Preview,
    Command::Edit,
    Command::FollowLog,
    Command::Unpack,
    Command::Pack,
    Command::Rename,
    Command::Delete,
    Command::NewFolder,
    Command::TerminalHere,
    Command::Permissions,
    Command::ChooseFolder,
    Command::Filter,
    Command::CopyPath,
    Command::CopyScp,
    Command::CopyWeb,
    Command::Refresh,
];

/// The window actions the search offers, with their icon.
const ACTIONS: [(Action, &str); 11] = [
    (Action::Editor, "edit"),
    (Action::NewTab, "plus"),
    (Action::Servers, "server"),
    (Action::NewServer, "plus"),
    (Action::Import, "download"),
    (Action::Settings, "config"),
    (Action::ShowHidden, "check"),
    (Action::Terminal, "term"),
    (Action::Overview, "config"),
    (Action::CheckUpdates, "retry"),
    (Action::Changelog, "text"),
];

/// A name without the ellipsis of the menus.
fn plain(label: &'static str) -> &'static str {
    label.trim_end_matches(" …")
}

impl Shell {
    pub(super) fn open_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mut candidates = self.file_candidates(cx);
        candidates.extend(self.mark_candidates(cx));
        candidates.extend(self.server_candidates(cx));
        candidates.extend(self.server_command_candidates(cx));
        candidates.extend(self.command_candidates(cx));
        self.search
            .update(cx, |search, cx| search.show(candidates, window, cx));
        cx.notify();
    }

    fn file_candidates(&self, cx: &Context<Self>) -> Vec<Candidate> {
        let tab = self.tabs.front();
        let server = tab.session.read(cx).server(cx);
        let server: SharedString =
            server.map_or_else(SharedString::default, |server| server.name.clone().into());
        let entries = tab.files.read(cx).entries_on_screen(cx);
        entries
            .into_iter()
            .map(|(side, entry)| Candidate {
                label: entry.name.clone().into(),
                also: "",
                place: side.name_or(&server),
                picture: Picture::File(FileKind::of(&entry.name, entry.kind == EntryKind::Folder)),
                target: Target::File(side, entry.name),
            })
            .collect()
    }

    fn mark_candidates(&self, cx: &Context<Self>) -> Vec<Candidate> {
        let marks = self.tabs.front().files.read(cx).bookmarks(cx).into_iter();
        marks
            .map(|mark| Candidate {
                label: mark_text(&mark).into(),
                also: "",
                place: strings::HIT_MARK.into(),
                picture: Picture::Tool("star"),
                target: Target::Mark(mark),
            })
            .collect()
    }

    fn server_candidates(&self, cx: &Context<Self>) -> Vec<Candidate> {
        let servers = self.catalog.read(cx).servers().iter();
        servers
            .map(|server| Candidate {
                label: server.name.clone().into(),
                also: "",
                place: strings::HIT_SERVER.into(),
                picture: Picture::Server(server.icon, server.color),
                target: Target::Server(server.id.clone()),
            })
            .collect()
    }

    fn server_command_candidates(&self, cx: &Context<Self>) -> Vec<Candidate> {
        let commands = self.server_commands(cx).iter();
        commands
            .map(|command| Candidate {
                label: command.name.clone().into(),
                also: "",
                place: strings::HIT_SERVER_COMMAND.into(),
                picture: Picture::Tool("term"),
                target: Target::ServerCommand(command.clone()),
            })
            .collect()
    }

    fn command_candidates(&self, cx: &Context<Self>) -> Vec<Candidate> {
        let command = |name: strings::Text, icon, target| Candidate {
            label: plain(name.get()).into(),
            also: plain(name.other()),
            place: strings::HIT_COMMAND.into(),
            picture: Picture::Tool(icon),
            target,
        };
        let commands = COMMANDS
            .into_iter()
            .filter(|&one| self.can(one, cx))
            .map(|one| command(one.label(), one.icon(), Target::Command(one)));
        let actions = ACTIONS
            .into_iter()
            .filter(|&(one, _)| match one {
                Action::Terminal => self.can_terminal(cx),
                Action::Editor => self.edits.read(cx).editor_holds(),
                _ => true,
            })
            .map(|(one, icon)| command(one.label(), icon, Target::Action(one)));
        let files = self.tabs.front().files.read(cx);
        let outside = (self.shows_files(cx) && files.can_edit_outside(cx))
            .then(|| command(strings::EDIT_OUTSIDE_ENTRY, "pop-out", Target::EditOutside));
        commands.chain(outside).chain(actions).collect()
    }

    /// Does what the chosen hit stands for.
    pub(super) fn found(&mut self, target: &Target, window: &mut Window, cx: &mut Context<Self>) {
        match target {
            Target::File(side, name) => {
                let files = self.tabs.front().files.clone();
                files.update(cx, |files, cx| files.reveal(*side, name, window, cx));
            }
            Target::Mark(mark) => {
                let files = self.tabs.front().files.clone();
                files.update(cx, |files, cx| files.open_mark(mark, window, cx));
            }
            Target::Server(id) => self.connect(id.clone(), false, window, cx),
            Target::Command(command) => {
                let files = self.tabs.front().files.clone();
                files.update(cx, |files, cx| files.run(*command, window, cx));
            }
            Target::ServerCommand(command) => self.run_command(command.clone(), window, cx),
            Target::Action(action) => self.act(*action, false, window, cx),
            Target::EditOutside => {
                let files = self.tabs.front().files.clone();
                files.update(cx, Files::edit_outside);
            }
        }
        cx.notify();
    }
}
