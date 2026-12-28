//! Texts of the comparison of two folders.

/// Toolbar button, menu entry and title of the view.
pub const COMPARE: &str = "Abgleichen";
/// Button in the status bar that looks into the folders, too.
pub const CHECK_SUBFOLDERS: &str = "Unterordner prüfen";
/// Heading while the folders are read.
pub const COMPARE_RUNNING: &str = "Die Ordner werden abgeglichen";
/// Heading when nothing differs.
pub const COMPARE_EQUAL: &str = "Alles ist gleich";
/// Heading when the folders could not be read.
pub const COMPARE_FAILED: &str = "Der Abgleich hat nicht geklappt";
/// Button of the view.
pub const COMPARE_AGAIN: &str = "Neu abgleichen (F5)";
/// Filter that hides nothing.
pub const FILTER_ALL: &str = "Alle";
/// The box above the list.
pub const COMPARE_TICK_ALL: &str = "Alle neuen und geänderten auswählen";
/// Footer while no line is ticked.
pub const NOTHING_CHOSEN: &str = "Nichts ausgewählt";
/// Added to the delete question when a folder is among the names.
pub const DELETE_FOLDERS_TOO: &str = "Ordner werden mit allem gelöscht, was darin liegt.";

fn counted(count: usize, one: &str, many: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { many })
}

/// Which folders are compared, behind the title.
#[must_use]
pub fn compare_place(local: &str, server: &str, remote: &str) -> String {
    format!("{local} mit {server}, {remote}")
}

/// How far the comparison is.
#[must_use]
pub fn compare_seen(files: usize, folders: usize) -> String {
    format!(
        "{} in {} angesehen",
        counted(files, "Datei", "Dateien"),
        counted(folders, "Ordner", "Ordnern")
    )
}

/// What was looked at when nothing differs.
#[must_use]
pub fn compare_equal(files: usize, folders: usize) -> String {
    let folders = counted(folders, "Ordner", "Ordnern");
    match files {
        0 => "Es gibt nichts, was sich unterscheidet.".to_owned(),
        1 => format!("1 Datei in {folders} ist auf dem Server genauso wie auf diesem PC."),
        files => {
            format!("{files} Dateien in {folders} sind auf dem Server genauso wie auf diesem PC.")
        }
    }
}

/// Why the comparison stopped.
#[must_use]
pub fn compare_failed(reason: &str) -> String {
    format!("{reason} Es wurde nichts verändert.")
}

/// Footer: how many lines are ticked, and how many of those the filter hides.
#[must_use]
pub fn compare_chosen(ticked: usize, all: usize, hidden: usize) -> String {
    if ticked == 0 {
        return NOTHING_CHOSEN.to_owned();
    }
    let chosen = format!("{ticked} von {all} ausgewählt");
    if hidden == 0 {
        chosen
    } else {
        format!("{chosen}, davon {hidden} gerade ausgeblendet")
    }
}

/// The button that uploads the ticked files.
#[must_use]
pub fn compare_upload(count: usize) -> String {
    if count == 0 {
        "Hochladen".to_owned()
    } else {
        format!("{count} hochladen")
    }
}

/// The button that deletes what is ticked and only on the server.
#[must_use]
pub fn compare_delete(count: usize) -> String {
    format!("{count} vom Server löschen")
}

/// Behind the name of a folder that only the server has.
#[must_use]
pub fn folder_holds(files: Option<usize>) -> String {
    match files {
        Some(0) => ", leer".to_owned(),
        Some(files) => format!(", {}", counted(files, "Datei", "Dateien")),
        None => ", nicht ganz lesbar".to_owned(),
    }
}

/// Behind the name of a new folder without anything to send.
pub const NOTE_EMPTY_FOLDER: &str = ", leerer Ordner";

/// The end of a list of names that is too long.
#[must_use]
pub fn and_more(count: usize) -> String {
    format!("und {count} weitere")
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
        assert_eq!(compare_chosen(0, 4, 0), NOTHING_CHOSEN);
        assert_eq!(compare_chosen(2, 4, 0), "2 von 4 ausgewählt");
        assert_eq!(
            compare_chosen(3, 4, 2),
            "3 von 4 ausgewählt, davon 2 gerade ausgeblendet"
        );
    }
}
