//! Texts of server commands: how they are saved in the form.

use super::{Text, language};
use sluice_core::UiLanguage::{English, German};

/// Heading of the section in the server form.
pub const COMMANDS_TITLE: Text = Text::new("Server-Befehle", "Server commands");
/// Labels of the three fields of a command.
pub const COMMAND_NAME: Text = Text::new("Name", "Name");
/// See above.
pub const COMMAND_LINE: Text = Text::new("Befehl", "Command");
/// See above.
pub const COMMAND_FOLDER: Text = Text::new("Ordner", "Folder");
/// Field hints.
pub const COMMAND_NAME_HINT: Text = Text::new("Cache leeren", "Clear the cache");
/// See above.
pub const COMMAND_LINE_HINT: Text = Text::new("npm run build", "npm run build");
/// See above.
pub const COMMAND_FOLDER_HINT: Text = Text::new(
    "Leer: der Ordner auf dem Server",
    "Empty: the folder on the server",
);
/// The button below the commands.
pub const ADD_COMMAND: Text = Text::new("Befehl hinzufügen", "Add command");
/// Below the commands, which are saved as they are typed.
pub const COMMANDS_NOTE: Text = Text::new(
    "Keine Passwörter eintragen, die Befehle werden lesbar gespeichert.",
    "Don't enter passwords, the commands are saved in readable form.",
);
/// A command without a name or without anything to run.
pub const NEED_COMMAND: Text = Text::new(
    "Jeder Server-Befehl braucht einen Namen und einen Befehl.",
    "Every server command needs a name and a command.",
);
/// A command with a line break or another control character.
pub const BAD_COMMAND: Text = Text::new(
    "Ein Server-Befehl ist eine Zeile ohne Steuerzeichen.",
    "A server command is one line without control characters.",
);

/// The tab of the lower area.
pub const OUTPUT: Text = Text::new("Ausgabe", "Output");
/// The tab before anything has run.
pub const NOTHING_RAN: Text = Text::new(
    "Hier erscheint die Ausgabe.\nBefehle startest du im Menü „Server“ \
    oder mit Strg+K.",
    "The output appears here.\nYou start commands in the “Server” menu or with Ctrl+K.",
);
/// The buttons of a run.
pub const STOP_RUN: Text = Text::new("Stoppen", "Stop");
/// See above.
pub const RUN_AGAIN: Text = Text::new("Noch einmal", "Run again");
/// See above.
pub const COPY_OUTPUT: Text = Text::new("Kopieren", "Copy");
/// Where a command runs that no folder is saved for.
pub const HOME_ON_SERVER: Text = Text::new("Benutzerordner", "User folder");
/// How a run stands.
pub const STOPPING: Text = Text::new("Wird gestoppt …", "Stopping …");
/// See above.
pub const STOPPED: Text = Text::new("Gestoppt", "Stopped");
/// See above.
pub const STOP_UNSURE: Text = Text::new("Stoppen nicht bestätigt", "Stop not confirmed");
/// See above.
pub const END_UNKNOWN: Text = Text::new("Ende unbekannt", "End unknown");
/// See above.
pub const CONNECTION_GONE: Text = Text::new("Verbindung verloren", "Connection lost");
/// See above.
pub const NOT_RUN: Text = Text::new("Nicht ausgeführt", "Not run");
/// A run that goes on without having written.
pub const NO_OUTPUT_YET: Text = Text::new("Läuft, noch keine Ausgabe.", "Running, no output yet.");
/// A run that ended well without having written.
pub const NO_OUTPUT: Text = Text::new(
    "Fertig. Der Befehl hat nichts ausgegeben.",
    "Done. The command printed nothing.",
);
/// The login only transfers files.
pub const NO_COMMANDS: Text = Text::new(
    "Dieser Zugang führt keine Befehle aus.\nVermutlich erlaubt er nur \
    Dateiübertragungen.",
    "This account runs no commands.\nIt probably only allows file transfers.",
);
/// The server did not confirm that a stopped command ended.
pub const MAY_STILL_RUN: Text = Text::new(
    "Der Server hat das Ende nicht bestätigt. Das Programm läuft \
    vielleicht noch.",
    "The server didn't confirm the end. The program may still be running.",
);
/// The server did not say how a command ended.
pub const NO_END_TOLD: Text = Text::new(
    "Der Server hat nicht gesagt, wie der Befehl endete.",
    "The server didn't say how the command ended.",
);
/// The connection was lost while a command ran.
pub const LOST_WHILE_RUNNING: Text = Text::new(
    "Die Verbindung ist weg. Ob der Befehl zu Ende lief, weiß \
    Sluice nicht.",
    "The connection is gone. Sluice doesn't know whether the command finished.",
);
/// The button that confirms a command on a live server.
pub const RUN_COMMAND: Text = Text::new("Ausführen", "Run");
/// The kind of a command in the search.
pub const HIT_SERVER_COMMAND: Text = Text::new("Server-Befehl", "Server command");

/// What a screen reader says of a line of error output, which is otherwise only marked.
#[must_use]
pub fn error_line(text: &str) -> String {
    match language() {
        German => format!("Fehlerausgabe: {text}"),
        English => format!("Error output: {text}"),
    }
}

/// A folder that a command cannot run in.
#[must_use]
pub fn no_folder(folder: &str) -> String {
    match language() {
        German => format!(
            "Den Ordner {folder} gibt es nicht oder er lässt sich nicht öffnen.\nDer Befehl \
             wurde nicht ausgeführt."
        ),
        English => format!(
            "The folder {folder} doesn't exist or can't be opened.\nThe command was not run."
        ),
    }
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
    match language() {
        German => format!("Läuft seit {}", span(seconds)),
        English => format!("Running for {}", span(seconds)),
    }
}

/// The state of a run that ended well.
#[must_use]
pub fn done_in(seconds: u64) -> String {
    match language() {
        German => format!("Fertig in {}", span(seconds)),
        English => format!("Done in {}", span(seconds)),
    }
}

/// The state of a run that ended with another code.
#[must_use]
pub fn failed_with(code: u32) -> String {
    match language() {
        German => format!("Fehler, Code {code}"),
        English => format!("Error, code {code}"),
    }
}

/// The state of a run that something else ended with a signal.
#[must_use]
pub fn ended_by(signal: &str) -> String {
    match language() {
        German => format!("Fehler, Signal {signal}"),
        English => format!("Error, signal {signal}"),
    }
}

/// A command that is asked for while it runs.
#[must_use]
pub fn already_running(name: &str) -> String {
    match language() {
        German => format!("„{name}“ läuft schon."),
        English => format!("“{name}” is already running."),
    }
}

/// Heading of the question before a command on a live server.
#[must_use]
pub fn run_title(name: &str, server: &str) -> String {
    match language() {
        German => format!("„{name}“ auf {server} ausführen?"),
        English => format!("Run “{name}” on {server}?"),
    }
}

/// Why closing or disconnecting asks while commands run.
#[must_use]
pub fn leave_while_running(count: usize) -> String {
    match (language(), count) {
        (German, 1) => "Ein Server-Befehl läuft noch und wird gestoppt.".to_owned(),
        (German, _) => format!("{count} Server-Befehle laufen noch und werden gestoppt."),
        (English, 1) => "A server command is still running and will be stopped.".to_owned(),
        (English, _) => {
            format!("{count} server commands are still running and will be stopped.")
        }
    }
}

/// The title of the Windows message about a command.
#[must_use]
pub fn run_ended_title(name: &str, good: bool) -> String {
    match (language(), good) {
        (German, true) => format!("„{name}“ ist fertig"),
        (German, false) => format!("„{name}“ ist fehlgeschlagen"),
        (English, true) => format!("“{name}” is done"),
        (English, false) => format!("“{name}” has failed"),
    }
}

/// The choice of the command that follows an upload, and its entry for none.
pub const AFTER_UPLOAD: Text = Text::new("Nach dem Hochladen", "After uploading");
/// See above.
pub const NOTHING_AFTER: Text = Text::new("Nichts ausführen", "Run nothing");
/// Below the choice, once a command is chosen.
pub const AFTER_NOTE: Text = Text::new(
    "Läuft, wenn alle Uploads angekommen sind. Speichern im Editor startet ihn nicht.",
    "Runs once all uploads have arrived. Saving in the editor doesn't start it.",
);
/// The same for a live server.
pub const AFTER_NOTE_LIVE: Text = Text::new(
    "Auf einem Live-Server läuft er nicht von selbst. Unten erscheint ein Knopf.",
    "On a live server it doesn't run by itself. A button appears below.",
);
/// In the status bar, before the button that runs the command.
pub const ALL_UPLOADED: Text = Text::new("Alles hochgeladen", "Everything uploaded");
/// Runs the command although files are missing.
pub const RUN_ANYWAY: Text = Text::new("Trotzdem ausführen", "Run anyway");
/// What a click on the state of the command does.
pub const SHOW_OUTPUT: Text = Text::new("Ausgabe zeigen", "Show output");

/// The button that runs the command after upload.
#[must_use]
pub fn run_named(name: &str) -> String {
    match language() {
        German => format!("„{name}“ ausführen"),
        English => format!("Run “{name}”"),
    }
}

/// Why the command after upload did not run.
#[must_use]
pub fn not_run_missing(count: usize) -> String {
    match (language(), count) {
        (German, 1) => "Nicht ausgeführt, 1 Datei fehlt".to_owned(),
        (German, _) => format!("Nicht ausgeführt, {count} Dateien fehlen"),
        (English, 1) => "Not run, 1 file is missing".to_owned(),
        (English, _) => format!("Not run, {count} files are missing"),
    }
}

/// How the command after upload stands.
#[must_use]
pub fn still_running(name: &str) -> String {
    match language() {
        German => format!("„{name}“ läuft …"),
        English => format!("“{name}” is running …"),
    }
}

/// See above.
#[must_use]
pub fn went_well(name: &str) -> String {
    match language() {
        German => format!("„{name}“ fertig"),
        English => format!("“{name}” done"),
    }
}

/// See above.
#[must_use]
pub fn went_wrong(name: &str) -> String {
    match language() {
        German => format!("„{name}“ fehlgeschlagen"),
        English => format!("“{name}” failed"),
    }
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
