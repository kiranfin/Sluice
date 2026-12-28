//! Texts of editing server files.

use super::{Text, language};
use sluice_core::UiLanguage::{English, German};

/// Toolbar button and menu entry.
pub const EDIT: Text = Text::new("Bearbeiten", "Edit");
/// Menu entry of a file that is open.
pub const FINISH_EDIT: Text = Text::new("Bearbeitung beenden", "End editing");
/// Behind the name of a server file that is open.
pub const OPEN_IN_EDITOR: Text = Text::new("im Editor offen", "open in the editor");
/// Status bar button.
pub const DONE: Text = Text::new("Fertig", "Done");
/// Button of a question and of the status bar.
pub const UPLOAD_NOW: Text = Text::new("Jetzt hochladen", "Upload now");

/// Said after more files were chosen than open at once.
#[must_use]
pub fn opened_only(most: usize, left: usize) -> String {
    match (language(), left) {
        (German, 1) => {
            format!("Sluice öffnet höchstens {most} Dateien auf einmal. Eine blieb zu.")
        }
        (German, _) => {
            format!("Sluice öffnet höchstens {most} Dateien auf einmal. {left} blieben zu.")
        }
        (English, 1) => {
            format!("Sluice opens at most {most} files at once. One stayed closed.")
        }
        (English, _) => {
            format!("Sluice opens at most {most} files at once. {left} stayed closed.")
        }
    }
}

/// Why a copy could not be made.
pub const NO_COPY: Text = Text::new(
    "Die Kopie auf diesem PC ließ sich nicht anlegen",
    "The copy on this PC couldn't be created",
);
/// Why a save could not be sent.
pub const COPY_GONE: Text = Text::new(
    "Die Datei auf diesem PC ist nicht mehr da",
    "The file on this PC is no longer there",
);
/// Why the last save was not sent when an edit ended.
pub const NOT_DECIDED: Text = Text::new(
    "Sie braucht eine Entscheidung von dir",
    "It needs a decision from you",
);

/// A server file that did not reach the editor.
#[must_use]
pub fn not_opened(name: &str, reason: &str) -> String {
    let reason = sentence(reason);
    match language() {
        German => format!("{name} konnte nicht geöffnet werden: {reason}"),
        English => format!("{name} couldn't be opened: {reason}"),
    }
}

/// The editor did not start.
#[must_use]
pub fn editor_failed(name: &str) -> String {
    match language() {
        German => format!(
            "Der Editor ließ sich für {name} nicht starten. Prüfe ihn in den Einstellungen."
        ),
        English => format!("The editor couldn't be started for {name}. Check it in the settings."),
    }
}

/// An edit that ended with changes that did not reach the server.
#[must_use]
pub fn kept_copy(name: &str, reason: &str) -> String {
    let reason = sentence(reason);
    match language() {
        German => format!(
            "{name} konnte nicht mehr hochgeladen werden: {reason} Die Kopie bleibt auf diesem \
             PC, beim nächsten Start bietet Sluice sie an."
        ),
        English => format!(
            "{name} could no longer be uploaded: {reason} The copy stays on this PC, Sluice \
             offers it at the next start."
        ),
    }
}

/// `text` with exactly one full stop.
fn sentence(text: &str) -> String {
    format!("{}.", text.trim_end_matches('.'))
}

/// Status bar while a file is fetched.
#[must_use]
pub fn edit_downloading(name: &str) -> String {
    match language() {
        German => format!("{name} wird geladen …"),
        English => format!("Loading {name} …"),
    }
}

/// Status bar while a file is open.
#[must_use]
pub fn edit_open(name: &str) -> String {
    match language() {
        German => format!("{name} ist im Editor offen. Beim Speichern lädt Sluice sie hoch."),
        English => format!("{name} is open in the editor. Sluice uploads it when you save."),
    }
}

/// Status bar while a file is open that has been uploaded before.
#[must_use]
pub fn edit_uploaded(name: &str, when: &str) -> String {
    match language() {
        German => format!("{name} ist im Editor offen. Zuletzt hochgeladen: {when}"),
        English => format!("{name} is open in the editor. Last uploaded: {when}"),
    }
}

/// Status bar while several files are open.
#[must_use]
pub fn edits_open(count: usize) -> String {
    match language() {
        German => {
            format!("{count} Dateien sind im Editor offen. Beim Speichern lädt Sluice sie hoch.")
        }
        English => {
            format!("{count} files are open in the editor. Sluice uploads them when you save.")
        }
    }
}

/// Status bar while a save is sent.
#[must_use]
pub fn edit_uploading(name: &str) -> String {
    match language() {
        German => format!("{name} wird hochgeladen …"),
        English => format!("Uploading {name} …"),
    }
}

/// Status bar after a save that did not arrive.
#[must_use]
pub fn edit_failed(name: &str, server: &str, reason: &str) -> String {
    let reason = sentence(reason);
    match language() {
        German => format!(
            "{name} ist nicht auf {server} angekommen: {reason} Die Kopie bleibt auf diesem PC."
        ),
        English => {
            format!("{name} did not arrive on {server}: {reason} The copy stays on this PC.")
        }
    }
}

/// Status bar while the user holds a save back.
#[must_use]
pub fn edit_held(name: &str, server: &str) -> String {
    match language() {
        German => format!("{name} ist noch nicht auf {server}."),
        English => format!("{name} is not on {server} yet."),
    }
}

/// Status bar while a leftover waits for its connection.
#[must_use]
pub fn edit_parked(name: &str, server: &str) -> String {
    match language() {
        German => format!("{name} wartet auf die Verbindung zu {server}."),
        English => format!("{name} is waiting for the connection to {server}."),
    }
}

/// Status bar while a question waits.
#[must_use]
pub fn edit_asks(name: &str) -> String {
    match language() {
        German => format!("{name} wartet auf deine Antwort."),
        English => format!("{name} is waiting for your answer."),
    }
}

/// Heading when the server file is not the one that was opened.
#[must_use]
pub fn conflict_title(name: &str, server: &str) -> String {
    match language() {
        German => format!("{name} auf {server} wurde geändert"),
        English => format!("{name} on {server} has been changed"),
    }
}

/// Heading when the server file is gone.
#[must_use]
pub fn gone_title(name: &str, server: &str) -> String {
    match language() {
        German => format!("{name} gibt es auf {server} nicht mehr"),
        English => format!("{name} no longer exists on {server}"),
    }
}

/// What a changed server file means.
pub const CONFLICT_BODY: Text = Text::new(
    "Seit du die Datei geöffnet hast, hat sie sich auf dem Server \
    geändert. Beim Überschreiben gehen diese Änderungen verloren. Behältst du beide, legt Sluice \
    deine Fassung daneben und lädt dorthin hoch.",
    "The file has changed on the server since you opened it. Overwriting loses those changes. If \
     you keep both, Sluice puts your version next to it and uploads there.",
);
/// The same where the replaced file is kept.
pub const CONFLICT_BODY_KEPT: Text = Text::new(
    "Seit du die Datei geöffnet hast, hat sie sich auf dem \
    Server geändert. Behältst du beide, legt Sluice deine Fassung daneben und lädt dorthin \
    hoch. Beim Überschreiben hebt Sluice die Fassung vom Server als frühere Version auf diesem \
    PC auf.",
    "The file has changed on the server since you opened it. If you keep both, Sluice puts your \
     version next to it and uploads there. When overwriting, Sluice keeps the version of the \
     server on this PC as an earlier version.",
);
/// What a vanished server file means.
pub const GONE_BODY: Text = Text::new(
    "Seit du die Datei geöffnet hast, wurde sie auf dem Server \
    gelöscht oder umbenannt.",
    "The file has been deleted or renamed on the server since you opened it.",
);
/// The changed file as it is now.
#[must_use]
pub fn on_server_now(when: &str, size: &str) -> String {
    match language() {
        German => format!("Auf dem Server liegt jetzt: {size}, {when}"),
        English => format!("Now on the server: {size}, {when}"),
    }
}
/// Button that keeps the server's and the user's version.
pub const KEEP_BOTH: Text = Text::new("Beide behalten", "Keep both");
/// Button that uploads a file that is gone on the server.
pub const RECREATE: Text = Text::new("Wieder anlegen", "Create again");
/// Added to the question for writing directly.
pub const DIRECT_ONCE: Text = Text::new(
    "Sluice fragt für diese Bearbeitung nicht noch einmal.",
    "Sluice won't ask again for this edit.",
);

/// Page of the settings.
pub const PAGE_EDITOR: Text = Text::new("Editor", "Editor");
/// Setting name.
pub const EDIT_WITH: Text = Text::new("Bearbeiten öffnet", "Edit opens");
/// Value of that setting.
pub const EDIT_WITH_SLUICE: Text = Text::new("Editor in Sluice", "The editor of Sluice");
/// Value of that setting.
pub const EDIT_WITH_PROGRAM: Text = Text::new("Externes Programm", "An external program");
/// What the editor in Sluice does.
pub const EDIT_WITH_SLUICE_NOTE: Text = Text::new(
    "Sluice öffnet die Datei selbst und lädt sie beim \
    Speichern hoch. Mit der rechten Maustaste öffnest du sie weiterhin auch in einem anderen \
    Programm.",
    "Sluice opens the file itself and uploads it when you save. With the right mouse button you \
     can still open it in another program.",
);
/// Setting name.
pub const EDITOR_SIZE: Text = Text::new("Schriftgröße", "Font size");
/// Setting name.
pub const EDITOR_WRAP: Text = Text::new("Lange Zeilen umbrechen", "Wrap long lines");
/// Entry of the menu of a server file, beside "Bearbeiten".
pub const EDIT_OUTSIDE_ENTRY: Text = Text::new(
    "Mit externem Programm bearbeiten",
    "Edit with an external program",
);
/// Setting name.
pub const EDITOR_PROGRAM: Text = Text::new("Programm", "Program");
/// Shown while no program is chosen.
pub const EDITOR_DEFAULT: Text = Text::new("Windows-Zuordnung", "Windows default");
/// Button that goes back to the default.
pub const EDITOR_RESET: Text = Text::new("Zurücksetzen", "Reset");
/// What happens without a chosen program.
pub const EDITOR_NOTE: Text = Text::new(
    "Ohne eigene Wahl öffnet Sluice reine Textdateien mit dem \
    Programm, das Windows dafür kennt, und alle anderen mit dem Windows-Editor. So wird nie eine \
    Datei vom Server ausgeführt.",
    "Without your own choice Sluice opens plain text files with the program Windows knows for \
     them, and all others with Notepad. That way a file from the server is never run.",
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reasons_end_with_one_full_stop() {
        assert_eq!(sentence("Keine Berechtigung"), "Keine Berechtigung.");
        assert_eq!(sentence("Getrennt."), "Getrennt.");
    }
}
