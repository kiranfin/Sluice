//! Texts about files of this PC in the editor.

use super::{Text, language};
use sluice_core::UiLanguage::{English, German};

/// Footer note after a file of this PC was read again because another program wrote it.
pub const RELOADED: Text = Text::new("Neu geladen", "Reloaded");
/// Bar above a file that another program wrote while there is unsaved text.
pub const CHANGED_OUTSIDE: Text = Text::new(
    "Ein anderes Programm hat die Datei geändert.",
    "Another program has changed the file.",
);
/// Bar above a file that is not there any more.
pub const GONE_OUTSIDE: Text = Text::new(
    "Die Datei gibt es nicht mehr. Beim Speichern legt Sluice sie \
    wieder an.",
    "The file no longer exists. Saving creates it again.",
);
/// Takes what the other program left in the file.
pub const RELOAD: Text = Text::new("Neu laden", "Reload");
/// Compares it with the text in the editor.
pub const COMPARE_OUTSIDE: Text = Text::new("Unterschiede", "Differences");
/// Saves a file of this PC and sends it to the server of its folder.
pub const SAVE_AND_UPLOAD: Text = Text::new("Speichern und hochladen", "Save and upload");
/// Saves a file of this PC.
pub const SAVE_HERE_TIP: Text = Text::new(
    "Auf diesem PC speichern (Strg+S)",
    "Save on this PC (Ctrl+S)",
);
/// Why a file of this PC cannot be shown after all.
pub const GROWN_TOO_LARGE: Text = Text::new(
    "Die Datei ist jetzt größer als 10 MB.",
    "The file is now larger than 10 MB.",
);
/// Why the upload of a saved file did not start.
pub const UPLOAD_WAITS: Text = Text::new(
    "Gespeichert, aber nicht hochgeladen: Der Tab ist gerade mit \
    etwas anderem beschäftigt.",
    "Saved, but not uploaded: the tab is busy with something else right now.",
);

/// The tooltip of the button that saves and uploads.
#[must_use]
pub fn save_and_upload_tip(server: &str, live: bool) -> String {
    let mark = match language() {
        _ if !live => "",
        German => " (Live-Server)",
        English => " (live server)",
    };
    match language() {
        German => format!("Speichern und nach {server}{mark} hochladen"),
        English => format!("Save and upload to {server}{mark}"),
    }
}

/// Footer note after a save went into a file beside.
#[must_use]
pub fn saved_as(name: &str) -> String {
    match language() {
        German => format!("Gespeichert als {name}"),
        English => format!("Saved as {name}"),
    }
}

/// Why a file of this PC cannot be read.
#[must_use]
pub fn unread(kind: std::io::ErrorKind) -> Text {
    match kind {
        std::io::ErrorKind::NotFound => Text::new(
            "Die Datei gibt es nicht mehr.",
            "The file no longer exists.",
        ),
        std::io::ErrorKind::PermissionDenied => Text::new(
            "Du darfst diese Datei nicht lesen.",
            "You are not allowed to read this file.",
        ),
        _ => Text::new(
            "Die Datei lässt sich nicht lesen.",
            "The file can't be read.",
        ),
    }
}

/// Why Windows refused something, in words. Its own message ends in a number and belongs
/// into the log.
#[must_use]
pub fn local_reason(error: &std::io::Error) -> Text {
    use std::io::ErrorKind;
    // Another program holds the file, or a part of it.
    if let Some(32 | 33) = error.raw_os_error() {
        return Text::new(
            "Ein anderes Programm hält die Datei offen.",
            "Another program has the file open.",
        );
    }
    match error.kind() {
        ErrorKind::NotFound => Text::new("Gibt es nicht mehr.", "No longer exists."),
        ErrorKind::PermissionDenied => Text::new("Keine Berechtigung.", "No permission."),
        ErrorKind::AlreadyExists => Text::new(
            "Unter diesem Namen gibt es schon etwas.",
            "Something with this name is there already.",
        ),
        ErrorKind::StorageFull | ErrorKind::QuotaExceeded => Text::new(
            "Auf dem Laufwerk ist kein Platz mehr.",
            "The drive is full.",
        ),
        ErrorKind::ReadOnlyFilesystem => Text::new(
            "Das Laufwerk ist schreibgeschützt.",
            "The drive is read-only.",
        ),
        ErrorKind::DirectoryNotEmpty => {
            Text::new("Der Ordner ist nicht leer.", "The folder isn't empty.")
        }
        ErrorKind::InvalidFilename => Text::new(
            "Windows nimmt diesen Namen nicht an.",
            "Windows doesn't accept this name.",
        ),
        _ => Text::new(
            "Windows hat das abgelehnt. Näheres steht im Protokoll.",
            "Windows refused this. The log has the details.",
        ),
    }
}

/// Why a file of this PC was not saved, for the footer.
#[must_use]
pub fn unwritten(why: &sluice_core::Unwritten) -> Text {
    use sluice_core::Unwritten;
    match why {
        Unwritten::ReadOnly => Text::new(
            "Nicht gespeichert: Die Datei ist schreibgeschützt.",
            "Not saved: the file is read-only.",
        ),
        Unwritten::InUse => Text::new(
            "Nicht gespeichert: Ein anderes Programm hält die Datei offen.",
            "Not saved: another program has the file open.",
        ),
        Unwritten::Gone => Text::new(
            "Nicht gespeichert: Der Ordner der Datei ist nicht mehr da.",
            "Not saved: the folder of the file is gone.",
        ),
        Unwritten::Exists | Unwritten::Failed(_) => Text::new(
            "Nicht gespeichert: Das Schreiben ging schief.",
            "Not saved: writing didn't work.",
        ),
    }
}

/// Heading of the question before a save would go over what another program wrote.
#[must_use]
pub fn outside_title(name: &str) -> String {
    match language() {
        German => format!("{name} wurde geändert"),
        English => format!("{name} has been changed"),
    }
}
/// What that question is about.
pub const OUTSIDE_BODY: Text = Text::new(
    "Ein anderes Programm hat die Datei geändert, seit du sie \
    geöffnet hast. Beim Überschreiben gehen diese Änderungen verloren. Behältst du beide, legt \
    Sluice deine Fassung daneben.",
    "Another program has changed the file since you opened it. Overwriting loses those changes. \
     If you keep both, Sluice puts your version next to it.",
);

/// What the question about unsaved text of an earlier run says for a file of this PC.
#[must_use]
pub fn leftover_local_body(path: &str) -> String {
    match language() {
        German => format!("Beim letzten Mal wurde Text in {path} nicht gespeichert."),
        English => format!("Last time text in {path} was not saved."),
    }
}

/// Heading of the offer of unsaved text of a file of this PC.
#[must_use]
pub fn leftover_local_title(name: &str) -> String {
    match language() {
        German => format!("{name} wurde nicht gespeichert"),
        English => format!("{name} was not saved"),
    }
}

/// Status bar word about a file of this PC whose save failed.
#[must_use]
pub fn not_saved_here(name: &str) -> String {
    match language() {
        German => format!("{name} wurde nicht gespeichert"),
        English => format!("{name} was not saved"),
    }
}

/// Why quitting asks while files of this PC hold text that is not saved.
#[must_use]
pub fn quit_while_unsaved(names: &[&str]) -> String {
    match (language(), names) {
        (German, [name]) => format!(
            "Änderungen an {name} sind noch nicht gespeichert. Sluice behält den Text und \
             bietet ihn beim nächsten Start an."
        ),
        (German, _) => format!(
            "Änderungen an {} Dateien dieses PCs sind noch nicht gespeichert. Sluice behält die \
             Texte und bietet sie beim nächsten Start an.",
            names.len()
        ),
        (English, [name]) => format!(
            "Changes to {name} are not saved yet. Sluice keeps the text and offers it at the \
             next start."
        ),
        (English, _) => format!(
            "Changes to {} files on this PC are not saved yet. Sluice keeps the texts and \
             offers them at the next start.",
            names.len()
        ),
    }
}

/// Status bar word about a file of this PC that was removed while it is open.
#[must_use]
pub fn gone_here(name: &str) -> String {
    match language() {
        German => format!("{name} gibt es nicht mehr"),
        English => format!("{name} no longer exists"),
    }
}

#[cfg(test)]
mod tests {
    use std::io::Error;

    use super::*;

    #[test]
    fn a_refusal_of_windows_is_said_without_its_number() {
        for code in [5, 32, 112, 1234] {
            let said = local_reason(&Error::from_raw_os_error(code)).get();
            assert!(!said.contains("os error"), "{said}");
        }
        let held = local_reason(&Error::from_raw_os_error(32)).get();
        assert!(held.contains("offen") || held.contains("open"), "{held}");
    }
}
