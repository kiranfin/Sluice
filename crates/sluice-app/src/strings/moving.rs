//! Moving files and folders from one folder into another of the same side.

use sluice_core::UiLanguage::{English, German};

use super::{Text, language};

/// Menu entry and title of the key overview.
pub const MOVE: Text = Text::new("Verschieben …", "Move …");
/// The button that moves.
pub const MOVE_CONFIRM: Text = Text::new("Verschieben", "Move");
/// What runs while files are moved.
pub const MOVING: Text = Text::new("Verschiebt …", "Moving …");
/// The field of the folder to move into.
pub const TARGET_FOLDER: Text = Text::new("Zielordner", "Target folder");
/// Below that field.
pub const TARGET_HINT: Text = Text::new(
    "Den Ordner muss es schon geben. Ein Name allein meint einen Ordner im jetzigen.",
    "The folder has to exist. A name alone means a folder inside the current one.",
);
/// What a live server adds to the question before moving.
pub const PATHS_CHANGE: Text = Text::new(
    "Was auf die alten Pfade zeigt, findet sie dann nicht mehr.",
    "Whatever points to the old paths will no longer find them.",
);
/// Undoes the last move.
pub const UNDO_MOVE: Text = Text::new("Rückgängig", "Undo");
/// The word after a move was undone.
pub const MOVED_BACK: Text = Text::new("Zurückgeholt", "Moved back");
/// A folder was to be moved into itself or into one of its folders.
pub const INTO_ITSELF: Text = Text::new(
    "Ein Ordner lässt sich nicht in sich selbst verschieben.",
    "A folder cannot be moved into itself.",
);
/// Another change is still running.
pub const STILL_BUSY: Text = Text::new(
    "Bitte warte, bis das Laufende fertig ist.",
    "Please wait until the running task is done.",
);

/// What letting go over another folder of the same side does.
#[must_use]
pub fn move_into(folder: &str) -> String {
    match language() {
        German => format!("Nach {folder} verschieben"),
        English => format!("Move to {folder}"),
    }
}

/// How many entries these are, by the one name or by kind.
fn these(names: &[String], only_files: bool) -> String {
    if let [one] = names {
        return one.clone();
    }
    let count = names.len();
    match (language(), only_files) {
        (German, true) => format!("{count} Dateien"),
        (German, false) => format!("{count} Einträge"),
        (English, true) => format!("{count} files"),
        (English, false) => format!("{count} items"),
    }
}

/// The word after a move.
#[must_use]
pub fn moved(names: &[String], only_files: bool, folder: &str) -> String {
    let these = these(names, only_files);
    match language() {
        German => format!("{these} nach {folder} verschoben"),
        English => format!("{these} moved to {folder}"),
    }
}

/// The title of the dialog that asks for the folder.
#[must_use]
pub fn move_title(names: &[String], only_files: bool) -> String {
    let these = these(names, only_files);
    match language() {
        German => format!("{these} verschieben"),
        English => format!("Move {these}"),
    }
}

/// The title of the question before moving on a live server.
#[must_use]
pub fn move_question(names: &[String], only_files: bool, folder: &str) -> String {
    let these = these(names, only_files);
    match language() {
        German => format!("{these} nach {folder} verschieben?"),
        English => format!("Move {these} to {folder}?"),
    }
}

/// Entries that stayed because the folder has their names already.
#[must_use]
pub fn names_taken(folder: &str, names: &str) -> String {
    match language() {
        German => format!("Nicht verschoben, weil es in {folder} diese Namen schon gibt: {names}."),
        English => format!("Not moved, because {folder} already has these names: {names}."),
    }
}

/// What stopped a move halfway.
#[must_use]
pub fn move_failed(name: &str, reason: &str) -> String {
    match language() {
        German => format!("{name} ließ sich nicht verschieben. {reason}"),
        English => format!("{name} could not be moved. {reason}"),
    }
}

/// What had been moved when a move stopped.
#[must_use]
pub fn moved_so_far(names: &str) -> String {
    match language() {
        German => format!("Verschoben: {names}."),
        English => format!("Moved: {names}."),
    }
}

/// What had not been moved when a move stopped.
#[must_use]
pub fn not_moved(names: &str) -> String {
    match language() {
        German => format!("Nicht verschoben: {names}."),
        English => format!("Not moved: {names}."),
    }
}
