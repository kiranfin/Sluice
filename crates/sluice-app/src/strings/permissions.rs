//! The words for changing rights on a server.

use sluice_remote::{Miss, Missed, ModeReport, RemoteError};

/// Menu entry.
pub const PERMISSIONS: &str = "Zugriffsrechte …";
/// Whom a right is for, one line each.
pub const RIGHTS_WHO: [&str; 3] = ["Besitzer", "Gruppe", "Alle anderen"];
/// What a right allows, one column each.
pub const RIGHTS_MAY: [&str; 3] = ["Lesen", "Schreiben", "Ausführen"];
/// Label of the field for the number.
pub const AS_NUMBER: &str = "Als Zahl";
/// Grey text in that field while the entries differ.
pub const MIXED: &str = "gemischt";
/// Explains the boxes with a line in them.
pub const MIXED_NOTE: &str = "Ein Strich heißt: Die Einträge unterscheiden sich hier. Was du \
     nicht anklickst, bleibt bei jedem, wie es ist.";
/// Label of a field.
pub const FOLDERS_INSIDE: &str = "Ordner darin";
/// Label of a field.
pub const FILES_INSIDE: &str = "Dateien darin";
/// Below those two.
pub const LINKS_NOTE: &str = "Verknüpfungen lässt Sluice aus, weil sonst ihr Ziel geändert würde.";
/// Dialog button.
pub const CHANGE: &str = "Ändern";
/// In the status bar while it runs.
pub const CHANGING_RIGHTS: &str = "Rechte werden geändert …";
/// Title for a server that has no way to do it.
pub const NO_CHMOD_TITLE: &str = "Dieser Server kann keine Rechte ändern";
/// Below that.
pub const NO_CHMOD_BODY: &str = "Er kennt den Befehl dafür nicht. Es wurde nichts verändert.";
/// Title when some entries did not get their rights.
pub const MISSED_TITLE: &str = "Nicht alle Rechte wurden geändert";

/// Title of the dialog.
#[must_use]
pub fn permissions_title(names: &[&str]) -> String {
    match names {
        [name] => format!("Zugriffsrechte von {name}"),
        _ => format!("Zugriffsrechte von {} Einträgen", names.len()),
    }
}

/// The tick for what is in the picked folders.
#[must_use]
pub fn apply_inside(folders: usize) -> &'static str {
    if folders == 1 {
        "Auch auf den Inhalt des Ordners anwenden"
    } else {
        "Auch auf den Inhalt der Ordner anwenden"
    }
}

fn entries(count: usize) -> String {
    if count == 1 {
        "1 Eintrag".to_owned()
    } else {
        format!("{count} Einträgen")
    }
}

/// How far a running change is.
#[must_use]
pub fn rights_so_far(count: usize) -> String {
    let noun = if count == 1 { "Eintrag" } else { "Einträge" };
    format!("{count} {noun} geändert …")
}

fn links_left_out(count: usize) -> String {
    if count == 1 {
        "1 Verknüpfung ausgelassen".to_owned()
    } else {
        format!("{count} Verknüpfungen ausgelassen")
    }
}

/// The short word after a change without failures.
#[must_use]
pub fn rights_changed(report: &ModeReport) -> String {
    let start = if report.cancelled {
        "Abgebrochen. "
    } else {
        ""
    };
    let changed = entries(report.changed);
    match report.links {
        0 => format!("{start}Rechte von {changed} geändert."),
        links => format!(
            "{start}Rechte von {changed} geändert, {}.",
            links_left_out(links)
        ),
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
    let mut body = if all_denied(&report.missed) {
        format!(
            "Bei {count} lässt der Server das nicht zu, meist weil ein anderer Benutzer der \
             Besitzer ist."
        )
    } else {
        format!("Bei {count} hat es nicht geklappt.")
    };
    if report.cancelled {
        body.push_str(" Der Rest wurde abgebrochen.");
    } else if report.changed > 0 {
        body.push_str(" Alles andere ist geändert.");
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
        Miss::Refused(RemoteError::PermissionDenied) => "nicht erlaubt".into(),
        Miss::Refused(RemoteError::NotFound) => "gibt es nicht mehr".into(),
        Miss::Refused(error) => super::remote_error(error),
        Miss::Unknown => "die bisherigen Rechte sind unbekannt, trag die Zahl ein".into(),
        Miss::Kept => "der Server hat andere Rechte behalten".into(),
    };
    format!("{}: {reason}", one.name)
}

/// When it could not go on at all.
#[must_use]
pub fn rights_failed(reason: &str) -> String {
    format!("Die Rechte konnten nicht geändert werden: {reason}")
}
