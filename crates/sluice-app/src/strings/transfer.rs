//! Texts of comparing, copying and changing files.

use super::{Text, language};
use sluice_core::NameError;
use sluice_core::UiLanguage::{English, German};
use sluice_remote::DirectWrite;

/// Toolbar button.
pub const UPLOAD_ALL: Text = Text::new("Alle hochladen", "Upload all");
/// Toolbar button and menu entry.
pub const UPLOAD: Text = Text::new("Hochladen", "Upload");
/// Toolbar button and menu entry.
pub const DOWNLOAD: Text = Text::new("Herunterladen", "Download");
/// Toolbar button and menu entry.
pub const RENAME: Text = Text::new("Umbenennen", "Rename");
/// Toolbar button and menu entry.
pub const DELETE: Text = Text::new("Löschen", "Delete");
/// Toolbar button and menu entry.
pub const NEW_FOLDER: Text = Text::new("Neuer Ordner", "New folder");
/// Status bar when the folders match.
pub const UP_TO_DATE: Text = Text::new("Server ist auf dem neuesten Stand", "Server is up to date");
/// Status bar when the files match but folders were not looked into.
pub const FILES_UP_TO_DATE: Text = Text::new(
    "Die Dateien hier sind auf dem neuesten Stand",
    "The files here are up to date",
);
/// Status bar when the profile links no folders.
pub const LINK_OFFER: Text = Text::new(
    "Verknüpfe diese Ordner, um Änderungen zu sehen.",
    "Link these folders to see changes.",
);
/// Status bar button and menu entry.
pub const LINK_FOLDERS: Text = Text::new("Ordner verknüpfen", "Link folders");
/// Status bar while a selection is looked through.
pub const PREPARING: Text = Text::new("Wird vorbereitet …", "Preparing …");
/// Status bar while files are removed.
pub const DELETING: Text = Text::new("Wird gelöscht …", "Deleting …");
/// Shown in a column whose folder does not exist.
pub const NOT_HERE_YET: Text = Text::new(
    "Diesen Ordner gibt es hier noch nicht.",
    "This folder doesn't exist here yet.",
);

/// Delete question.
pub const DELETE_ON_SERVER: Text = Text::new(
    "Auf dem Server gibt es keinen Papierkorb. Das lässt sich \
    nicht rückgängig machen.",
    "The server has no recycle bin. This can't be undone.",
);
/// Delete question.
pub const DELETE_ON_PC: Text = Text::new(
    "Sluice verschiebt die Auswahl in den Windows-Papierkorb.",
    "Sluice moves the selection to the Windows Recycle Bin.",
);
/// Delete button for the server.
pub const DELETE_FOR_GOOD: Text = Text::new("Endgültig löschen", "Delete permanently");
/// Delete button for this PC.
pub const TO_BIN: Text = Text::new("In den Papierkorb", "Move to Recycle Bin");
/// A file of this PC that could not be thrown away.
pub const NOT_DISCARDED: Text = Text::new(
    "Ließ sich nicht in den Papierkorb legen.",
    "Couldn't be moved to the Recycle Bin.",
);
/// Name error.
pub const NAME_TAKEN: Text = Text::new(
    "Eine Datei mit diesem Namen gibt es hier schon.",
    "There is already a file with this name here.",
);
/// Overwrite question for a download.
pub const OVERWRITE_LOCAL: Text = Text::new(
    "Auf diesem PC liegt eine neuere Fassung. Wenn du \
    herunterlädst, gehen deine lokalen Änderungen verloren.",
    "This PC has a newer version. If you download, your local changes are lost.",
);
/// Overwrite question for an upload.
pub const OVERWRITE_SERVER: Text = Text::new(
    "Auf dem Server liegt eine neuere Fassung. Wenn du \
    hochlädst, gehen die Änderungen dort verloren.",
    "The server has a newer version. If you upload, the changes there are lost.",
);
/// The same where the replaced file is kept.
pub const OVERWRITE_SERVER_KEPT: Text = Text::new(
    "Auf dem Server liegt eine neuere Fassung. Sluice \
    hebt die Fassung vom Server als frühere Version auf diesem PC auf.",
    "The server has a newer version. Sluice keeps the version of the server on this PC as an \
     earlier version.",
);
/// Overwrite button.
pub const OVERWRITE: Text = Text::new("Überschreiben", "Overwrite");
/// Question for folders that take no temporary file.
const DIRECT_FOLDER: Text = Text::new(
    "Der Ordner erlaubt keine Zwischendatei. Sluice kann direkt in \
    die Datei schreiben. Bricht die Übertragung dabei ab, bleibt sie unvollständig auf dem \
    Server.",
    "The folder doesn't allow a temporary file. Sluice can write straight into the file. If the \
     transfer breaks off, the file stays incomplete on the server.",
);
/// Question for servers that would leave a temporary file open to more people.
const DIRECT_PERMISSIONS: Text = Text::new(
    "Eine neue Datei wäre für mehr Leute zugänglich als die \
    vorhandene, und der Server lässt das nicht ändern. Sluice kann direkt in die vorhandene \
    Datei schreiben, dann bleiben die Rechte erhalten. Bricht die Übertragung dabei ab, \
    bleibt sie unvollständig auf dem Server.",
    "A new file would be open to more people than the existing one, and the server doesn't let \
     Sluice change that. Sluice can write straight into the existing file, which keeps its \
     permissions. If the transfer breaks off, the file stays incomplete on the server.",
);
/// Button of that question.
pub const WRITE_DIRECTLY: Text = Text::new("Direkt schreiben", "Write directly");

/// How many entries differ; `files_only` if none of them is a folder.
#[must_use]
pub fn changes(count: usize, files_only: bool) -> String {
    match language() {
        German => match (count, files_only) {
            (1, true) => "1 Datei ist neu oder geändert".into(),
            (1, false) => "1 Ordner ist neu oder geändert".into(),
            (_, true) => format!("{count} Dateien sind neu oder geändert"),
            (_, false) => format!("{count} Einträge sind neu oder geändert"),
        },
        English => match (count, files_only) {
            (1, true) => "1 file is new or changed".into(),
            (1, false) => "1 folder is new or changed".into(),
            (_, true) => format!("{count} files are new or changed"),
            (_, false) => format!("{count} items are new or changed"),
        },
    }
}

/// Last line of a column: what is in the folder and what of it is selected.
#[must_use]
pub fn folder_summary(
    count: usize,
    of: Option<usize>,
    chosen: usize,
    size: Option<&str>,
) -> String {
    let entries = match (language(), of) {
        (German, Some(1)) => format!("{count} von 1 Eintrag"),
        (German, Some(all)) => format!("{count} von {all} Einträgen"),
        (German, None) if count == 1 => "1 Eintrag".to_owned(),
        (German, None) => format!("{count} Einträge"),
        (English, Some(1)) => format!("{count} of 1 item"),
        (English, Some(all)) => format!("{count} of {all} items"),
        (English, None) if count == 1 => "1 item".to_owned(),
        (English, None) => format!("{count} items"),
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
    match language() {
        German => format!("{count} ausgewählt"),
        English => format!("{count} selected"),
    }
}

/// Heading of the delete question.
#[must_use]
pub fn delete_title(names: &[String], server: Option<&str>) -> String {
    match language() {
        German => {
            let from = server.map_or_else(String::new, |server| format!(" von {server}"));
            match names {
                [name] => format!("{name}{from} löschen?"),
                _ => format!("{} Einträge{from} löschen?", names.len()),
            }
        }
        English => {
            let from = server.map_or_else(String::new, |server| format!(" from {server}"));
            match names {
                [name] => format!("Delete {name}{from}?"),
                _ => format!("Delete {} items{from}?", names.len()),
            }
        }
    }
}

/// Heading of the overwrite question.
#[must_use]
pub fn overwrite_title(names: &[String]) -> String {
    match (language(), names) {
        (German, [name]) => format!("{name} überschreiben?"),
        (German, _) => format!("{} Dateien überschreiben?", names.len()),
        (English, [name]) => format!("Overwrite {name}?"),
        (English, _) => format!("Overwrite {} files?", names.len()),
    }
}

/// Heading of the question for writing directly.
#[must_use]
pub fn direct_title(names: &[String], server: &str) -> String {
    match (language(), names) {
        (German, [name]) => format!("{name} auf {server} direkt schreiben?"),
        (German, _) => format!("{} Dateien auf {server} direkt schreiben?", names.len()),
        (English, [name]) => format!("Write {name} on {server} directly?"),
        (English, _) => format!("Write {} files on {server} directly?", names.len()),
    }
}

/// Why writing into the file itself is what is left, and what that risks.
#[must_use]
pub fn direct_body(reason: DirectWrite) -> Text {
    match reason {
        DirectWrite::ClosedFolder => DIRECT_FOLDER,
        DirectWrite::Permissions => DIRECT_PERMISSIONS,
    }
}

/// What is wrong with a typed name.
#[must_use]
pub fn name_error(error: NameError) -> Text {
    match error {
        NameError::Empty => Text::new("Gib einen Namen ein.", "Enter a name."),
        NameError::Characters => Text::new(
            "Diese Zeichen sind nicht erlaubt: \\ / : * ? \" < > |",
            "These characters are not allowed: \\ / : * ? \" < > |",
        ),
        NameError::Reserved => Text::new(
            "Diesen Namen hat Windows für sich reserviert.",
            "Windows keeps this name for itself.",
        ),
        NameError::Trailing => Text::new(
            "Der Name darf nicht mit Punkt oder Leerzeichen enden.",
            "The name can't end with a dot or a space.",
        ),
    }
}

/// Why something on this PC could not be renamed or created.
#[must_use]
pub fn local_change_error(error: &std::io::Error) -> String {
    match error.kind() {
        std::io::ErrorKind::NotFound => {
            Text::new("Gibt es nicht mehr.", "No longer exists.").into()
        }
        std::io::ErrorKind::PermissionDenied => {
            Text::new("Keine Berechtigung.", "No permission.").into()
        }
        _ => match language() {
            German => format!("Das hat nicht geklappt: {error}"),
            English => format!("That didn't work: {error}"),
        },
    }
}

/// Why a change to a folder did not work, naming the entry.
#[must_use]
pub fn change_failed(name: &str, reason: &str) -> String {
    format!("{name}: {reason}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_read_like_german() {
        assert_eq!(changes(1, true), "1 Datei ist neu oder geändert");
        assert_eq!(changes(3, false), "3 Einträge sind neu oder geändert");
        assert_eq!(folder_summary(1, None, 0, None), "1 Eintrag");
        assert_eq!(
            folder_summary(12, Some(340), 0, None),
            "12 von 340 Einträgen"
        );
        assert_eq!(
            folder_summary(13, None, 2, Some("14,3 KB")),
            "13 Einträge, 2 ausgewählt (14,3 KB)"
        );
    }
}
