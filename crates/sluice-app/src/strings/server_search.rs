//! Texts of the search on the server.

use super::{Text, language};
use sluice_core::UiLanguage::{English, German};
use sluice_core::{MOST_FILE_BYTES, MOST_HITS};

use crate::format;

/// The command and the heading.
pub const SEARCH_SERVER: Text = Text::new("Auf dem Server suchen", "Search on the server");
/// The field, for names and for contents.
pub const SEARCH_NAMES_HINT: Text = Text::new(
    "Name oder Teil davon, * für beliebigen Text",
    "Name or part of it, * for any text",
);
/// See above.
pub const SEARCH_CONTENTS_HINT: Text = Text::new(
    "Text, so wie er in der Datei steht",
    "Text as it stands in the file",
);
/// The choice of where to look.
pub const SEARCH_NAMES: Text = Text::new("Namen", "Names");
/// See above.
pub const SEARCH_CONTENTS: Text = Text::new("Inhalt", "Contents");
/// The button that starts.
pub const START_SEARCH: Text = Text::new("Suchen", "Search");
/// The switches.
pub const CASE_MATTERS: Text = Text::new("Groß- und Kleinschreibung beachten", "Match case");
/// See above.
pub const SEARCH_IGNORED: Text =
    Text::new("Ignorierte Namen mitsuchen", "Search ignored names too");
/// Why only names are searched.
pub const NO_COMMANDS_NAMES_ONLY: Text = Text::new(
    "Dieser Zugang führt keine Befehle aus. Sluice sucht nur nach Namen.",
    "This account runs no commands. Sluice only searches names.",
);

/// Before the first search.
pub const SEARCH_WHAT: Text = Text::new("Was suchst du?", "What are you looking for?");
/// While there is no hit yet.
pub const SEARCHING: Text = Text::new("Sluice sucht …", "Sluice is searching …");
/// Without any hit.
pub const NOTHING_FOUND: Text = Text::new("Nichts gefunden", "Nothing found");
/// The connection ended under the search.
pub const SEARCH_LOST: Text = Text::new("Die Verbindung ist weg", "The connection is gone");
/// See above.
pub const SEARCH_LOST_DETAIL: Text =
    Text::new("Die Suche wurde abgebrochen.", "The search was cancelled.");
/// The search could not go on.
pub const SEARCH_FAILED: Text = Text::new("Die Suche ging nicht", "The search didn't work");

/// That a found entry is hidden and so not in the list.
#[must_use]
pub fn hidden_entry(name: &str) -> String {
    match language() {
        German => format!("„{name}“ ist versteckt. Blende versteckte Dateien ein, um es zu sehen."),
        English => format!("“{name}” is hidden. Show hidden files to see it."),
    }
}

/// Why only names are searched over FTP or FTPS.
#[must_use]
pub fn ftp_names_only(protocol: &str) -> String {
    match language() {
        German => format!("Über {protocol} sucht Sluice nur nach Namen."),
        English => format!("Over {protocol} Sluice only searches names."),
    }
}

/// What a search before its start says.
#[must_use]
pub fn search_start(folder: &str) -> String {
    match language() {
        German => format!(
            "Gib es ein und drücke Enter. Gesucht wird in {folder} und allen Ordnern darunter."
        ),
        English => {
            format!("Type it and press Enter. Sluice searches {folder} and all folders below it.")
        }
    }
}

/// That no name fits.
#[must_use]
pub fn no_name(folder: &str, text: &str) -> String {
    match language() {
        German => format!("In {folder} gibt es keinen Namen mit „{text}“."),
        English => format!("{folder} has no name with “{text}”."),
    }
}

/// That no file holds the text.
#[must_use]
pub fn no_line(folder: &str, text: &str) -> String {
    match language() {
        German => format!("In {folder} steht „{text}“ in keiner Datei."),
        English => format!("No file in {folder} contains “{text}”."),
    }
}

fn counted(hits: usize) -> String {
    let count = grouped_digits(hits);
    match (language(), hits) {
        (German, _) => format!("{count} Treffer"),
        (English, 1) => "1 match".to_owned(),
        (English, _) => format!("{count} matches"),
    }
}

/// The number of hits, of contents with the number of files.
#[must_use]
pub fn hits_in(hits: usize, files: Option<usize>) -> String {
    let hits = counted(hits);
    match (language(), files) {
        (German, Some(1)) => format!("{hits} in 1 Datei"),
        (German, Some(files)) => format!("{hits} in {files} Dateien"),
        (English, Some(1)) => format!("{hits} in 1 file"),
        (English, Some(files)) => format!("{hits} in {files} files"),
        (_, None) => hits,
    }
}

/// Beside the name of a file, how many of its lines hold the text.
#[must_use]
pub fn hits_of_file(hits: usize) -> String {
    counted(hits)
}

/// The count of a search that still runs.
#[must_use]
pub fn still_searching(counted: &str) -> String {
    match language() {
        German => format!("{counted}, sucht noch"),
        English => format!("{counted}, still searching"),
    }
}

/// The count of a search that the user stopped.
#[must_use]
pub fn search_stopped(counted: &str) -> String {
    match language() {
        German => format!("{counted}, abgebrochen"),
        English => format!("{counted}, cancelled"),
    }
}

/// That the search has as many hits as it takes.
#[must_use]
pub fn search_full() -> String {
    let most = grouped_digits(MOST_HITS);
    match language() {
        German => format!("Bei {most} Treffern angehalten. Grenze die Suche ein."),
        English => format!("Stopped at {most} matches. Narrow the search down."),
    }
}

/// That the ignored names were not looked at.
#[must_use]
pub fn ignored_left_out(names: &str) -> String {
    match language() {
        German => format!("Ignoriertes ausgelassen ({names})"),
        English => format!("Ignored names left out ({names})"),
    }
}

/// That big files were not read.
#[must_use]
pub fn big_files_left_out() -> String {
    let most = MOST_FILE_BYTES / 1024 / 1024;
    match language() {
        German => format!("Dateien über {most} MB ausgelassen"),
        English => format!("Files over {most} MB left out"),
    }
}

/// How many folders the account may not read.
#[must_use]
pub fn refused_folders(count: usize) -> String {
    match (language(), count) {
        (German, _) => format!("{count} Ordner nicht lesbar"),
        (English, 1) => "1 folder not readable".to_owned(),
        (English, _) => format!("{count} folders not readable"),
    }
}

/// A number with its thousands set apart.
pub(super) fn grouped_digits(number: usize) -> String {
    format::grouped(u64::try_from(number).unwrap_or(u64::MAX))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_read_as_german() {
        assert_eq!(hits_in(1000, None), "1.000 Treffer");
        assert_eq!(hits_in(3, Some(1)), "3 Treffer in 1 Datei");
        assert_eq!(hits_in(3, Some(2)), "3 Treffer in 2 Dateien");
        assert_eq!(big_files_left_out(), "Dateien über 20 MB ausgelassen");
    }
}
