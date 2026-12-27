//! Texts of the search on the server.

use sluice_core::{MOST_FILE_BYTES, MOST_HITS};

/// The command and the heading.
pub const SEARCH_SERVER: &str = "Auf dem Server suchen";
/// The field, for names and for contents.
pub const SEARCH_NAMES_HINT: &str = "Name oder Teil davon, * für beliebigen Text";
/// See above.
pub const SEARCH_CONTENTS_HINT: &str = "Text, so wie er in der Datei steht";
/// The choice of where to look.
pub const SEARCH_NAMES: &str = "Namen";
/// See above.
pub const SEARCH_CONTENTS: &str = "Inhalt";
/// The button that starts.
pub const START_SEARCH: &str = "Suchen";
/// The switches.
pub const CASE_MATTERS: &str = "Groß- und Kleinschreibung beachten";
/// See above.
pub const SEARCH_IGNORED: &str = "Ignorierte Namen mitsuchen";
/// Why only names are searched.
pub const NO_COMMANDS_NAMES_ONLY: &str =
    "Dieser Zugang führt keine Befehle aus. Sluice sucht nur nach Namen.";

/// Before the first search.
pub const SEARCH_WHAT: &str = "Was suchst du?";
/// While there is no hit yet.
pub const SEARCHING: &str = "Sluice sucht …";
/// Without any hit.
pub const NOTHING_FOUND: &str = "Nichts gefunden";
/// The connection ended under the search.
pub const SEARCH_LOST: &str = "Die Verbindung ist weg";
/// See above.
pub const SEARCH_LOST_DETAIL: &str = "Die Suche wurde abgebrochen.";
/// The search could not go on.
pub const SEARCH_FAILED: &str = "Die Suche ging nicht";

/// That a found entry is hidden and so not in the list.
#[must_use]
pub fn hidden_entry(name: &str) -> String {
    format!("„{name}“ ist versteckt. Blende versteckte Dateien ein, um es zu sehen.")
}

/// Why only names are searched over FTP or FTPS.
#[must_use]
pub fn ftp_names_only(protocol: &str) -> String {
    format!("Über {protocol} sucht Sluice nur nach Namen.")
}

/// What a search before its start says.
#[must_use]
pub fn search_start(folder: &str) -> String {
    format!("Gib es ein und drücke Enter. Gesucht wird in {folder} und allen Ordnern darunter.")
}

/// That no name fits.
#[must_use]
pub fn no_name(folder: &str, text: &str) -> String {
    format!("In {folder} gibt es keinen Namen mit „{text}“.")
}

/// That no file holds the text.
#[must_use]
pub fn no_line(folder: &str, text: &str) -> String {
    format!("In {folder} steht „{text}“ in keiner Datei.")
}

fn counted(hits: usize) -> String {
    format!("{} Treffer", grouped_digits(hits))
}

/// The number of hits, of contents with the number of files.
#[must_use]
pub fn hits_in(hits: usize, files: Option<usize>) -> String {
    match files {
        Some(1) => format!("{} in 1 Datei", counted(hits)),
        Some(files) => format!("{} in {files} Dateien", counted(hits)),
        None => counted(hits),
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
    format!("{counted}, sucht noch")
}

/// The count of a search that the user stopped.
#[must_use]
pub fn search_stopped(counted: &str) -> String {
    format!("{counted}, abgebrochen")
}

/// That the search has as many hits as it takes.
#[must_use]
pub fn search_full() -> String {
    let most = grouped_digits(MOST_HITS);
    format!("Bei {most} Treffern angehalten. Grenze die Suche ein.")
}

/// That the ignored names were not looked at.
#[must_use]
pub fn ignored_left_out(names: &str) -> String {
    format!("Ignoriertes ausgelassen ({names})")
}

/// That big files were not read.
#[must_use]
pub fn big_files_left_out() -> String {
    format!(
        "Dateien über {} MB ausgelassen",
        MOST_FILE_BYTES / 1024 / 1024
    )
}

/// How many folders the account may not read.
#[must_use]
pub fn refused_folders(count: usize) -> String {
    format!("{count} Ordner nicht lesbar")
}

/// A number with a point between its thousands.
pub(super) fn grouped_digits(number: usize) -> String {
    if number < 1000 {
        return number.to_string();
    }
    format!("{}.{:03}", grouped_digits(number / 1000), number % 1000)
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
