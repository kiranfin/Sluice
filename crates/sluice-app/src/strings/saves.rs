//! Texts of upload on save: the tick in the server form and the words in the status bar.

/// The tick in the server form.
pub const UPLOAD_ON_SAVE: &str = "Beim Speichern hochladen";
/// Below that tick.
pub const SAVE_NOTE: &str = "Gilt für alle verknüpften Ordner. Eine umbenannte Datei geht unter \
    ihrem neuen Namen hoch. Auf dem Server wird nie etwas gelöscht.";
/// Below the tick of a live server.
pub const SAVE_NOT_LIVE: &str = "Für Live-Server nicht möglich.";
/// Below the tick while no folders are linked.
pub const SAVE_NEEDS_PAIR: &str = "Erst zwei Ordner verknüpfen, dann geht das.";
/// The word in the status bar while it is on.
pub const SAVING_ON: &str = "Beim Speichern: an";
/// The word while it is paused.
pub const SAVING_PAUSED: &str = "Beim Speichern: pausiert";
/// What a click does while it is on.
pub const PAUSE_SAVING: &str = "Anhalten";
/// What a click does while it is paused.
pub const RESUME_SAVING: &str =
    "Weiter hochladen. Was während der Pause gespeichert wurde, bleibt liegen.";
/// Button that shows what differs in the one file that stayed here.
pub const SAVE_DIFFERENCES: &str = "Unterschiede";

/// What has just arrived by itself.
#[must_use]
pub fn saved_up(names: &[String]) -> String {
    match names {
        [name] => format!("{name} hochgeladen"),
        _ => format!("{} Dateien hochgeladen", names.len()),
    }
}

/// Saved files that stayed here, since the server has newer ones; `taken` where all of them
/// are new here and only their names are taken there. `name` is that of the first.
#[must_use]
pub fn held_back(count: usize, name: &str, taken: bool) -> String {
    let why = if taken {
        "auf dem Server schon vorhanden"
    } else {
        "auf dem Server neuer"
    };
    match count {
        1 => format!("{name} nicht hochgeladen, {why}"),
        _ => format!("{count} Dateien nicht hochgeladen, {why}"),
    }
}

/// A change too large to send by itself, or one Windows has not reported in full.
#[must_use]
pub fn left_alone(count: Option<usize>) -> String {
    match count {
        Some(count) => format!("{count} Dateien geändert, nichts hochgeladen"),
        None => "Änderungen übersehen, nichts hochgeladen".to_owned(),
    }
}

/// Saved files that could not be sent off.
#[must_use]
pub fn saves_not_sent(names: &[String], reason: &str) -> String {
    match names {
        [name] => format!("{name} nicht hochgeladen: {reason}"),
        _ => format!("{} Dateien nicht hochgeladen: {reason}", names.len()),
    }
}

/// Why it stopped: a folder of a pair is gone.
#[must_use]
pub fn save_folder_missing(folder: &str) -> String {
    format!("Beim Speichern: aus, der Ordner {folder} fehlt")
}

/// Why it stopped: a folder of a pair cannot be read.
#[must_use]
pub fn save_folder_unreadable(folder: &str) -> String {
    format!("Beim Speichern: aus, der Ordner {folder} lässt sich nicht lesen")
}

/// Why it stopped: Windows no longer reports changes.
pub const SAVE_UNWATCHED: &str =
    "Beim Speichern: aus, gespeicherte Dateien werden nicht mehr gemeldet";
