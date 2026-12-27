//! Texts of unpacking and packing archives on the server.

use sluice_core::{ArchiveContents, MOST_ARCHIVE_ENTRIES, Refusal};
use sluice_remote::ArchiveFailure;

use super::{remote_error, server_search::grouped_digits};
use crate::format;

/// The commands in the menus and the search.
pub const UNPACK_MENU: &str = "Entpacken …";
/// See above.
pub const PACK_MENU: &str = "Packen …";
/// The buttons of the dialogs.
pub const UNPACK: &str = "Entpacken";
/// See above.
pub const UNPACK_ANYWAY: &str = "Trotzdem entpacken";
/// See above.
pub const PACK: &str = "Packen";
/// See above.
pub const PACK_AS_TAR: &str = "Als .tar.gz packen";

/// While the list of an archive is read.
pub const READING_ARCHIVE: &str = "Sluice liest den Inhalt …";
/// Below the reason of an archive that is not unpacked.
pub const NOTHING_CHANGED: &str = "Auf dem Server ist nichts verändert.";

/// The fields of the dialog for packing.
pub const ARCHIVE_NAME: &str = "Name";
/// See above.
pub const ARCHIVE_NAME_TAKEN: &str = "Diesen Namen gibt es schon.";
/// See above.
pub const ARCHIVE_NAME_UNUSABLE: &str = "Dieser Name geht nicht.";
/// See above.
pub const TOO_MANY_NAMES: &str = "Das sind zu viele Namen auf einmal.";
/// See above.
pub const PACK_THE_FOLDER: &str = "Packe den Ordner, in dem sie liegen.";
/// Below the word that the server has no `zip`.
pub const TAR_WORKS: &str = "Als .tar.gz geht es.";

/// After a job was stopped.
pub const ARCHIVE_STOPPED: &str = "Abgebrochen. Das Angefangene ist entfernt.";

/// Heading of the dialog for unpacking.
#[must_use]
pub fn unpack_title(archive: &str) -> String {
    format!("{archive} entpacken")
}

/// Heading of the dialog for packing one entry.
#[must_use]
pub fn pack_title(names: &[String]) -> String {
    match names {
        [one] => format!("{one} packen"),
        names => format!("{} Einträge packen", grouped_digits(names.len())),
    }
}

/// What an archive holds.
#[must_use]
pub fn archive_holds(contents: &ArchiveContents) -> String {
    let files = match contents.files {
        1 => "1 Datei".to_owned(),
        files => format!("{} Dateien", grouped_digits(files)),
    };
    let folders = match contents.folders {
        0 => String::new(),
        1 => " in 1 Ordner".to_owned(),
        folders => format!(" in {} Ordnern", grouped_digits(folders)),
    };
    format!(
        "{files}{folders}, entpackt {}.",
        format::size(contents.bytes)
    )
}

/// Where an archive is unpacked to.
#[must_use]
pub fn unpacks_into(folder: &str, only_folder: Option<&str>) -> String {
    let text = format!(
        "Sluice entpackt in den neuen Ordner „{folder}“ neben dem Archiv. Nichts wird ersetzt."
    );
    match only_folder {
        Some(only) => {
            format!(
                "{text} Im Archiv liegt nur der Ordner „{only}“, darum entsteht kein zweiter darin."
            )
        }
        None => text,
    }
}

/// The warning that the server has less room than the archive needs.
#[must_use]
pub fn too_little_room(free: u64, needed: u64) -> String {
    format!(
        "Auf dem Server sind nur {} frei, entpackt sind es {}.",
        format::size(free),
        format::size(needed)
    )
}

/// Heading of the word that an archive stays packed.
#[must_use]
pub fn not_unpacked_title(archive: &str) -> String {
    format!("{archive} wird nicht entpackt")
}

/// Why an archive was not unpacked, and the entry it is about.
#[must_use]
pub fn not_unpacked(failure: &ArchiveFailure, server: &str) -> (String, Option<String>) {
    let reason = match failure {
        ArchiveFailure::Refused(refusal) => return refused(refusal),
        ArchiveFailure::Missing(program) => missing_program(server, program),
        ArchiveFailure::Changed => {
            "Das Archiv wurde inzwischen verändert. Starte das Entpacken neu.".into()
        }
        ArchiveFailure::Taken => "Den Ordner gibt es inzwischen schon.".into(),
        ArchiveFailure::Program(said) => {
            return (
                "Der Server ist damit nicht fertig geworden:".into(),
                Some(said.clone()),
            );
        }
        ArchiveFailure::Remote(error) => remote_error(error).to_string(),
    };
    (reason, None)
}

fn refused(refusal: &Refusal) -> (String, Option<String>) {
    let (reason, entry) = match refusal {
        Refusal::Outside(entry) => ("Ein Eintrag führt aus dem Ordner hinaus:", entry.clone()),
        Refusal::BelowNonFolder(entry) => (
            "Ein Eintrag liegt unter einem anderen, der kein Ordner ist, zum Beispiel unter einem \
             Link:",
            entry.clone(),
        ),
        Refusal::LinkOutside { link, target } => (
            "Ein Link zeigt aus dem Ordner hinaus:",
            format!("{link} zeigt auf {target}"),
        ),
        Refusal::ControlName(entry) => ("Ein Name enthält Steuerzeichen:", entry.clone()),
        Refusal::Unreadable(line) => (
            "Sluice kann die Liste des Inhalts nicht sicher lesen:",
            line.clone(),
        ),
        Refusal::Encrypted => {
            let reason = "Das Archiv ist verschlüsselt. Sluice entpackt keine verschlüsselten \
                          Archive.";
            return (reason.into(), None);
        }
        Refusal::TooMany => {
            let most = grouped_digits(MOST_ARCHIVE_ENTRIES);
            let reason = format!("Das Archiv hat mehr als {most} Einträge.");
            return (reason, None);
        }
    };
    (reason.into(), Some(entry))
}

/// The server lacks a program.
#[must_use]
pub fn missing_program(server: &str, program: &str) -> String {
    format!("Auf {server} fehlt das Programm {program}.")
}

/// Why nothing was packed.
#[must_use]
pub fn not_packed(archive: &str, failure: &ArchiveFailure, server: &str) -> String {
    let reason = match failure {
        ArchiveFailure::Missing(program) => missing_program(server, program),
        ArchiveFailure::Taken => "Den Namen gibt es inzwischen schon.".into(),
        ArchiveFailure::Program(said) => said.clone(),
        ArchiveFailure::Remote(error) => remote_error(error).to_string(),
        // Only unpacking can report these.
        ArchiveFailure::Refused(_) | ArchiveFailure::Changed => {
            "Der Server ist damit nicht fertig geworden.".into()
        }
    };
    format!("{archive} wurde nicht gepackt. {reason}")
}

/// The check box that leaves the ignored names of the server out.
#[must_use]
pub fn leave_out_ignored(ignored: &str) -> String {
    format!("Ignorierte Namen weglassen ({ignored})")
}

/// What a running job does, in the strip above the lists.
#[must_use]
pub fn being_unpacked(archive: &str) -> String {
    format!("{archive} wird entpackt")
}

/// See above.
#[must_use]
pub fn being_packed(archive: &str) -> String {
    format!("{archive} wird gepackt")
}

/// How far a job is.
#[must_use]
pub fn done_of(done: usize, total: usize) -> String {
    format!("{} von {}", grouped_digits(done), grouped_digits(total))
}

/// A second job for a server that has one.
#[must_use]
pub fn one_job_at_a_time(running: &str) -> String {
    format!("Erst wenn „{running}“ fertig ist.")
}

/// A job has made what it was to make.
#[must_use]
pub fn made(name: &str) -> String {
    format!("{name} ist fertig.")
}

/// Why closing or quitting asks while a job runs.
#[must_use]
pub fn archiving_still(archive: &str, unpacking: bool, server: &str) -> String {
    let work = if unpacking { "entpackt" } else { "gepackt" };
    format!(
        "{archive} wird auf {server} noch {work}. Sluice bricht ab und entfernt, was angefangen \
         wurde."
    )
}

/// The buttons of that question.
pub const STOP_AND_CLOSE: &str = "Abbrechen und schließen";
/// See above.
pub const STOP_AND_DISCONNECT: &str = "Abbrechen und trennen";
/// See above.
pub const STOP_AND_QUIT: &str = "Abbrechen und beenden";
/// See above.
pub const KEEP_OPEN: &str = "Weiter offen lassen";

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

    #[test]
    fn a_refusal_names_the_entry_it_is_about() {
        let link = ArchiveFailure::Refused(Refusal::LinkOutside {
            link: "shop/uploads".into(),
            target: "/etc".into(),
        });
        let (reason, entry) = not_unpacked(&link, "web");
        assert!(reason.starts_with("Ein Link zeigt"), "{reason}");
        assert_eq!(entry.as_deref(), Some("shop/uploads zeigt auf /etc"));

        let missing = ArchiveFailure::Missing("unzip".into());
        assert_eq!(
            not_unpacked(&missing, "web"),
            ("Auf web fehlt das Programm unzip.".into(), None)
        );
    }
}
