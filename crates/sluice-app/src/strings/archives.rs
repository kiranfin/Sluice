//! Texts of unpacking and packing archives on the server.

use super::{Text, language};
use sluice_core::ArchiveContents;
use sluice_core::UiLanguage::{English, German};

use super::server_search::grouped_digits;
use crate::{format, model::ArchiveWork};

/// The commands in the menus and the search.
pub const UNPACK_MENU: Text = Text::new("Entpacken …", "Extract …");
/// See above.
pub const PACK_MENU: Text = Text::new("Packen …", "Compress …");
/// The buttons of the dialogs.
pub const UNPACK: Text = Text::new("Entpacken", "Extract");
/// See above.
pub const UNPACK_ANYWAY: Text = Text::new("Trotzdem entpacken", "Extract anyway");
/// See above.
pub const PACK: Text = Text::new("Packen", "Compress");
/// See above.
pub const PACK_AS_TAR: Text = Text::new("Als .tar.gz packen", "Compress as .tar.gz");

/// While the list of an archive is read.
pub const READING_ARCHIVE: Text = Text::new(
    "Sluice liest den Inhalt …",
    "Sluice is reading the contents …",
);
/// Below the reason of an archive that is not unpacked.
pub const NOTHING_CHANGED: Text = Text::new(
    "Auf dem Server ist nichts verändert.",
    "Nothing was changed on the server.",
);

/// The fields of the dialog for packing.
pub const ARCHIVE_NAME: Text = Text::new("Name", "Name");
/// See above.
pub const ARCHIVE_NAME_TAKEN: Text =
    Text::new("Diesen Namen gibt es schon.", "This name is already taken.");
/// See above.
pub const ARCHIVE_NAME_UNUSABLE: Text =
    Text::new("Dieser Name geht nicht.", "This name doesn't work.");
/// See above.
pub const TOO_MANY_NAMES: Text = Text::new(
    "Das sind zu viele Namen auf einmal.",
    "These are too many names at once.",
);
/// See above.
pub const PACK_THE_FOLDER: Text = Text::new(
    "Packe den Ordner, in dem sie liegen.",
    "Compress the folder they are in.",
);
/// Below the word that the server has no `zip`.
pub const TAR_WORKS: Text = Text::new("Als .tar.gz geht es.", "As .tar.gz it works.");

/// After a job was stopped.
pub const ARCHIVE_STOPPED: Text = Text::new(
    "Abgebrochen. Das Angefangene ist entfernt.",
    "Cancelled. What was started is removed.",
);

/// Heading of the dialog for unpacking.
#[must_use]
pub fn unpack_title(archive: &str) -> String {
    match language() {
        German => format!("{archive} entpacken"),
        English => format!("Extract {archive}"),
    }
}

/// Heading of the dialog for packing one entry.
#[must_use]
pub fn pack_title(names: &[String]) -> String {
    match (language(), names) {
        (German, [one]) => format!("{one} packen"),
        (German, _) => format!("{} Einträge packen", grouped_digits(names.len())),
        (English, [one]) => format!("Compress {one}"),
        (English, _) => format!("Compress {} items", grouped_digits(names.len())),
    }
}

/// What an archive holds.
#[must_use]
pub fn archive_holds(contents: &ArchiveContents) -> String {
    let files = match (language(), contents.files) {
        (German, 1) => "1 Datei".to_owned(),
        (German, files) => format!("{} Dateien", grouped_digits(files)),
        (English, 1) => "1 file".to_owned(),
        (English, files) => format!("{} files", grouped_digits(files)),
    };
    let folders = match (language(), contents.folders) {
        (_, 0) => String::new(),
        (German, 1) => " in 1 Ordner".to_owned(),
        (German, folders) => format!(" in {} Ordnern", grouped_digits(folders)),
        (English, 1) => " in 1 folder".to_owned(),
        (English, folders) => format!(" in {} folders", grouped_digits(folders)),
    };
    let size = format::size(contents.bytes);
    match language() {
        German => format!("{files}{folders}, entpackt {size}."),
        English => format!("{files}{folders}, {size} extracted."),
    }
}

/// Where an archive is unpacked to.
#[must_use]
pub fn unpacks_into(folder: &str, only_folder: Option<&str>) -> String {
    match language() {
        German => {
            let text = format!(
                "Sluice entpackt in den neuen Ordner „{folder}“ neben dem Archiv. Nichts wird \
                 ersetzt."
            );
            match only_folder {
                Some(only) => format!(
                    "{text} Im Archiv liegt nur der Ordner „{only}“, darum entsteht kein \
                     zweiter darin."
                ),
                None => text,
            }
        }
        English => {
            let text = format!(
                "Sluice extracts into the new folder “{folder}” next to the archive. Nothing \
                 is replaced."
            );
            match only_folder {
                Some(only) => format!(
                    "{text} The archive holds only the folder “{only}”, so no second one is \
                     created inside it."
                ),
                None => text,
            }
        }
    }
}

/// The warning that the server has less room than the archive needs.
#[must_use]
pub fn too_little_room(free: u64, needed: u64) -> String {
    let (free, needed) = (format::size(free), format::size(needed));
    match language() {
        German => {
            format!("Auf dem Server sind nur {free} frei, entpackt sind es {needed}.")
        }
        English => format!("The server has only {free} free, extracted it is {needed}."),
    }
}

/// The check box that leaves the ignored names of the server out.
#[must_use]
pub fn leave_out_ignored(ignored: &str) -> String {
    match language() {
        German => format!("Ignorierte Namen weglassen ({ignored})"),
        English => format!("Leave out ignored names ({ignored})"),
    }
}

/// What a running job does, in the strip above the lists.
#[must_use]
pub fn being_unpacked(archive: &str) -> String {
    match language() {
        German => format!("{archive} wird entpackt"),
        English => format!("Extracting {archive}"),
    }
}

/// See above.
#[must_use]
pub fn being_packed(archive: &str) -> String {
    match language() {
        German => format!("{archive} wird gepackt"),
        English => format!("Compressing {archive}"),
    }
}

/// How far a job is.
#[must_use]
pub fn done_of(done: usize, total: usize) -> String {
    let (done, total) = (grouped_digits(done), grouped_digits(total));
    match language() {
        German => format!("{done} von {total}"),
        English => format!("{done} of {total}"),
    }
}

/// A second job for a server that has one.
#[must_use]
pub fn one_job_at_a_time(running: &str) -> String {
    match language() {
        German => format!("Erst wenn „{running}“ fertig ist."),
        English => format!("Only once “{running}” is done."),
    }
}

/// A job has made what it was to make.
#[must_use]
pub fn made(name: &str) -> String {
    match language() {
        German => format!("{name} ist fertig."),
        English => format!("{name} is ready."),
    }
}

/// Why closing or quitting asks while a job runs.
#[must_use]
pub fn archiving_still(archive: &str, unpacking: bool, server: &str) -> String {
    match language() {
        German => {
            let work = if unpacking { "entpackt" } else { "gepackt" };
            format!(
                "{archive} wird auf {server} noch {work}. Sluice bricht ab und entfernt, was \
                 angefangen wurde."
            )
        }
        English => {
            let work = if unpacking { "extracted" } else { "compressed" };
            format!(
                "{archive} is still being {work} on {server}. Sluice cancels and removes what \
                 was started."
            )
        }
    }
}

/// The buttons of that question.
pub const STOP_AND_CLOSE: Text = Text::new("Abbrechen und schließen", "Cancel and close");
/// See above.
pub const STOP_AND_DISCONNECT: Text = Text::new("Abbrechen und trennen", "Cancel and disconnect");
/// See above.
pub const STOP_AND_QUIT: Text = Text::new("Abbrechen und beenden", "Cancel and exit");
/// See above.
pub const KEEP_OPEN: Text = Text::new("Weiter offen lassen", "Keep open");

/// The connection broke while the server was packing or unpacking.
#[must_use]
pub fn end_unknown(work: ArchiveWork, archive: &str) -> String {
    match (language(), work) {
        (German, ArchiveWork::Unpack) => format!(
            "Die Verbindung wurde getrennt. Ob {archive} fertig entpackt ist, ist nicht bekannt."
        ),
        (German, ArchiveWork::Pack) => format!(
            "Die Verbindung wurde getrennt. Ob {archive} fertig gepackt ist, ist nicht bekannt."
        ),
        (English, ArchiveWork::Unpack) => format!(
            "The connection was lost. Whether {archive} has been unpacked completely is not known."
        ),
        (English, ArchiveWork::Pack) => format!(
            "The connection was lost. Whether {archive} has been packed completely is not known."
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_an_archive_holds_is_counted_in_words() {
        let mut contents = ArchiveContents {
            files: 1,
            bytes: 8_602,
            ..ArchiveContents::default()
        };
        assert_eq!(archive_holds(&contents), "1 Datei, entpackt 8,4 KB.");
        (contents.files, contents.folders) = (2_140, 1);
        assert_eq!(
            archive_holds(&contents),
            "2.140 Dateien in 1 Ordner, entpackt 8,4 KB."
        );
    }
}
