//! Texts of the comparison of two folders.

use super::{Text, language};
use sluice_core::UiLanguage::{English, German};

/// Toolbar button, menu entry and title of the view.
pub const COMPARE: Text = Text::new("Abgleichen", "Compare");
/// Button in the status bar that looks into the folders, too.
pub const CHECK_SUBFOLDERS: Text = Text::new("Unterordner prüfen", "Check subfolders");
/// Heading while the folders are read.
pub const COMPARE_RUNNING: Text =
    Text::new("Die Ordner werden abgeglichen", "Comparing the folders");
/// Heading when nothing differs.
pub const COMPARE_EQUAL: Text = Text::new("Alles ist gleich", "Everything is the same");
/// Heading when the folders could not be read.
pub const COMPARE_FAILED: Text = Text::new(
    "Der Abgleich hat nicht geklappt",
    "The comparison didn't work",
);
/// Button of the view.
pub const COMPARE_AGAIN: Text = Text::new("Neu abgleichen (F5)", "Compare again (F5)");
/// Filter that hides nothing.
pub const FILTER_ALL: Text = Text::new("Alle", "All");
/// The box above the list.
pub const COMPARE_TICK_ALL: Text = Text::new(
    "Alle neuen und geänderten auswählen",
    "Select all new and changed",
);
/// Footer while no line is ticked.
pub const NOTHING_CHOSEN: Text = Text::new("Nichts ausgewählt", "Nothing selected");
/// Added to the delete question when a folder is among the names.
pub const DELETE_FOLDERS_TOO: Text = Text::new(
    "Ordner werden mit allem gelöscht, was darin liegt.",
    "Folders are deleted with everything in them.",
);

fn counted(count: usize, one: &str, many: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { many })
}

/// Which folders are compared, behind the title.
#[must_use]
pub fn compare_place(local: &str, server: &str, remote: &str) -> String {
    match language() {
        German => format!("{local} mit {server}, {remote}"),
        English => format!("{local} with {server}, {remote}"),
    }
}

/// How far the comparison is.
#[must_use]
pub fn compare_seen(files: usize, folders: usize) -> String {
    match language() {
        German => format!(
            "{} in {} angesehen",
            counted(files, "Datei", "Dateien"),
            counted(folders, "Ordner", "Ordnern")
        ),
        English => format!(
            "Looked at {} in {}",
            counted(files, "file", "files"),
            counted(folders, "folder", "folders")
        ),
    }
}

/// What was looked at when nothing differs.
#[must_use]
pub fn compare_equal(files: usize, folders: usize) -> String {
    match language() {
        German => equal_german(files, &counted(folders, "Ordner", "Ordnern")),
        English => equal_english(files, &counted(folders, "folder", "folders")),
    }
}

fn equal_german(files: usize, folders: &str) -> String {
    match files {
        0 => "Es gibt nichts, was sich unterscheidet.".to_owned(),
        1 => format!("1 Datei in {folders} ist auf dem Server genauso wie auf diesem PC."),
        files => {
            format!("{files} Dateien in {folders} sind auf dem Server genauso wie auf diesem PC.")
        }
    }
}

fn equal_english(files: usize, folders: &str) -> String {
    match files {
        0 => "There is nothing that differs.".to_owned(),
        1 => format!("1 file in {folders} is the same on the server as on this PC."),
        files => format!("{files} files in {folders} are the same on the server as on this PC."),
    }
}

/// Why the comparison stopped.
#[must_use]
pub fn compare_failed(reason: &str) -> String {
    match language() {
        German => format!("{reason} Es wurde nichts verändert."),
        English => format!("{reason} Nothing was changed."),
    }
}

/// Footer: how many lines are ticked, and how many of those the filter hides.
#[must_use]
pub fn compare_chosen(ticked: usize, all: usize, hidden: usize) -> String {
    if ticked == 0 {
        return NOTHING_CHOSEN.into();
    }
    match (language(), hidden) {
        (German, 0) => format!("{ticked} von {all} ausgewählt"),
        (German, _) => {
            format!("{ticked} von {all} ausgewählt, davon {hidden} gerade ausgeblendet")
        }
        (English, 0) => format!("{ticked} of {all} selected"),
        (English, _) => format!("{ticked} of {all} selected, {hidden} of them hidden right now"),
    }
}

/// The button that uploads the ticked files.
#[must_use]
pub fn compare_upload(count: usize) -> String {
    match (language(), count) {
        (_, 0) => super::UPLOAD.into(),
        (German, _) => format!("{count} hochladen"),
        (English, _) => format!("Upload {count}"),
    }
}

/// The button that deletes what is ticked and only on the server.
#[must_use]
pub fn compare_delete(count: usize) -> String {
    match language() {
        German => format!("{count} vom Server löschen"),
        English => format!("Delete {count} from server"),
    }
}

/// Behind the name of a folder that only the server has.
#[must_use]
pub fn folder_holds(files: Option<usize>) -> String {
    match (language(), files) {
        (German, Some(0)) => ", leer".to_owned(),
        (German, Some(files)) => format!(", {}", counted(files, "Datei", "Dateien")),
        (German, None) => ", nicht ganz lesbar".to_owned(),
        (English, Some(0)) => ", empty".to_owned(),
        (English, Some(files)) => format!(", {}", counted(files, "file", "files")),
        (English, None) => ", not fully readable".to_owned(),
    }
}

/// Behind the name of a new folder without anything to send.
pub const NOTE_EMPTY_FOLDER: Text = Text::new(", leerer Ordner", ", empty folder");

/// The end of a list of names that is too long.
#[must_use]
pub fn and_more(count: usize) -> String {
    match language() {
        German => format!("und {count} weitere"),
        English => format!("and {count} more"),
    }
}

/// An upload from the comparison that did not begin.
#[must_use]
pub fn nothing_sent(reason: &str) -> String {
    match language() {
        German => format!("{reason} Es wurde nichts hochgeladen, die Haken bleiben."),
        English => format!("{reason} Nothing was uploaded, the ticks stay."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_agree_with_their_words() {
        assert_eq!(compare_seen(1, 1), "1 Datei in 1 Ordner angesehen");
        assert_eq!(compare_seen(214, 12), "214 Dateien in 12 Ordnern angesehen");
        assert!(compare_equal(1, 2).starts_with("1 Datei in 2 Ordnern ist"));
        assert_eq!(folder_holds(Some(1)), ", 1 Datei");
    }

    #[test]
    fn the_footer_names_what_the_filter_hides() {
        assert_eq!(compare_chosen(0, 4, 0), NOTHING_CHOSEN.get());
        assert_eq!(compare_chosen(2, 4, 0), "2 von 4 ausgewählt");
        assert_eq!(
            compare_chosen(3, 4, 2),
            "3 von 4 ausgewählt, davon 2 gerade ausgeblendet"
        );
    }
}
