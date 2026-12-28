//! The words for changing rights on a server.

use super::{Text, language};
use sluice_core::UiLanguage::{English, German};
use sluice_remote::{Miss, Missed, ModeReport, RemoteError};

/// Menu entry.
pub const PERMISSIONS: Text = Text::new("Zugriffsrechte …", "Permissions …");
/// Whom a right is for, one line each.
pub const RIGHTS_WHO: [Text; 3] = [
    Text::new("Besitzer", "Owner"),
    Text::new("Gruppe", "Group"),
    Text::new("Alle anderen", "Everyone else"),
];
/// What a right allows, one column each.
pub const RIGHTS_MAY: [Text; 3] = [
    Text::new("Lesen", "Read"),
    Text::new("Schreiben", "Write"),
    Text::new("Ausführen", "Execute"),
];
/// Label of the field for the number.
pub const AS_NUMBER: Text = Text::new("Als Zahl", "As a number");
/// Grey text in that field while the entries differ.
pub const MIXED: Text = Text::new("gemischt", "mixed");
/// Explains the boxes with a line in them.
pub const MIXED_NOTE: Text = Text::new(
    "Ein Strich heißt: Die Einträge unterscheiden sich hier. Was du \
     nicht anklickst, bleibt bei jedem, wie es ist.",
    "A dash means: the items differ here. What you don't click stays as it is for each of them.",
);
/// Label of a field.
pub const FOLDERS_INSIDE: Text = Text::new("Ordner darin", "Folders inside");
/// Label of a field.
pub const FILES_INSIDE: Text = Text::new("Dateien darin", "Files inside");
/// Below those two.
pub const LINKS_NOTE: Text = Text::new(
    "Verknüpfungen lässt Sluice aus, weil sonst ihr Ziel geändert würde.",
    "Sluice leaves links out, because their target would be changed.",
);
/// Dialog button.
pub const CHANGE: Text = Text::new("Ändern", "Change");
/// In the status bar while it runs.
pub const CHANGING_RIGHTS: Text = Text::new("Rechte werden geändert …", "Changing permissions …");
/// Title for a server that has no way to do it.
pub const NO_CHMOD_TITLE: Text = Text::new(
    "Dieser Server kann keine Rechte ändern",
    "This server can't change permissions",
);
/// Below that.
pub const NO_CHMOD_BODY: Text = Text::new(
    "Er kennt den Befehl dafür nicht. Es wurde nichts verändert.",
    "It doesn't know the command for it. Nothing was changed.",
);
/// Title when some entries did not get their rights.
pub const MISSED_TITLE: Text = Text::new(
    "Nicht alle Rechte wurden geändert",
    "Not all permissions were changed",
);

/// Title of the dialog.
#[must_use]
pub fn permissions_title(names: &[&str]) -> String {
    match (language(), names) {
        (German, [name]) => format!("Zugriffsrechte von {name}"),
        (German, _) => format!("Zugriffsrechte von {} Einträgen", names.len()),
        (English, [name]) => format!("Permissions of {name}"),
        (English, _) => format!("Permissions of {} items", names.len()),
    }
}

/// The tick for what is in the picked folders.
#[must_use]
pub fn apply_inside(folders: usize) -> Text {
    if folders == 1 {
        Text::new(
            "Auch auf den Inhalt des Ordners anwenden",
            "Also apply to the contents of the folder",
        )
    } else {
        Text::new(
            "Auch auf den Inhalt der Ordner anwenden",
            "Also apply to the contents of the folders",
        )
    }
}

fn entries(count: usize) -> String {
    match (language(), count) {
        (German, 1) => "1 Eintrag".to_owned(),
        (German, _) => format!("{count} Einträgen"),
        (English, 1) => "1 item".to_owned(),
        (English, _) => format!("{count} items"),
    }
}

/// How far a running change is.
#[must_use]
pub fn rights_so_far(count: usize) -> String {
    match (language(), count) {
        (German, 1) => "1 Eintrag geändert …".to_owned(),
        (German, _) => format!("{count} Einträge geändert …"),
        (English, 1) => "1 item changed …".to_owned(),
        (English, _) => format!("{count} items changed …"),
    }
}

fn links_left_out(count: usize) -> String {
    match (language(), count) {
        (German, 1) => "1 Verknüpfung ausgelassen".to_owned(),
        (German, _) => format!("{count} Verknüpfungen ausgelassen"),
        (English, 1) => "1 link left out".to_owned(),
        (English, _) => format!("{count} links left out"),
    }
}

/// The short word after a change without failures.
#[must_use]
pub fn rights_changed(report: &ModeReport) -> String {
    let start = match language() {
        _ if !report.cancelled => "",
        German => "Abgebrochen. ",
        English => "Cancelled. ",
    };
    let changed = entries(report.changed);
    let links = (report.links > 0).then(|| links_left_out(report.links));
    let links = links.map_or_else(String::new, |links| format!(", {links}"));
    match language() {
        German => format!("{start}Rechte von {changed} geändert{links}."),
        English => format!("{start}Permissions of {changed} changed{links}."),
    }
}

/// Whether all of them failed only because the account may not.
fn all_denied(missed: &[Missed]) -> bool {
    missed
        .iter()
        .all(|one| matches!(one.why, Miss::Refused(RemoteError::PermissionDenied)))
}

/// What the message about failures says above the names.
#[must_use]
pub fn missed_body(report: &ModeReport) -> String {
    let count = entries(report.missed.len());
    let mut body = match language() {
        German if all_denied(&report.missed) => format!(
            "Bei {count} lässt der Server das nicht zu, meist weil ein anderer Benutzer der \
             Besitzer ist."
        ),
        German => format!("Bei {count} hat es nicht geklappt."),
        English if all_denied(&report.missed) => format!(
            "The server doesn't allow this for {count}, usually because another user is the \
             owner."
        ),
        English => format!("It didn't work for {count}."),
    };
    let rest = if report.cancelled {
        Some(Text::new(
            "Der Rest wurde abgebrochen.",
            "The rest was cancelled.",
        ))
    } else {
        (report.changed > 0).then_some(Text::new(
            "Alles andere ist geändert.",
            "Everything else is changed.",
        ))
    };
    if let Some(rest) = rest {
        body.push(' ');
        body.push_str(rest.get());
    }
    if report.links > 0 {
        body.push(' ');
        body.push_str(&links_left_out(report.links));
        body.push('.');
    }
    body
}

/// One entry of that message; the reason only where the body does not give it.
#[must_use]
pub fn missed_line(one: &Missed, missed: &[Missed]) -> String {
    if all_denied(missed) {
        return one.name.clone();
    }
    let reason = match &one.why {
        Miss::Refused(RemoteError::PermissionDenied) => {
            Text::new("nicht erlaubt", "not allowed").into()
        }
        Miss::Refused(RemoteError::NotFound) => {
            Text::new("gibt es nicht mehr", "no longer exists").into()
        }
        Miss::Refused(error) => super::remote_error(error),
        Miss::Unknown => Text::new(
            "die bisherigen Rechte sind unbekannt, trag die Zahl ein",
            "the current permissions are unknown, enter the number",
        )
        .into(),
        Miss::Kept => Text::new(
            "der Server hat andere Rechte behalten",
            "the server kept other permissions",
        )
        .into(),
    };
    format!("{}: {reason}", one.name)
}

/// When it could not go on at all.
#[must_use]
pub fn rights_failed(reason: &str) -> String {
    match language() {
        German => format!("Die Rechte konnten nicht geändert werden: {reason}"),
        English => format!("The permissions couldn't be changed: {reason}"),
    }
}
