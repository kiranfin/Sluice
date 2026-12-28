//! Texts of live servers: their mark and the questions before something changes there.

use super::{Text, language};
use sluice_core::UiLanguage::{English, German};

/// The tick in the server form, also what the mark is called.
pub const LIVE_SERVER: Text = Text::new("Live-Server", "Live server");
/// Below that tick.
pub const LIVE_SERVER_NOTE: Text = Text::new(
    "Sluice markiert ihn rot und fragt vor riskanten Schritten nach.",
    "Sluice marks it red and asks before risky steps.",
);
/// The chip in the status bar and in the header of a question.
pub const LIVE_CHIP: Text = Text::new("Live", "Live");
/// Tooltip of the chip in the status bar.
pub const LIVE_CHIP_TIP: Text = Text::new(
    "Sluice fragt nach, bevor es hier etwas ändert",
    "Sluice asks before it changes anything here",
);
/// Before the files of a comparison go to a live server.
const LIVE_FROM_COMPARISON: Text = Text::new(
    "Du lädst aus dem Vergleich hoch.",
    "You are uploading from the comparison.",
);
/// What happens to newer files that are not kept.
const LIVE_LOST: Text = Text::new(
    "Die Änderungen dort gehen verloren.",
    "The changes there are lost.",
);
/// What happens to newer files that are kept.
const LIVE_KEPT: Text = Text::new(
    "Sluice hebt die Fassung vom Server als frühere Version auf diesem PC auf.",
    "Sluice keeps the version of the server on this PC as an earlier version.",
);
/// The button that sends the files and replaces newer ones.
pub const OVERWRITE_AND_UPLOAD: Text =
    Text::new("Überschreiben und hochladen", "Overwrite and upload");

/// What names a live server, for tooltips and screen readers, so that the red edge is not the
/// only sign.
#[must_use]
pub fn live_name(name: &str) -> String {
    format!("{name}, {LIVE_SERVER}")
}

/// Heading of the question before an upload to a live server. The names are those of files,
/// or of folders if no file goes.
#[must_use]
pub fn live_upload_title(names: &[String], folders: bool) -> String {
    let count = names.len();
    match (language(), names) {
        (German, [name]) => format!("{name} auf den Live-Server hochladen?"),
        (German, _) => {
            let noun = if folders { "Ordner" } else { "Dateien" };
            format!("{count} {noun} auf den Live-Server hochladen?")
        }
        (English, [name]) => format!("Upload {name} to the live server?"),
        (English, _) => {
            let noun = if folders { "folders" } else { "files" };
            format!("Upload {count} {noun} to the live server?")
        }
    }
}

/// That the server is a live one, before anything else a question says.
#[must_use]
pub fn live_body(server: &str) -> String {
    match language() {
        German => format!("{server} ist als Live-Server markiert."),
        English => format!("{server} is marked as a live server."),
    }
}

/// What an upload to a live server says, with how many files on the server are newer than
/// the ones that replace them.
#[must_use]
pub fn live_upload_body(server: &str, compared: bool, newer: usize, kept: bool) -> String {
    let mut body = live_body(server);
    if compared {
        body = format!("{body} {LIVE_FROM_COMPARISON}");
    }
    if newer == 0 {
        return body;
    }
    let replaced = match (language(), newer) {
        (German, 1) => "Eine Datei ist auf dem Server neuer und wird überschrieben.".to_owned(),
        (German, count) => {
            format!("{count} Dateien sind auf dem Server neuer und werden überschrieben.")
        }
        (English, 1) => "One file is newer on the server and gets overwritten.".to_owned(),
        (English, count) => {
            format!("{count} files are newer on the server and get overwritten.")
        }
    };
    let fate = if kept { LIVE_KEPT } else { LIVE_LOST };
    format!("{body} {replaced} {fate}")
}

/// A file in such a question whose copy on the server is newer.
#[must_use]
pub fn newer_there(name: &str) -> String {
    match language() {
        German => format!("{name} (auf dem Server neuer)"),
        English => format!("{name} (newer on the server)"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_question_names_the_server_and_what_gets_lost() {
        assert_eq!(
            live_upload_title(&["a.html".to_owned()], false),
            "a.html auf den Live-Server hochladen?"
        );
        assert_eq!(
            live_upload_title(&["a".to_owned(), "b".to_owned()], true),
            "2 Ordner auf den Live-Server hochladen?"
        );
        assert_eq!(
            live_upload_body("Shop", false, 0, true),
            "Shop ist als Live-Server markiert."
        );
        let body = live_upload_body("Shop", true, 2, false);
        assert!(body.contains("aus dem Vergleich"));
        assert!(body.contains("2 Dateien sind auf dem Server neuer"));
        assert!(body.ends_with("gehen verloren."));
    }
}
