//! The words of each question.

use gpui_kit::{Entity, SharedString};
use sluice_core::{EntryKind, shown_name};

use super::{Question, live, moving};
use crate::{
    components::{ButtonKind, FieldState},
    strings::{self, Text},
    views::{compare::Deletion, files::side::Side},
};

/// A question names this many entries and counts the others.
pub(in crate::views::files) const NAMED: usize = 5;

/// The words of one dialog.
pub(super) struct Wording {
    /// The uploads it is about, if it asks about writing into the files directly.
    pub(super) direct: Vec<u64>,
    pub(super) title: SharedString,
    pub(super) body: SharedString,
    /// What it is about, one line each, if the title cannot say it.
    pub(super) names: Vec<SharedString>,
    /// What is to be typed, above the body that explains it.
    pub(super) field: Option<Entity<FieldState>>,
    pub(super) confirm: (&'static str, ButtonKind),
    /// Whether there is something to decline.
    pub(super) cancel: bool,
    /// Whether it is about a live server, which its header says.
    pub(super) live: bool,
}

impl Wording {
    pub(super) fn danger(title: String, body: Text, confirm: Text) -> Self {
        Self {
            direct: Vec::new(),
            title: title.into(),
            body: body.into(),
            names: Vec::new(),
            field: None,
            confirm: (confirm.get(), ButtonKind::Danger),
            cancel: true,
            live: false,
        }
    }
}

impl Question {
    /// Whether it is the question before something on the server is deleted.
    pub(super) fn deletes_on_server(&self) -> bool {
        let here = Side::Remote;
        matches!(self, Self::Delete { side, .. } if *side == here)
            || matches!(self, Self::DeleteCompared(_))
    }

    /// `kept` says whether what an overwrite replaces on the server is kept.
    pub(super) fn wording(&self, server: &str, kept: bool) -> Wording {
        match self {
            Self::Delete { side, entries, .. } => {
                let names: Vec<String> = entries.iter().map(|entry| shown(&entry.name)).collect();
                let (body, confirm, from) = match side {
                    Side::Local => (strings::DELETE_ON_PC, strings::TO_BIN, None),
                    Side::Remote => (
                        strings::DELETE_ON_SERVER,
                        strings::DELETE_FOR_GOOD,
                        Some(server),
                    ),
                };
                Wording::danger(strings::delete_title(&names, from), body, confirm)
            }
            Self::Overwrite { plan, upload } => {
                let names: Vec<String> = plan.newer_targets().map(shown).collect();
                let body = match (upload, kept) {
                    (true, true) => strings::OVERWRITE_SERVER_KEPT,
                    (true, false) => strings::OVERWRITE_SERVER,
                    (false, _) => strings::OVERWRITE_LOCAL,
                };
                Wording::danger(strings::overwrite_title(&names), body, strings::OVERWRITE)
            }
            Self::Live { plan, compared } => live::upload_wording(plan, server, *compared, kept),
            Self::DeleteCompared(deletions) => compared_wording(deletions, server),
            Self::Move(wanted) => moving::live_wording(wanted, server),
            Self::MoveTo { entries, field, .. } => moving::target_wording(entries, field),
            Self::Notice { title, body, names } => Wording {
                direct: Vec::new(),
                title: title.clone(),
                body: body.clone(),
                names: names.clone(),
                field: None,
                confirm: (strings::OK.get(), ButtonKind::Primary),
                cancel: false,
                live: false,
            },
        }
    }
}

/// A name as a question may say it.
fn shown(name: &str) -> String {
    shown_name(name).into_owned()
}

/// The question before something that only the server has is deleted.
fn compared_wording(deletions: &[Deletion], server: &str) -> Wording {
    let lines: Vec<String> = deletions.iter().map(|one| shown(&one.line)).collect();
    let title = strings::delete_title(&lines, Some(server));
    let mut wording = Wording::danger(title, strings::DELETE_ON_SERVER, strings::DELETE_FOR_GOOD);
    if deletions.iter().any(|one| one.kind == EntryKind::Folder) {
        let body = format!("{} {}", wording.body, strings::DELETE_FOLDERS_TOO);
        wording.body = body.into();
    }
    let named: Vec<String> = deletions
        .iter()
        .map(|one| match one.kind {
            EntryKind::Folder => {
                format!(
                    "{}{}",
                    shown(&one.line),
                    strings::folder_holds(one.contains)
                )
            }
            EntryKind::File => shown(&one.line),
        })
        .collect();
    wording.names = shortened(&named);
    wording
}

/// The first names, one line each, and how many more there are.
pub(super) fn shortened(names: &[String]) -> Vec<SharedString> {
    let more = names.len().saturating_sub(NAMED);
    let rest = (more > 0).then(|| strings::and_more(more));
    let first = names.iter().take(NAMED).cloned();
    first.chain(rest).map(SharedString::from).collect()
}
