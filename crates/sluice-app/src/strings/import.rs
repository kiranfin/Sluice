//! Texts about taking servers over from other programs.

use sluice_core::LeftOutReason;

/// Opens the import.
pub const IMPORT: &str = "Server übernehmen …";
/// Dialog heading.
pub const IMPORT_TITLE: &str = "Server übernehmen";
/// Dialog explanation.
pub const IMPORT_INTRO: &str =
    "Wähle aus, welche Server Sluice übernimmt. Die Quellen bleiben unverändert.";
/// Heading above the entries of `FileZilla`.
pub const SOURCE_FILEZILLA: &str = "FileZilla";
/// Heading above the entries of the SSH configuration.
pub const SOURCE_SSH: &str = "SSH-Konfiguration (~/.ssh/config)";
/// Heading when the import has nothing to offer.
pub const NOTHING_TO_IMPORT: &str = "Nichts zu übernehmen";
/// Every entry that was found is already saved.
pub const ALL_IMPORTED: &str = "Alle gefundenen Server sind schon in Sluice.";
/// Neither source holds a server.
pub const NONE_TO_IMPORT: &str =
    "Auf diesem PC sind keine Server von FileZilla oder in der SSH-Konfiguration gespeichert.";
/// `FileZilla`'s file could not be understood.
pub const FILEZILLA_FAILED: &str = "Die Serverliste von FileZilla konnte nicht gelesen werden.";
/// The SSH configuration or a file it includes could not be read.
pub const SSH_FAILED: &str = "Die SSH-Konfiguration konnte nicht gelesen werden.";
/// Closes a note.
pub const OK: &str = "OK";
/// Dialog button.
#[must_use]
pub fn import_count(count: usize) -> String {
    format!("{count} Server übernehmen")
}
/// Entry whose password cannot be read.
pub const LOCKED: &str = "Ohne Passwort";
/// Dialog note.
pub const LOCKED_WHY: &str = "Passwörter hinter einem Masterpasswort kann Sluice nicht übernehmen.";
/// Dialog note.
#[must_use]
pub fn skipped(count: usize) -> String {
    if count == 1 {
        "1 Eintrag nutzt ein Protokoll, das Sluice nicht kann.".to_owned()
    } else {
        format!("{count} Einträge nutzen ein Protokoll, das Sluice nicht kann.")
    }
}
/// Entry that is reached through a jump host.
#[must_use]
pub fn over(jump: &str) -> String {
    format!("über {jump}")
}
/// Above the entries of the SSH configuration that are not offered.
pub const LEFT_OUT: &str = "Ausgelassen aus der SSH-Konfiguration:";
/// Why an entry is not offered.
#[must_use]
pub fn left_out_reason(reason: &LeftOutReason) -> String {
    match reason {
        LeftOutReason::ProxyCommand => "braucht ProxyCommand".to_owned(),
        LeftOutReason::Match => "hängt von einem Match-Block ab".to_owned(),
        LeftOutReason::Jump(name) => format!("der Zwischenserver {name} ist ausgelassen"),
        LeftOutReason::Circle => "die Zwischenserver führen im Kreis".to_owned(),
        LeftOutReason::Port => "der Port ist keine Zahl".to_owned(),
    }
}
