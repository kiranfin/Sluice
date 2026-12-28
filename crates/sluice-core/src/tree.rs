//! What comparing two whole folders comes to: one line per thing that differs.

use crate::{EntryKind, IgnoreRules, Mark, ServerId, ServerProfile, Stamp, Synced};

/// How something differs between this PC and the server.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// Only this PC has it.
    New,
    /// The copy on this PC differs and may be uploaded.
    Changed,
    /// The server's copy is newer.
    ServerNewer,
    /// Only the server has it.
    ServerOnly,
}

impl State {
    /// Whether the comparison ticks it at first. Replacing something newer and deleting are
    /// never chosen for the user.
    #[must_use]
    pub fn is_ticked_at_first(self) -> bool {
        matches!(self, Self::New | Self::Changed)
    }
}

impl From<Mark> for State {
    fn from(mark: Mark) -> Self {
        match mark {
            Mark::New => Self::New,
            Mark::Changed => Self::Changed,
            Mark::ServerNewer => Self::ServerNewer,
        }
    }
}

/// One thing that differs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Difference {
    /// Names below the compared folders, joined with `/`. Server names in it are checked.
    pub path: String,
    /// A folder only stands here if the server alone has it; its content is not listed.
    pub kind: EntryKind,
    /// How it differs.
    pub state: State,
    /// Size and time on this PC, if it is there.
    pub local: Option<Stamp>,
    /// Size and time on the server, if it is there.
    pub server: Option<Stamp>,
    /// How many files a folder holds that only the server has; `None` for everything else
    /// and where not all of it could be read.
    pub contains: Option<usize>,
}

/// What a comparison takes into account besides the two folders.
#[derive(Debug, Clone)]
pub struct CompareRules {
    /// The server, for what earlier transfers left behind.
    pub server: ServerId,
    /// Names that are left out on both sides.
    pub ignore: IgnoreRules,
    /// What was last transferred, for servers that do not keep file times.
    pub synced: Synced,
}

impl CompareRules {
    /// The rules for comparing with `server`.
    #[must_use]
    pub fn new(server: &ServerProfile, synced: &Synced) -> Self {
        Self {
            server: server.id.clone(),
            ignore: server.ignore.clone(),
            synced: synced.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_an_upload_can_safely_send_is_ticked_at_first() {
        let ticked = [
            State::New,
            State::Changed,
            State::ServerNewer,
            State::ServerOnly,
        ]
        .map(State::is_ticked_at_first);

        assert_eq!(ticked, [true, true, false, false]);
    }
}
