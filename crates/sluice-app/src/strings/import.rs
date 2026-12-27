//! Texts about taking servers over from other programs.

use super::{Text, language};
use sluice_core::LeftOutReason;
use sluice_core::UiLanguage::{English, German};

/// Opens the import.
pub const IMPORT: Text = Text::new("Server übernehmen …", "Import servers …");
/// Dialog heading.
pub const IMPORT_TITLE: Text = Text::new("Server übernehmen", "Import servers");
/// Dialog explanation.
pub const IMPORT_INTRO: Text = Text::new(
    "Wähle aus, welche Server Sluice übernimmt. Die Quellen bleiben unverändert.",
    "Choose which servers Sluice imports. The sources stay unchanged.",
);
/// Heading above the entries of `FileZilla`.
pub const SOURCE_FILEZILLA: &str = "FileZilla";
/// Heading above the entries of the SSH configuration.
pub const SOURCE_SSH: Text = Text::new(
    "SSH-Konfiguration (~/.ssh/config)",
    "SSH configuration (~/.ssh/config)",
);
/// Heading when the import has nothing to offer.
pub const NOTHING_TO_IMPORT: Text = Text::new("Nichts zu übernehmen", "Nothing to import");
/// Every entry that was found is already saved.
pub const ALL_IMPORTED: Text = Text::new(
    "Alle gefundenen Server sind schon in Sluice.",
    "All servers found are already in Sluice.",
);
/// Neither source holds a server.
pub const NONE_TO_IMPORT: Text = Text::new(
    "Auf diesem PC sind keine Server von FileZilla oder in der SSH-Konfiguration gespeichert.",
    "This PC has no servers saved by FileZilla or in the SSH configuration.",
);
/// `FileZilla`'s file could not be understood.
pub const FILEZILLA_FAILED: Text = Text::new(
    "Die Serverliste von FileZilla konnte nicht gelesen werden.",
    "The server list of FileZilla couldn't be read.",
);
/// The SSH configuration or a file it includes could not be read.
pub const SSH_FAILED: Text = Text::new(
    "Die SSH-Konfiguration konnte nicht gelesen werden.",
    "The SSH configuration couldn't be read.",
);
/// Closes a note.
pub const OK: Text = Text::new("OK", "OK");
/// Dialog button.
#[must_use]
pub fn import_count(count: usize) -> String {
    match (language(), count) {
        (German, _) => format!("{count} Server übernehmen"),
        (English, 1) => "Import 1 server".to_owned(),
        (English, _) => format!("Import {count} servers"),
    }
}
/// Entry whose password cannot be read.
pub const LOCKED: Text = Text::new("Ohne Passwort", "Without password");
/// Dialog note.
pub const LOCKED_WHY: Text = Text::new(
    "Passwörter hinter einem Masterpasswort kann Sluice nicht übernehmen.",
    "Sluice can't import passwords that are behind a master password.",
);
/// Dialog note.
#[must_use]
pub fn skipped(count: usize) -> String {
    match (language(), count) {
        (German, 1) => "1 Eintrag nutzt ein Protokoll, das Sluice nicht kann.".to_owned(),
        (German, _) => format!("{count} Einträge nutzen ein Protokoll, das Sluice nicht kann."),
        (English, 1) => "1 entry uses a protocol that Sluice doesn't speak.".to_owned(),
        (English, _) => format!("{count} entries use a protocol that Sluice doesn't speak."),
    }
}
/// Entry that is reached through a jump host.
#[must_use]
pub fn over(jump: &str) -> String {
    match language() {
        German => format!("über {jump}"),
        English => format!("through {jump}"),
    }
}
/// Above the entries of the SSH configuration that are not offered.
pub const LEFT_OUT: Text = Text::new(
    "Ausgelassen aus der SSH-Konfiguration:",
    "Left out from the SSH configuration:",
);
/// Why an entry is not offered.
#[must_use]
pub fn left_out_reason(reason: &LeftOutReason) -> String {
    match reason {
        LeftOutReason::ProxyCommand => {
            Text::new("braucht ProxyCommand", "needs ProxyCommand").into()
        }
        LeftOutReason::Match => {
            Text::new("hängt von einem Match-Block ab", "depends on a Match block").into()
        }
        LeftOutReason::Jump(name) => match language() {
            German => format!("der Zwischenserver {name} ist ausgelassen"),
            English => format!("the jump host {name} is left out"),
        },
        LeftOutReason::Circle => Text::new(
            "die Zwischenserver führen im Kreis",
            "the jump hosts go in a circle",
        )
        .into(),
        LeftOutReason::Port => {
            Text::new("der Port ist keine Zahl", "the port is not a number").into()
        }
    }
}
