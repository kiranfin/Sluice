//! Texts of editing server files.

/// Toolbar button and menu entry.
pub const EDIT: &str = "Bearbeiten";
/// Menu entry of a file that is open.
pub const FINISH_EDIT: &str = "Bearbeitung beenden";
/// Behind the name of a server file that is open.
pub const OPEN_IN_EDITOR: &str = "im Editor offen";
/// Status bar button.
pub const DONE: &str = "Fertig";
/// Button of a question and of the status bar.
pub const UPLOAD_NOW: &str = "Jetzt hochladen";

/// Said after more files were chosen than open at once.
#[must_use]
pub fn opened_only(most: usize, left: usize) -> String {
    let rest = if left == 1 {
        "Eine blieb zu.".to_owned()
    } else {
        format!("{left} blieben zu.")
    };
    format!("Sluice öffnet höchstens {most} Dateien auf einmal. {rest}")
}

/// Why a copy could not be made.
pub const NO_COPY: &str = "Die Kopie auf diesem PC ließ sich nicht anlegen";
/// Why a save could not be sent.
pub const COPY_GONE: &str = "Die Datei auf diesem PC ist nicht mehr da";
/// Why the last save was not sent when an edit ended.
pub const NOT_DECIDED: &str = "Sie braucht eine Entscheidung von dir";

/// A server file that did not reach the editor.
#[must_use]
pub fn not_opened(name: &str, reason: &str) -> String {
    format!("{name} konnte nicht geöffnet werden: {}", sentence(reason))
}

/// The editor did not start.
#[must_use]
pub fn editor_failed(name: &str) -> String {
    format!("Der Editor ließ sich für {name} nicht starten. Prüfe ihn in den Einstellungen.")
}

/// An edit that ended with changes that did not reach the server.
#[must_use]
pub fn kept_copy(name: &str, reason: &str) -> String {
    format!(
        "{name} konnte nicht mehr hochgeladen werden: {} Die Kopie bleibt auf diesem PC, beim \
         nächsten Start bietet Sluice sie an.",
        sentence(reason)
    )
}

/// `text` with exactly one full stop.
fn sentence(text: &str) -> String {
    format!("{}.", text.trim_end_matches('.'))
}

/// Status bar while a file is fetched.
#[must_use]
pub fn edit_downloading(name: &str) -> String {
    format!("{name} wird geladen …")
}

/// Status bar while a file is open.
#[must_use]
pub fn edit_open(name: &str) -> String {
    format!("{name} ist im Editor offen. Beim Speichern lädt Sluice sie hoch.")
}

/// Status bar while a file is open that has been uploaded before.
#[must_use]
pub fn edit_uploaded(name: &str, when: &str) -> String {
    format!("{name} ist im Editor offen. Zuletzt hochgeladen: {when}")
}

/// Status bar while several files are open.
#[must_use]
pub fn edits_open(count: usize) -> String {
    format!("{count} Dateien sind im Editor offen. Beim Speichern lädt Sluice sie hoch.")
}

/// Status bar while a save is sent.
#[must_use]
pub fn edit_uploading(name: &str) -> String {
    format!("{name} wird hochgeladen …")
}

/// Status bar after a save that did not arrive.
#[must_use]
pub fn edit_failed(name: &str, server: &str, reason: &str) -> String {
    format!(
        "{name} ist nicht auf {server} angekommen: {} Die Kopie bleibt auf diesem PC.",
        sentence(reason)
    )
}

/// Status bar while the user holds a save back.
#[must_use]
pub fn edit_held(name: &str, server: &str) -> String {
    format!("{name} ist noch nicht auf {server}.")
}

/// Status bar while a leftover waits for its connection.
#[must_use]
pub fn edit_parked(name: &str, server: &str) -> String {
    format!("{name} wartet auf die Verbindung zu {server}.")
}

/// Status bar while a question waits.
#[must_use]
pub fn edit_asks(name: &str) -> String {
    format!("{name} wartet auf deine Antwort.")
}

/// Heading when the server file is not the one that was opened.
#[must_use]
pub fn conflict_title(name: &str, server: &str) -> String {
    format!("{name} auf {server} wurde geändert")
}

/// Heading when the server file is gone.
#[must_use]
pub fn gone_title(name: &str, server: &str) -> String {
    format!("{name} gibt es auf {server} nicht mehr")
}

/// What a changed server file means.
pub const CONFLICT_BODY: &str = "Seit du die Datei geöffnet hast, hat sie sich auf dem Server \
    geändert. Beim Überschreiben gehen diese Änderungen verloren. Behältst du beide, legt Sluice \
    deine Fassung daneben und lädt dorthin hoch.";
/// The same where the replaced file is kept.
pub const CONFLICT_BODY_KEPT: &str = "Seit du die Datei geöffnet hast, hat sie sich auf dem \
    Server geändert. Behältst du beide, legt Sluice deine Fassung daneben und lädt dorthin \
    hoch. Beim Überschreiben hebt Sluice die Fassung vom Server als frühere Version auf diesem \
    PC auf.";
/// What a vanished server file means.
pub const GONE_BODY: &str = "Seit du die Datei geöffnet hast, wurde sie auf dem Server \
    gelöscht oder umbenannt.";
/// The changed file as it is now.
#[must_use]
pub fn on_server_now(when: &str, size: &str) -> String {
    format!("Auf dem Server liegt jetzt: {size}, {when}")
}
/// Button that keeps the server's and the user's version.
pub const KEEP_BOTH: &str = "Beide behalten";
/// Button that uploads a file that is gone on the server.
pub const RECREATE: &str = "Wieder anlegen";
/// Added to the question for writing directly.
pub const DIRECT_ONCE: &str = "Sluice fragt für diese Bearbeitung nicht noch einmal.";

/// Heading before ending an edit with changes that are not uploaded.
#[must_use]
pub fn finish_title(name: &str) -> String {
    format!("{name} ist noch nicht hochgeladen")
}
/// What ending it means.
pub const FINISH_BODY: &str = "Nach dem Beenden lädt Sluice die Datei nicht mehr hoch. Die \
    Kopie bleibt auf diesem PC, und beim nächsten Start bietet Sluice sie an.";

/// Heading of the offer after a crash or an upload that never worked.
#[must_use]
pub fn leftover_title(name: &str) -> String {
    format!("{name} wurde nicht hochgeladen")
}
/// What is left over.
#[must_use]
pub fn leftover_body(server: &str, path: &str) -> String {
    format!(
        "Von der letzten Bearbeitung liegt auf diesem PC noch eine Fassung, deren Änderungen \
         nicht auf {server} sind ({path})."
    )
}
/// What is left over of a server that has been removed.
#[must_use]
pub fn leftover_orphan(server: &str, file: &str) -> String {
    format!(
        "Die Änderungen sind nicht auf dem Server, und {server} gibt es in Sluice nicht mehr. \
         Die Datei liegt unter {file}"
    )
}
/// Button that goes on editing, also a leftover.
pub const RESUME: &str = "Weiter bearbeiten";
/// Button that asks again at the next start.
pub const LATER: &str = "Später";

/// Asked before quitting while saved changes are not on the server.
#[must_use]
pub fn quit_while_unsent(names: &[&str]) -> String {
    match names {
        [name] => format!(
            "Änderungen an {name} sind noch nicht auf dem Server. Sluice behält die Kopie und \
             bietet sie beim nächsten Start an."
        ),
        _ => format!(
            "Änderungen an {} Dateien sind noch nicht auf dem Server. Sluice behält die Kopien \
             und bietet sie beim nächsten Start an.",
            names.len()
        ),
    }
}

/// Why closing or disconnecting stops edits.
#[must_use]
pub fn leave_while_editing(names: &[&str]) -> String {
    match names {
        [name] => format!(
            "{name} ist noch im Editor offen. Danach lädt Sluice die Datei beim Speichern nicht \
             mehr hoch."
        ),
        _ => format!(
            "{} Dateien sind noch im Editor offen. Danach lädt Sluice sie beim Speichern nicht \
             mehr hoch.",
            names.len()
        ),
    }
}

/// Heading before disconnecting a tab with something under way.
#[must_use]
pub fn disconnect_title(tab: &str) -> String {
    format!("{tab} trennen?")
}

/// Page of the settings.
pub const PAGE_EDITOR: &str = "Editor";
/// Setting name.
pub const EDIT_WITH: &str = "Bearbeiten öffnet";
/// Value of that setting.
pub const EDIT_WITH_SLUICE: &str = "Editor in Sluice";
/// Value of that setting.
pub const EDIT_WITH_PROGRAM: &str = "Externes Programm";
/// What the editor in Sluice does.
pub const EDIT_WITH_SLUICE_NOTE: &str = "Sluice öffnet die Datei selbst und lädt sie beim \
    Speichern hoch. Mit der rechten Maustaste öffnest du sie weiterhin auch in einem anderen \
    Programm.";
/// Setting name.
pub const EDITOR_SIZE: &str = "Schriftgröße";
/// Setting name.
pub const EDITOR_WRAP: &str = "Lange Zeilen umbrechen";
/// Entry of the menu of a server file, beside "Bearbeiten".
pub const EDIT_OUTSIDE_ENTRY: &str = "Mit externem Programm bearbeiten";
/// Setting name.
pub const EDITOR_PROGRAM: &str = "Programm";
/// Shown while no program is chosen.
pub const EDITOR_DEFAULT: &str = "Windows-Zuordnung";
/// Button that goes back to the default.
pub const EDITOR_RESET: &str = "Zurücksetzen";
/// What happens without a chosen program.
pub const EDITOR_NOTE: &str = "Ohne eigene Wahl öffnet Sluice reine Textdateien mit dem \
    Programm, das Windows dafür kennt, und alle anderen mit dem Windows-Editor. So wird nie eine \
    Datei vom Server ausgeführt.";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reasons_end_with_one_full_stop() {
        assert_eq!(sentence("Keine Berechtigung"), "Keine Berechtigung.");
        assert_eq!(sentence("Getrennt."), "Getrennt.");
    }
}
