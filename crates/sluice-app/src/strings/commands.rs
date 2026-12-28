//! Texts of server commands: how they are saved in the form.

/// Heading of the section in the server form.
pub const COMMANDS_TITLE: &str = "Server-Befehle";
/// Labels of the three fields of a command.
pub const COMMAND_NAME: &str = "Name";
/// See above.
pub const COMMAND_LINE: &str = "Befehl";
/// See above.
pub const COMMAND_FOLDER: &str = "Ordner";
/// Field hints.
pub const COMMAND_NAME_HINT: &str = "Cache leeren";
/// See above.
pub const COMMAND_LINE_HINT: &str = "npm run build";
/// See above.
pub const COMMAND_FOLDER_HINT: &str = "Leer: der Ordner auf dem Server";
/// The button below the commands.
pub const ADD_COMMAND: &str = "Befehl hinzufügen";
/// Below the commands, which are saved as they are typed.
pub const COMMANDS_NOTE: &str =
    "Keine Passwörter eintragen, die Befehle werden lesbar gespeichert.";
/// A command without a name or without anything to run.
pub const NEED_COMMAND: &str = "Jeder Server-Befehl braucht einen Namen und einen Befehl.";
/// A command with a line break or another control character.
pub const BAD_COMMAND: &str = "Ein Server-Befehl ist eine Zeile ohne Steuerzeichen.";

/// The tab of the lower area.
pub const OUTPUT: &str = "Ausgabe";
/// The tab before anything has run.
pub const NOTHING_RAN: &str = "Hier erscheint die Ausgabe.\nBefehle startest du im Menü „Server“ \
    oder mit Strg+K.";
/// The buttons of a run.
pub const STOP_RUN: &str = "Stoppen";
/// See above.
pub const RUN_AGAIN: &str = "Noch einmal";
/// See above.
pub const COPY_OUTPUT: &str = "Kopieren";
/// Where a command runs that no folder is saved for.
pub const HOME_ON_SERVER: &str = "Benutzerordner";
/// How a run stands.
pub const STOPPING: &str = "Wird gestoppt …";
/// See above.
pub const STOPPED: &str = "Gestoppt";
/// See above.
pub const STOP_UNSURE: &str = "Stoppen nicht bestätigt";
/// See above.
pub const END_UNKNOWN: &str = "Ende unbekannt";
/// See above.
pub const CONNECTION_GONE: &str = "Verbindung verloren";
/// See above.
pub const NOT_RUN: &str = "Nicht ausgeführt";
/// A run that goes on without having written.
pub const NO_OUTPUT_YET: &str = "Läuft, noch keine Ausgabe.";
/// A run that ended well without having written.
pub const NO_OUTPUT: &str = "Fertig. Der Befehl hat nichts ausgegeben.";
/// The login only transfers files.
pub const NO_COMMANDS: &str = "Dieser Zugang führt keine Befehle aus.\nVermutlich erlaubt er nur \
    Dateiübertragungen.";
/// The server did not confirm that a stopped command ended.
pub const MAY_STILL_RUN: &str = "Der Server hat das Ende nicht bestätigt. Das Programm läuft \
    vielleicht noch.";
/// The server did not say how a command ended.
pub const NO_END_TOLD: &str = "Der Server hat nicht gesagt, wie der Befehl endete.";
/// The connection was lost while a command ran.
pub const LOST_WHILE_RUNNING: &str = "Die Verbindung ist weg. Ob der Befehl zu Ende lief, weiß \
    Sluice nicht.";
/// The button that confirms a command on a live server.
pub const RUN_COMMAND: &str = "Ausführen";
/// The kind of a command in the search.
pub const HIT_SERVER_COMMAND: &str = "Server-Befehl";

/// What a screen reader says of a line of error output, which is otherwise only marked.
#[must_use]
pub fn error_line(text: &str) -> String {
    format!("Fehlerausgabe: {text}")
}

/// A folder that a command cannot run in.
#[must_use]
pub fn no_folder(folder: &str) -> String {
    format!(
        "Den Ordner {folder} gibt es nicht oder er lässt sich nicht öffnen.\nDer Befehl wurde \
         nicht ausgeführt."
    )
}

/// A span of time, such as `2 min 5 s`.
#[must_use]
pub fn span(seconds: u64) -> String {
    let (hours, minutes, rest) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    match (hours, minutes) {
        (0, 0) => format!("{rest} s"),
        (0, _) => format!("{minutes} min {rest} s"),
        _ => format!("{hours} h {minutes} min"),
    }
}

/// The state of a run that goes on.
#[must_use]
pub fn running_for(seconds: u64) -> String {
    format!("Läuft seit {}", span(seconds))
}

/// The state of a run that ended well.
#[must_use]
pub fn done_in(seconds: u64) -> String {
    format!("Fertig in {}", span(seconds))
}

/// The state of a run that ended with another code.
#[must_use]
pub fn failed_with(code: u32) -> String {
    format!("Fehler, Code {code}")
}

/// The state of a run that something else ended with a signal.
#[must_use]
pub fn ended_by(signal: &str) -> String {
    format!("Fehler, Signal {signal}")
}

/// A command that is asked for while it runs.
#[must_use]
pub fn already_running(name: &str) -> String {
    format!("„{name}“ läuft schon.")
}

/// Heading of the question before a command on a live server.
#[must_use]
pub fn run_title(name: &str, server: &str) -> String {
    format!("„{name}“ auf {server} ausführen?")
}

/// Why closing or disconnecting asks while commands run.
#[must_use]
pub fn leave_while_running(count: usize) -> String {
    match count {
        1 => "Ein Server-Befehl läuft noch und wird gestoppt.".to_owned(),
        count => format!("{count} Server-Befehle laufen noch und werden gestoppt."),
    }
}

/// The title of the Windows message about a command.
#[must_use]
pub fn run_ended_title(name: &str, good: bool) -> String {
    if good {
        format!("„{name}“ ist fertig")
    } else {
        format!("„{name}“ ist fehlgeschlagen")
    }
}

/// The choice of the command that follows an upload, and its entry for none.
pub const AFTER_UPLOAD: &str = "Nach dem Hochladen";
/// See above.
pub const NOTHING_AFTER: &str = "Nichts ausführen";
/// Below the choice, once a command is chosen.
pub const AFTER_NOTE: &str =
    "Läuft, wenn alle Uploads angekommen sind. Speichern im Editor startet ihn nicht.";
/// The same for a live server.
pub const AFTER_NOTE_LIVE: &str =
    "Auf einem Live-Server läuft er nicht von selbst. Unten erscheint ein Knopf.";
/// In the status bar, before the button that runs the command.
pub const ALL_UPLOADED: &str = "Alles hochgeladen";
/// Runs the command although files are missing.
pub const RUN_ANYWAY: &str = "Trotzdem ausführen";
/// What a click on the state of the command does.
pub const SHOW_OUTPUT: &str = "Ausgabe zeigen";

/// The button that runs the command after upload.
#[must_use]
pub fn run_named(name: &str) -> String {
    format!("„{name}“ ausführen")
}

/// Why the command after upload did not run.
#[must_use]
pub fn not_run_missing(count: usize) -> String {
    match count {
        1 => "Nicht ausgeführt, 1 Datei fehlt".to_owned(),
        count => format!("Nicht ausgeführt, {count} Dateien fehlen"),
    }
}

/// How the command after upload stands.
#[must_use]
pub fn still_running(name: &str) -> String {
    format!("„{name}“ läuft …")
}

/// See above.
#[must_use]
pub fn went_well(name: &str) -> String {
    format!("„{name}“ fertig")
}

/// See above.
#[must_use]
pub fn went_wrong(name: &str) -> String {
    format!("„{name}“ fehlgeschlagen")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_span_of_time_names_its_two_largest_parts() {
        assert_eq!(span(0), "0 s");
        assert_eq!(span(59), "59 s");
        assert_eq!(span(125), "2 min 5 s");
        assert_eq!(span(3_780), "1 h 3 min");
    }
}
