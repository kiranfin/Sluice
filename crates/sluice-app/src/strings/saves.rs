//! Texts of upload on save: the tick in the server form and the words in the status bar.

use super::{Text, language};
use sluice_core::UiLanguage::{English, German};

/// The tick in the server form.
pub const UPLOAD_ON_SAVE: Text = Text::new("Beim Speichern hochladen", "Upload on save");
/// Below that tick.
pub const SAVE_NOTE: Text = Text::new(
    "Gilt für alle verknüpften Ordner. Eine umbenannte Datei geht unter \
    ihrem neuen Namen hoch. Auf dem Server wird nie etwas gelöscht.",
    "Applies to all linked folders. A renamed file is uploaded under its new name. Nothing is \
     ever deleted on the server.",
);
/// Below the tick of a live server.
pub const SAVE_NOT_LIVE: Text = Text::new(
    "Für Live-Server nicht möglich.",
    "Not possible for live servers.",
);
/// Below the tick while no folders are linked.
pub const SAVE_NEEDS_PAIR: Text = Text::new(
    "Erst zwei Ordner verknüpfen, dann geht das.",
    "Link two folders first, then this works.",
);
/// The word in the status bar while it is on.
pub const SAVING_ON: Text = Text::new("Beim Speichern: an", "Upload on save: on");
/// The word while it is paused.
pub const SAVING_PAUSED: Text = Text::new("Beim Speichern: pausiert", "Upload on save: paused");
/// What a click does while it is on.
pub const PAUSE_SAVING: Text = Text::new("Anhalten", "Pause");
/// What a click does while it is paused.
pub const RESUME_SAVING: Text = Text::new(
    "Weiter hochladen. Was während der Pause gespeichert wurde, bleibt liegen.",
    "Go on uploading. What was saved during the pause stays where it is.",
);
/// Button that shows what differs in the one file that stayed here.
pub const SAVE_DIFFERENCES: Text = Text::new("Unterschiede", "Differences");

/// What has just arrived by itself.
#[must_use]
pub fn saved_up(names: &[String]) -> String {
    match (language(), names) {
        (German, [name]) => format!("{name} hochgeladen"),
        (German, _) => format!("{} Dateien hochgeladen", names.len()),
        (English, [name]) => format!("{name} uploaded"),
        (English, _) => format!("{} files uploaded", names.len()),
    }
}

/// Saved files that stayed here, since the server has newer ones; `taken` where all of them
/// are new here and only their names are taken there. `name` is that of the first.
#[must_use]
pub fn held_back(count: usize, name: &str, taken: bool) -> String {
    let why = if taken {
        Text::new(
            "auf dem Server schon vorhanden",
            "it is already on the server",
        )
    } else {
        Text::new("auf dem Server neuer", "the server has a newer one")
    };
    match (language(), count) {
        (German, 1) => format!("{name} nicht hochgeladen, {why}"),
        (German, _) => format!("{count} Dateien nicht hochgeladen, {why}"),
        (English, 1) => format!("{name} not uploaded, {why}"),
        (English, _) => format!("{count} files not uploaded, {why}"),
    }
}

/// A change too large to send by itself, or one Windows has not reported in full.
#[must_use]
pub fn left_alone(count: Option<usize>) -> String {
    match (language(), count) {
        (German, Some(count)) => format!("{count} Dateien geändert, nichts hochgeladen"),
        (German, None) => "Änderungen übersehen, nichts hochgeladen".to_owned(),
        (English, Some(count)) => format!("{count} files changed, nothing uploaded"),
        (English, None) => "Changes were missed, nothing uploaded".to_owned(),
    }
}

/// Saved files that could not be sent off.
#[must_use]
pub fn saves_not_sent(names: &[String], reason: &str, again: bool) -> String {
    let said = match (language(), names) {
        (German, [name]) => format!("{name} nicht hochgeladen: {reason}"),
        (German, _) => format!("{} Dateien nicht hochgeladen: {reason}", names.len()),
        (English, [name]) => format!("{name} not uploaded: {reason}"),
        (English, _) => format!("{} files not uploaded: {reason}", names.len()),
    };
    match language() {
        German if again => format!("{said} Wird erneut versucht."),
        English if again => format!("{said} Will try again."),
        _ => said,
    }
}

/// Why it stopped: a folder of a pair is gone.
#[must_use]
pub fn save_folder_missing(folder: &str) -> String {
    match language() {
        German => format!("Beim Speichern: aus, der Ordner {folder} fehlt"),
        English => format!("Upload on save: off, the folder {folder} is missing"),
    }
}

/// Why it stopped: a folder of a pair cannot be read.
#[must_use]
pub fn save_folder_unreadable(folder: &str) -> String {
    match language() {
        German => format!("Beim Speichern: aus, der Ordner {folder} lässt sich nicht lesen"),
        English => format!("Upload on save: off, the folder {folder} can't be read"),
    }
}

/// Why it stopped: Windows no longer reports changes.
pub const SAVE_UNWATCHED: Text = Text::new(
    "Beim Speichern: aus, gespeicherte Dateien werden nicht mehr gemeldet",
    "Upload on save: off, saved files are no longer reported",
);
