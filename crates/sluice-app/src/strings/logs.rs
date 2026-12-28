//! Texts of the log tab, which follows files of the server.

use super::server_search::grouped_digits;

/// The tab of the lower area.
pub const LOG: &str = "Log";
/// The command in the menus and the search.
pub const FOLLOW_LOG: &str = "Log ansehen";
/// What the filter field says while it is empty, and what it is called.
pub const LOG_FILTER_HINT: &str = "Filtern";
/// See above.
pub const LOG_FILTER: &str = "Zeilen filtern";
/// The choice of the levels.
pub const LEVEL_ALL: &str = "Alle";
/// See above.
pub const LEVEL_PROBLEMS: &str = "Warnungen und Fehler";
/// See above.
pub const LEVEL_ERRORS: &str = "Nur Fehler";
/// The buttons of a log.
pub const PAUSE_LOG: &str = "Anhalten";
/// See above.
pub const RESUME_LOG: &str = "Weiter";
/// See above.
pub const END_LOG: &str = "Beenden";
/// See above.
pub const FOLLOW_AGAIN: &str = "Wieder verfolgen";

/// How a log stands.
pub const LOG_RUNNING: &str = "Läuft";
/// See above.
pub const LOG_RUNNING_AS_ROOT: &str = "Läuft mit sudo";
/// See above.
pub const LOG_INTERRUPTED: &str = "Unterbrochen";
/// See above.
pub const LOG_NOT_FOUND: &str = "Nicht gefunden";
/// See above.
pub const LOG_NOT_READABLE: &str = "Nicht lesbar";

/// What stands in place of the lines.
pub const AWAITING_LINES: &str = "Warte auf die erste Zeile …";
/// See above.
pub const NOTHING_FITS: &str = "Keine Zeile passt zum Filter.";
/// Below the lines of a log that no longer runs.
pub const LOG_CONNECTION_LOST: &str = "Die Verbindung ist weg.";
/// The same where the connection is still there.
pub const LOG_ENDED: &str = "Der Server folgt der Datei nicht mehr.";

/// What `tail` says about the file, as quiet lines between the lines of the file.
pub const FILE_REPLACED: &str = "Die Datei wurde ersetzt, Sluice folgt der neuen.";
/// See above.
pub const FILE_APPEARED: &str = "Die Datei ist jetzt da.";
/// See above.
pub const FILE_GONE: &str = "Die Datei wurde verschoben oder gelöscht.";
/// See above.
pub const FILE_TRUNCATED: &str = "Die Datei wurde geleert, Sluice liest von vorn.";
/// See above.
pub const FILE_MISSING: &str = "Die Datei gibt es noch nicht.";
/// See above.
pub const FILE_DENIED: &str = "Die Datei darf nicht gelesen werden.";
/// Above the lines that come once more.
pub const FOLLOWING_AGAIN: &str = "Wieder verbunden, ab hier noch einmal die letzten Zeilen.";

/// Why a fourth log is not opened.
pub const TOO_MANY_LOGS: &str =
    "Drei Logs sind offen. Beende eines, dann kannst du das nächste verfolgen.";

/// The state of a log whose lines stand still.
#[must_use]
pub fn log_paused(waiting: usize) -> String {
    match waiting {
        0 => "Angehalten".to_owned(),
        1 => "Angehalten, 1 neue Zeile".to_owned(),
        count => format!("Angehalten, {} neue Zeilen", grouped_digits(count)),
    }
}

/// A file that is not there, which is followed once it is.
#[must_use]
pub fn log_missing(path: &str) -> String {
    format!("{path} gibt es nicht.\nSluice folgt der Datei, sobald sie entsteht.")
}

/// A file that may not be read.
#[must_use]
pub fn log_denied(name: &str) -> String {
    format!("Du darfst {name} nicht lesen.")
}

/// One of the open logs in their menu: the file and where it is.
#[must_use]
pub fn log_label(name: &str, folder: &str) -> String {
    format!("{name}, {folder}")
}

/// What a screen reader says of a line that is otherwise only marked.
#[must_use]
pub fn warning_line(text: &str) -> String {
    format!("Warnung: {text}")
}

/// See above.
#[must_use]
pub fn failure_line(text: &str) -> String {
    format!("Fehler: {text}")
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
