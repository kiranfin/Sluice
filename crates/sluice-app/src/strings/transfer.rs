//! Texts of comparing, copying and changing files.

use sluice_core::NameError;
use sluice_remote::{DirectWrite, RemoteError, Skip};

use super::remote_error;

/// Toolbar button.
pub const UPLOAD_ALL: &str = "Alle hochladen";
/// Toolbar button and menu entry.
pub const UPLOAD: &str = "Hochladen";
/// Toolbar button and menu entry.
pub const DOWNLOAD: &str = "Herunterladen";
/// Toolbar button and menu entry.
pub const RENAME: &str = "Umbenennen";
/// Toolbar button and menu entry.
pub const DELETE: &str = "Löschen";
/// Toolbar button and menu entry.
pub const NEW_FOLDER: &str = "Neuer Ordner";
/// Status bar when the folders match.
pub const UP_TO_DATE: &str = "Server ist auf dem neuesten Stand";
/// Status bar when the files match but folders were not looked into.
pub const FILES_UP_TO_DATE: &str = "Die Dateien hier sind auf dem neuesten Stand";
/// Status bar when the profile links no folders.
pub const LINK_OFFER: &str = "Verknüpfe diese Ordner, um Änderungen zu sehen.";
/// Status bar button and menu entry.
pub const LINK_FOLDERS: &str = "Ordner verknüpfen";
/// Status bar while a selection is looked through.
pub const PREPARING: &str = "Wird vorbereitet …";
/// Status bar while files are removed.
pub const DELETING: &str = "Wird gelöscht …";
/// Shown in a column whose folder does not exist.
pub const NOT_HERE_YET: &str = "Diesen Ordner gibt es hier noch nicht.";

/// Delete question.
pub const DELETE_ON_SERVER: &str = "Auf dem Server gibt es keinen Papierkorb. Das lässt sich \
    nicht rückgängig machen.";
/// Delete question.
pub const DELETE_ON_PC: &str = "Sluice verschiebt die Auswahl in den Windows-Papierkorb.";
/// Delete button for the server.
pub const DELETE_FOR_GOOD: &str = "Endgültig löschen";
/// Delete button for this PC.
pub const TO_BIN: &str = "In den Papierkorb";
/// A file of this PC that could not be thrown away.
pub const NOT_DISCARDED: &str = "Ließ sich nicht in den Papierkorb legen.";
/// Name error.
pub const NAME_TAKEN: &str = "Eine Datei mit diesem Namen gibt es hier schon.";
/// Overwrite question for a download.
pub const OVERWRITE_LOCAL: &str = "Auf diesem PC liegt eine neuere Fassung. Wenn du \
    herunterlädst, gehen deine lokalen Änderungen verloren.";
/// Overwrite question for an upload.
pub const OVERWRITE_SERVER: &str = "Auf dem Server liegt eine neuere Fassung. Wenn du \
    hochlädst, gehen die Änderungen dort verloren.";
/// Overwrite button.
pub const OVERWRITE: &str = "Überschreiben";
/// Question for folders that take no temporary file.
const DIRECT_FOLDER: &str = "Der Ordner erlaubt keine Zwischendatei. Sluice kann direkt in \
    die Datei schreiben. Bricht die Übertragung dabei ab, bleibt sie unvollständig auf dem \
    Server.";
/// Question for servers that would leave a temporary file open to more people.
const DIRECT_PERMISSIONS: &str = "Eine neue Datei wäre für mehr Leute zugänglich als die \
    vorhandene, und der Server lässt das nicht ändern. Sluice kann direkt in die vorhandene \
    Datei schreiben, dann bleiben die Rechte erhalten. Bricht die Übertragung dabei ab, \
    bleibt sie unvollständig auf dem Server.";
/// Button of that question.
pub const WRITE_DIRECTLY: &str = "Direkt schreiben";

/// Toolbar button and heading.
pub const TRANSFERS: &str = "Übertragungen";
/// Column heading.
pub const COLUMN_FILE: &str = "Datei";
/// Column heading.
pub const COLUMN_TARGET: &str = "Ziel";
/// Column heading.
pub const COLUMN_PROGRESS: &str = "Fortschritt";
/// Takes finished transfers off the list.
pub const CLEAR_FINISHED: &str = "Fertige entfernen";
/// Empty list of transfers.
pub const NO_TRANSFERS: &str = "Noch nichts übertragen. Wähle Dateien aus und klicke auf \
    Hochladen oder Herunterladen.";
/// Stops every transfer.
pub const CANCEL_ALL: &str = "Alle abbrechen";
/// Stops one transfer.
pub const CANCEL_TRANSFER: &str = "Übertragung abbrechen";
/// Starts a transfer again.
pub const RETRY_TRANSFER: &str = "Erneut versuchen";
/// State of a transfer.
pub const UPLOADED: &str = "Hochgeladen";
/// State of a transfer.
pub const DOWNLOADED: &str = "Heruntergeladen";
/// State of a transfer.
pub const WAITING: &str = "Wartet";
/// State of a transfer after a lost connection.
pub const RETRYING: &str = "Neuer Versuch …";
/// State of a transfer.
pub const CANCELLED: &str = "Abgebrochen";
/// State of a transfer.
pub const NEEDS_ANSWER: &str = "Wartet auf dich";

/// State of a transfer.
pub const UPLOADING: &str = "Wird hochgeladen";
/// State of a transfer.
pub const DOWNLOADING: &str = "Wird heruntergeladen";

/// How far a transfer is.
#[must_use]
pub fn percent(percent: u8) -> String {
    format!("{percent} %")
}

/// How many transfers are under way.
#[must_use]
pub fn transferring(count: usize) -> String {
    if count == 1 {
        "1 Datei wird übertragen".into()
    } else {
        format!("{count} Dateien werden übertragen")
    }
}

/// How many entries differ; `files_only` if none of them is a folder.
#[must_use]
pub fn changes(count: usize, files_only: bool) -> String {
    match (count, files_only) {
        (1, true) => "1 Datei ist neu oder geändert".into(),
        (1, false) => "1 Ordner ist neu oder geändert".into(),
        (_, true) => format!("{count} Dateien sind neu oder geändert"),
        (_, false) => format!("{count} Einträge sind neu oder geändert"),
    }
}

/// Last line of a column: what is in the folder and what of it is selected.
#[must_use]
pub fn folder_summary(count: usize, chosen: usize, size: Option<&str>) -> String {
    let entries = if count == 1 {
        "1 Eintrag".to_owned()
    } else {
        format!("{count} Einträge")
    };
    match (chosen, size) {
        (0, _) => entries,
        (_, None) => format!("{entries}, {}", selected(chosen)),
        (_, Some(size)) => format!("{entries}, {} ({size})", selected(chosen)),
    }
}

/// How many entries are selected.
#[must_use]
pub fn selected(count: usize) -> String {
    format!("{count} ausgewählt")
}

/// Heading of the delete question.
#[must_use]
pub fn delete_title(names: &[String], server: Option<&str>) -> String {
    let from = server.map_or_else(String::new, |server| format!(" von {server}"));
    match names {
        [name] => format!("{name}{from} löschen?"),
        _ => format!("{} Einträge{from} löschen?", names.len()),
    }
}

/// Heading of the overwrite question.
#[must_use]
pub fn overwrite_title(names: &[String]) -> String {
    match names {
        [name] => format!("{name} überschreiben?"),
        _ => format!("{} Dateien überschreiben?", names.len()),
    }
}

/// Heading of the question for writing directly.
#[must_use]
pub fn direct_title(names: &[String], server: &str) -> String {
    match names {
        [name] => format!("{name} auf {server} direkt schreiben?"),
        _ => format!("{} Dateien auf {server} direkt schreiben?", names.len()),
    }
}

/// Why writing into the file itself is what is left, and what that risks.
#[must_use]
pub fn direct_body(reason: DirectWrite) -> &'static str {
    match reason {
        DirectWrite::ClosedFolder => DIRECT_FOLDER,
        DirectWrite::Permissions => DIRECT_PERMISSIONS,
    }
}

/// What is wrong with a typed name.
#[must_use]
pub fn name_error(error: NameError) -> &'static str {
    match error {
        NameError::Empty => "Gib einen Namen ein.",
        NameError::Characters => "Diese Zeichen sind nicht erlaubt: \\ / : * ? \" < > |",
        NameError::Reserved => "Diesen Namen hat Windows für sich reserviert.",
        NameError::Trailing => "Der Name darf nicht mit Punkt oder Leerzeichen enden.",
    }
}

/// Why a file could not be transferred.
#[must_use]
pub fn transfer_error(error: &RemoteError) -> gpui_kit::SharedString {
    match error {
        RemoteError::PermissionDenied => "Keine Berechtigung".into(),
        RemoteError::NotFound => "Gibt es nicht mehr".into(),
        RemoteError::AlreadyExists => "Dort liegt ein Ordner mit diesem Namen".into(),
        other => remote_error(other),
    }
}

/// Why something on this PC could not be renamed or created.
#[must_use]
pub fn local_change_error(error: &std::io::Error) -> String {
    match error.kind() {
        std::io::ErrorKind::NotFound => "Gibt es nicht mehr.".into(),
        std::io::ErrorKind::PermissionDenied => "Keine Berechtigung.".into(),
        _ => format!("Das hat nicht geklappt: {error}"),
    }
}

/// Why a change to a folder did not work, naming the entry.
#[must_use]
pub fn change_failed(name: &str, reason: &str) -> String {
    format!("{name}: {reason}")
}

/// The entries a plan leaves out, with the reason.
#[must_use]
pub fn left_out(entries: &[(String, Skip)]) -> String {
    let listed: Vec<String> = entries
        .iter()
        .take(3)
        .map(|(name, why)| {
            let why = match why {
                Skip::UnsafeName => "unsicherer Name",
                Skip::LinkedFolder => "Verknüpfung zu einem Ordner",
                Skip::Clash => "Name schon anders belegt",
                Skip::Unreadable => "nicht lesbar",
            };
            format!("{name} ({why})")
        })
        .collect();
    let more = entries.len().saturating_sub(listed.len());
    let rest = if more > 0 {
        format!(" und {more} weitere")
    } else {
        String::new()
    };
    format!("Ausgelassen: {}{rest}", listed.join(", "))
}

/// Tab of the lower area, with the number of transfers under way.
#[must_use]
pub fn transfers_tab(active: usize) -> String {
    if active == 0 {
        TRANSFERS.to_owned()
    } else {
        format!("{TRANSFERS} ({active})")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_read_like_german() {
        assert_eq!(changes(1, true), "1 Datei ist neu oder geändert");
        assert_eq!(changes(3, false), "3 Einträge sind neu oder geändert");
        assert_eq!(transferring(2), "2 Dateien werden übertragen");
        assert_eq!(folder_summary(1, 0, None), "1 Eintrag");
        assert_eq!(
            folder_summary(13, 2, Some("14,3 KB")),
            "13 Einträge, 2 ausgewählt (14,3 KB)"
        );
    }

    #[test]
    fn a_long_list_of_left_out_names_is_shortened() {
        let entries: Vec<(String, Skip)> = ["a", "b", "c", "d"]
            .map(|name| (name.to_owned(), Skip::Clash))
            .into();
        assert!(left_out(&entries).ends_with("c (Name schon anders belegt) und 1 weitere"));
    }
}
