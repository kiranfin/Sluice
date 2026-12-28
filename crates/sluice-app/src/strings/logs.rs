//! Texts of the log tab, which follows files of the server.

use super::server_search::grouped_digits;
use super::{Text, language};
use sluice_core::UiLanguage::{English, German};

/// The tab of the lower area.
pub const LOG: Text = Text::new("Log", "Log");
/// The command in the menus and the search.
pub const FOLLOW_LOG: Text = Text::new("Log ansehen", "View log");
/// What the filter field says while it is empty, and what it is called.
pub const LOG_FILTER_HINT: Text = Text::new("Filtern", "Filter");
/// See above.
pub const LOG_FILTER: Text = Text::new("Zeilen filtern", "Filter lines");
/// The choice of the levels.
pub const LEVEL_ALL: Text = Text::new("Alle", "All");
/// See above.
pub const LEVEL_PROBLEMS: Text = Text::new("Warnungen und Fehler", "Warnings and errors");
/// See above.
pub const LEVEL_ERRORS: Text = Text::new("Nur Fehler", "Errors only");
/// The buttons of a log.
pub const PAUSE_LOG: Text = Text::new("Anhalten", "Pause");
/// See above.
pub const RESUME_LOG: Text = Text::new("Weiter", "Continue");
/// See above.
pub const END_LOG: Text = Text::new("Beenden", "Stop");
/// See above.
pub const FOLLOW_AGAIN: Text = Text::new("Wieder verfolgen", "Follow again");

/// How a log stands.
pub const LOG_RUNNING: Text = Text::new("Läuft", "Running");
/// See above.
pub const LOG_RUNNING_AS_ROOT: Text = Text::new("Läuft mit sudo", "Running with sudo");
/// See above.
pub const LOG_INTERRUPTED: Text = Text::new("Unterbrochen", "Interrupted");
/// See above.
pub const LOG_NOT_FOUND: Text = Text::new("Nicht gefunden", "Not found");
/// See above.
pub const LOG_NOT_READABLE: Text = Text::new("Nicht lesbar", "Not readable");

/// What stands in place of the lines.
pub const AWAITING_LINES: Text = Text::new(
    "Warte auf die erste Zeile …",
    "Waiting for the first line …",
);
/// See above.
pub const NOTHING_FITS: Text = Text::new(
    "Keine Zeile passt zum Filter.",
    "No line matches the filter.",
);
/// Below the lines of a log that no longer runs.
pub const LOG_CONNECTION_LOST: Text =
    Text::new("Die Verbindung ist weg.", "The connection is gone.");
/// The same where the connection is still there.
pub const LOG_ENDED: Text = Text::new(
    "Der Server folgt der Datei nicht mehr.",
    "The server no longer follows the file.",
);

/// What `tail` says about the file, as quiet lines between the lines of the file.
pub const FILE_REPLACED: Text = Text::new(
    "Die Datei wurde ersetzt, Sluice folgt der neuen.",
    "The file was replaced, Sluice follows the new one.",
);
/// See above.
pub const FILE_APPEARED: Text = Text::new("Die Datei ist jetzt da.", "The file is there now.");
/// See above.
pub const FILE_GONE: Text = Text::new(
    "Die Datei wurde verschoben oder gelöscht.",
    "The file was moved or deleted.",
);
/// See above.
pub const FILE_TRUNCATED: Text = Text::new(
    "Die Datei wurde geleert, Sluice liest von vorn.",
    "The file was emptied, Sluice reads from the start.",
);
/// See above.
pub const FILE_MISSING: Text = Text::new(
    "Die Datei gibt es noch nicht.",
    "The file doesn't exist yet.",
);
/// See above.
pub const FILE_DENIED: Text = Text::new(
    "Die Datei darf nicht gelesen werden.",
    "The file may not be read.",
);
/// Above the lines that come once more.
pub const FOLLOWING_AGAIN: Text = Text::new(
    "Wieder verbunden, ab hier noch einmal die letzten Zeilen.",
    "Connected again, from here the last lines once more.",
);

/// Why a fourth log is not opened.
pub const TOO_MANY_LOGS: Text = Text::new(
    "Drei Logs sind offen. Beende eines, dann kannst du das nächste verfolgen.",
    "Three logs are open. Stop one, then you can follow the next.",
);

/// The state of a log whose lines stand still.
#[must_use]
pub fn log_paused(waiting: usize) -> String {
    match (language(), waiting) {
        (German, 0) => "Angehalten".to_owned(),
        (German, 1) => "Angehalten, 1 neue Zeile".to_owned(),
        (German, count) => format!("Angehalten, {} neue Zeilen", grouped_digits(count)),
        (English, 0) => "Paused".to_owned(),
        (English, 1) => "Paused, 1 new line".to_owned(),
        (English, count) => format!("Paused, {} new lines", grouped_digits(count)),
    }
}

/// A file that is not there, which is followed once it is.
#[must_use]
pub fn log_missing(path: &str) -> String {
    match language() {
        German => format!("{path} gibt es nicht.\nSluice folgt der Datei, sobald sie entsteht."),
        English => format!("{path} doesn't exist.\nSluice follows the file as soon as it appears."),
    }
}

/// A file that may not be read.
#[must_use]
pub fn log_denied(name: &str) -> String {
    match language() {
        German => format!("Du darfst {name} nicht lesen."),
        English => format!("You are not allowed to read {name}."),
    }
}

/// One of the open logs in their menu: the file and where it is.
#[must_use]
pub fn log_label(name: &str, folder: &str) -> String {
    format!("{name}, {folder}")
}

/// What a screen reader says of a line that is otherwise only marked.
#[must_use]
pub fn warning_line(text: &str) -> String {
    match language() {
        German => format!("Warnung: {text}"),
        English => format!("Warning: {text}"),
    }
}

/// See above.
#[must_use]
pub fn failure_line(text: &str) -> String {
    match language() {
        German => format!("Fehler: {text}"),
        English => format!("Error: {text}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn many_waiting_lines_are_grouped() {
        assert_eq!(log_paused(2), "Angehalten, 2 neue Zeilen");
        assert_eq!(log_paused(1_809_103), "Angehalten, 1.809.103 neue Zeilen");
    }
}
