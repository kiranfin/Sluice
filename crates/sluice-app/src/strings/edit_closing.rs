//! The questions before something edited is left behind.

use sluice_core::UiLanguage::{English, German};

use super::{Text, language};

/// Heading before ending an edit with changes that are not uploaded.
#[must_use]
pub fn finish_title(name: &str) -> String {
    match language() {
        German => format!("{name} ist noch nicht hochgeladen"),
        English => format!("{name} is not uploaded yet"),
    }
}
/// What ending it means.
pub const FINISH_BODY: Text = Text::new(
    "Nach dem Beenden lädt Sluice die Datei nicht mehr hoch. Die \
    Kopie bleibt auf diesem PC, und beim nächsten Start bietet Sluice sie an.",
    "After ending, Sluice no longer uploads the file. The copy stays on this PC, and Sluice \
     offers it at the next start.",
);

/// Heading of the offer after a crash or an upload that never worked.
#[must_use]
pub fn leftover_title(name: &str) -> String {
    match language() {
        German => format!("{name} wurde nicht hochgeladen"),
        English => format!("{name} was not uploaded"),
    }
}
/// What is left over.
#[must_use]
pub fn leftover_body(server: &str, path: &str) -> String {
    match language() {
        German => format!(
            "Von der letzten Bearbeitung liegt auf diesem PC noch eine Fassung, deren \
             Änderungen nicht auf {server} sind ({path})."
        ),
        English => format!(
            "This PC still has a version from the last edit whose changes are not on {server} \
             ({path})."
        ),
    }
}
/// What is left over of a server that has been removed.
#[must_use]
pub fn leftover_orphan(server: &str, file: &str) -> String {
    match language() {
        German => format!(
            "Die Änderungen sind nicht auf dem Server, und {server} gibt es in Sluice nicht \
             mehr. Die Datei liegt unter {file}"
        ),
        English => format!(
            "The changes are not on the server, and {server} no longer exists in Sluice. The \
             file is at {file}"
        ),
    }
}
/// Button that goes on editing, also a leftover.
pub const RESUME: Text = Text::new("Weiter bearbeiten", "Continue editing");
/// Button that asks again at the next start.
pub const LATER: Text = Text::new("Später", "Later");

/// Asked before quitting while saved changes are not on the server.
#[must_use]
pub fn quit_while_unsent(names: &[&str]) -> String {
    match (language(), names) {
        (German, [name]) => format!(
            "Änderungen an {name} sind noch nicht auf dem Server. Sluice behält die Kopie und \
             bietet sie beim nächsten Start an."
        ),
        (German, _) => format!(
            "Änderungen an {} Dateien sind noch nicht auf dem Server. Sluice behält die Kopien \
             und bietet sie beim nächsten Start an.",
            names.len()
        ),
        (English, [name]) => format!(
            "Changes to {name} are not on the server yet. Sluice keeps the copy and offers it \
             at the next start."
        ),
        (English, _) => format!(
            "Changes to {} files are not on the server yet. Sluice keeps the copies and offers \
             them at the next start.",
            names.len()
        ),
    }
}

/// Why closing or disconnecting stops edits.
#[must_use]
pub fn leave_while_editing(names: &[&str]) -> String {
    match (language(), names) {
        (German, [name]) => format!(
            "{name} ist noch im Editor offen. Danach lädt Sluice die Datei beim Speichern \
             nicht mehr hoch."
        ),
        (German, _) => format!(
            "{} Dateien sind noch im Editor offen. Danach lädt Sluice sie beim Speichern nicht \
             mehr hoch.",
            names.len()
        ),
        (English, [name]) => format!(
            "{name} is still open in the editor. After this Sluice no longer uploads the file \
             when you save."
        ),
        (English, _) => format!(
            "{} files are still open in the editor. After this Sluice no longer uploads them \
             when you save.",
            names.len()
        ),
    }
}

/// Heading before disconnecting a tab with something under way.
#[must_use]
pub fn disconnect_title(tab: &str) -> String {
    match language() {
        German => format!("{tab} trennen?"),
        English => format!("Disconnect {tab}?"),
    }
}
