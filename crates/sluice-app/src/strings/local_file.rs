//! Texts about files of this PC in the editor.

/// Footer note after a file of this PC was read again because another program wrote it.
pub const RELOADED: &str = "Neu geladen";
/// Bar above a file that another program wrote while there is unsaved text.
pub const CHANGED_OUTSIDE: &str = "Ein anderes Programm hat die Datei geändert.";
/// Bar above a file that is not there any more.
pub const GONE_OUTSIDE: &str = "Die Datei gibt es nicht mehr. Beim Speichern legt Sluice sie \
    wieder an.";
/// Takes what the other program left in the file.
pub const RELOAD: &str = "Neu laden";
/// Compares it with the text in the editor.
pub const COMPARE_OUTSIDE: &str = "Unterschiede";
/// Saves a file of this PC and sends it to the server of its folder.
pub const SAVE_AND_UPLOAD: &str = "Speichern und hochladen";
/// Saves a file of this PC.
pub const SAVE_HERE_TIP: &str = "Auf diesem PC speichern (Strg+S)";
/// Why a file of this PC cannot be shown after all.
pub const GROWN_TOO_LARGE: &str = "Die Datei ist jetzt größer als 10 MB.";
/// Why the upload of a saved file did not start.
pub const UPLOAD_WAITS: &str = "Gespeichert, aber nicht hochgeladen: Der Tab ist gerade mit \
    etwas anderem beschäftigt.";

/// The tooltip of the button that saves and uploads.
#[must_use]
pub fn save_and_upload_tip(server: &str, live: bool) -> String {
    let mark = if live { " (Live-Server)" } else { "" };
    format!("Speichern und nach {server}{mark} hochladen")
}

/// Footer note after a save went into a file beside.
#[must_use]
pub fn saved_as(name: &str) -> String {
    format!("Gespeichert als {name}")
}

/// Why a file of this PC cannot be read.
#[must_use]
pub fn unread(kind: std::io::ErrorKind) -> &'static str {
    match kind {
        std::io::ErrorKind::NotFound => "Die Datei gibt es nicht mehr.",
        std::io::ErrorKind::PermissionDenied => "Du darfst diese Datei nicht lesen.",
        _ => "Die Datei lässt sich nicht lesen.",
    }
}

/// Why a file of this PC was not saved, for the footer.
#[must_use]
pub fn unwritten(why: &sluice_core::Unwritten) -> &'static str {
    use sluice_core::Unwritten;
    match why {
        Unwritten::ReadOnly => "Nicht gespeichert: Die Datei ist schreibgeschützt.",
        Unwritten::InUse => "Nicht gespeichert: Ein anderes Programm hält die Datei offen.",
        Unwritten::Gone => "Nicht gespeichert: Der Ordner der Datei ist nicht mehr da.",
        Unwritten::Exists | Unwritten::Failed(_) => "Nicht gespeichert: Das Schreiben ging schief.",
    }
}

/// Heading of the question before a save would go over what another program wrote.
#[must_use]
pub fn outside_title(name: &str) -> String {
    format!("{name} wurde geändert")
}
/// What that question is about.
pub const OUTSIDE_BODY: &str = "Ein anderes Programm hat die Datei geändert, seit du sie \
    geöffnet hast. Beim Überschreiben gehen diese Änderungen verloren. Behältst du beide, legt \
    Sluice deine Fassung daneben.";

/// What the question about unsaved text of an earlier run says for a file of this PC.
#[must_use]
pub fn leftover_local_body(path: &str) -> String {
    format!("Beim letzten Mal wurde Text in {path} nicht gespeichert.")
}

/// Heading of the offer of unsaved text of a file of this PC.
#[must_use]
pub fn leftover_local_title(name: &str) -> String {
    format!("{name} wurde nicht gespeichert")
}

/// Status bar word about a file of this PC whose save failed.
#[must_use]
pub fn not_saved_here(name: &str) -> String {
    format!("{name} wurde nicht gespeichert")
}

/// Why quitting asks while files of this PC hold text that is not saved.
#[must_use]
pub fn quit_while_unsaved(names: &[&str]) -> String {
    match names {
        [name] => format!(
            "Änderungen an {name} sind noch nicht gespeichert. Sluice behält den Text und \
             bietet ihn beim nächsten Start an."
        ),
        _ => format!(
            "Änderungen an {} Dateien dieses PCs sind noch nicht gespeichert. Sluice behält die \
             Texte und bietet sie beim nächsten Start an.",
            names.len()
        ),
    }
}

/// Status bar word about a file of this PC that was removed while it is open.
#[must_use]
pub fn gone_here(name: &str) -> String {
    format!("{name} gibt es nicht mehr")
}
