//! Texts of live servers: their mark and the questions before something changes there.

/// The tick in the server form, also what the mark is called.
pub const LIVE_SERVER: &str = "Live-Server";
/// Below that tick.
pub const LIVE_SERVER_NOTE: &str = "Sluice fragt vor „Alle hochladen“, vor Uploads aus dem \
    Vergleich, vor dem Löschen und vor jedem Server-Befehl. Tab und Liste bekommen eine rote \
    Kante.";
/// The chip in the status bar and in the header of a question.
pub const LIVE_CHIP: &str = "Live";
/// Tooltip of the chip in the status bar.
pub const LIVE_CHIP_TIP: &str = "Sluice fragt nach, bevor es hier etwas ändert";
/// Before the files of a comparison go to a live server.
const LIVE_FROM_COMPARISON: &str = "Du lädst aus dem Vergleich hoch.";
/// What happens to newer files that are not kept.
const LIVE_LOST: &str = "Die Änderungen dort gehen verloren.";
/// What happens to newer files that are kept.
const LIVE_KEPT: &str = "Sluice hebt die Fassung vom Server als frühere Version auf diesem PC auf.";
/// The button that sends the files and replaces newer ones.
pub const OVERWRITE_AND_UPLOAD: &str = "Überschreiben und hochladen";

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
    let noun = if folders { "Ordner" } else { "Dateien" };
    match names {
        [name] => format!("{name} auf den Live-Server hochladen?"),
        _ => format!("{} {noun} auf den Live-Server hochladen?", names.len()),
    }
}

/// That the server is a live one, before anything else a question says.
#[must_use]
pub fn live_body(server: &str) -> String {
    format!("{server} ist als Live-Server markiert.")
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
    let replaced = match newer {
        1 => "Eine Datei ist auf dem Server neuer und wird überschrieben.".to_owned(),
        count => format!("{count} Dateien sind auf dem Server neuer und werden überschrieben."),
    };
    let fate = if kept { LIVE_KEPT } else { LIVE_LOST };
    format!("{body} {replaced} {fate}")
}

/// A file in such a question whose copy on the server is newer.
#[must_use]
pub fn newer_there(name: &str) -> String {
    format!("{name} (auf dem Server neuer)")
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
