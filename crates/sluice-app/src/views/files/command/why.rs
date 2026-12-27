//! Why a tool of the toolbar is grey, for its tooltip.

use gpui_kit::App;

use super::{super::Files, super::side::Side, Command};
use crate::{model::Listing, strings, strings::Text};

impl Files {
    /// What has to happen before `command` can be used; `None` while it can, and for what
    /// the toolbar does not offer.
    pub(crate) fn why_not(&self, command: Command, cx: &App) -> Option<Text> {
        if self.can(command, cx) {
            return None;
        }
        let connected = self.connection(cx).is_some();
        let selection = self.selection(cx);
        let chosen = selection
            .as_ref()
            .map_or(0, |(_, _, entries)| entries.len());
        let from = selection.map(|(side, ..)| side);
        let why = match command {
            Command::UploadAll | Command::Compare | Command::Upload | Command::Download
                if !connected =>
            {
                strings::NEEDS_SERVER
            }
            Command::Edit if chosen == 0 => strings::NEEDS_FILE,
            Command::Edit => strings::NEEDS_TEXT_FILE,
            _ if self.busy.is_some() => strings::NEEDS_END,
            Command::UploadAll if self.joined(cx).is_some() => strings::NOTHING_PENDING,
            Command::UploadAll | Command::Compare => strings::NEEDS_PAIR,
            Command::Upload if from != Some(Side::Local) => strings::NEEDS_LOCAL,
            Command::Download if from != Some(Side::Remote) => strings::NEEDS_REMOTE,
            Command::Rename => strings::NEEDS_ONE,
            Command::Delete if chosen == 0 => strings::NEEDS_SELECTION,
            Command::NewFolder => {
                let column = self.column(self.active, cx).read(cx);
                if *column.listing() == Listing::Loading {
                    strings::NEEDS_END
                } else if self.active == Side::Remote && !connected {
                    strings::NEEDS_SERVER
                } else {
                    strings::NEEDS_FOLDER
                }
            }
            _ => return None,
        };
        Some(why)
    }
}
