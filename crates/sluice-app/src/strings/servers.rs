//! Texts of the server list, its form, the import and dates.

/// Server list: shown without servers.
pub const NO_SERVERS: &str = "Noch kein Server. Lege rechts deine erste Verbindung an.";
/// Server list: never connected.
pub const NEVER: &str = "Noch nie";
/// Server list button.
pub const CHANGE: &str = "Ändern";
/// Server list: how the server is reached.
pub const HOW_PASSWORD: &str = "SFTP, Passwort";
/// Server list: how the server is reached.
pub const HOW_KEY: &str = "SFTP, Schlüssel";
/// Server list: how the server is reached.
pub const HOW_ASK: &str = "SFTP, fragt nach";
/// Server list: not yet supported.
pub const HOW_FTPS: &str = "FTPS";
/// Server list: unencrypted.
pub const HOW_FTP: &str = "FTP, unverschlüsselt";

/// Form heading.
pub const NEW_CONNECTION: &str = "Neue Verbindung";
/// Form heading.
pub const EDIT_SERVER: &str = "Server ändern";
/// Field label.
pub const FIELD_NAME: &str = "Name";
/// Field hint.
pub const NAME_HINT: &str = "Sonst die Adresse";
/// Field label.
pub const FIELD_HOST: &str = "Adresse";
/// Field hint.
pub const HOST_HINT: &str = "server.example.net";
/// Field label.
pub const FIELD_PORT: &str = "Port";
/// Field label.
pub const FIELD_USER: &str = "Benutzer";
/// Field label.
pub const FIELD_LOCAL_DIR: &str = "Ordner auf diesem PC";
/// Field label.
pub const FIELD_REMOTE_DIR: &str = "Ordner auf dem Server";
/// Field hint.
pub const REMOTE_DIR_HINT: &str = "Sonst der Startordner";
/// Login choice.
pub const LOGIN_PASSWORD: &str = "Passwort";
/// Login choice.
pub const LOGIN_KEY: &str = "Schlüsseldatei";
/// Keeps the password out of the Credential Manager.
pub const ASK_EVERY_TIME: &str = "Jedes Mal nach dem Passwort fragen";
/// Explanation below the password.
pub const PASSWORD_NOTE: &str = "Wird in der Windows-Anmeldeinformationsverwaltung gespeichert.";
/// Hint of the password field when one is saved.
pub const PASSWORD_KEPT: &str = "Unverändert";
/// Picks the key.
pub const CHOOSE_KEY: &str = "Schlüsseldatei auswählen";
/// Form button.
pub const SAVE: &str = "Speichern";
/// Form button and dialog.
pub const REMOVE: &str = "Entfernen";
/// Remove dialog heading.
#[must_use]
pub fn remove_title(name: &str) -> String {
    format!("{name} entfernen?")
}
/// Remove dialog explanation.
pub const REMOVE_BODY: &str = "Sluice vergisst den Server und sein gespeichertes Passwort. Auf \
     dem Server ändert sich nichts.";
/// Form validation.
pub const NEED_HOST: &str = "Gib die Adresse deines Servers ein.";
/// Form validation.
pub const NEED_PORT: &str = "Der Port ist eine Zahl von 1 bis 65535.";
/// Form validation.
pub const NEED_USER: &str = "Gib den Benutzernamen ein.";
/// Form validation.
pub const NEED_KEY: &str = "Wähle eine Schlüsseldatei aus.";

/// Import banner.
#[must_use]
pub fn found_in_filezilla(count: usize) -> String {
    if count == 1 {
        "1 weiterer Server in FileZilla gefunden".to_owned()
    } else {
        format!("{count} weitere Server in FileZilla gefunden")
    }
}
/// Import banner explanation.
pub const YOU_DECIDE: &str = "Du entscheidest, welche Sluice übernimmt.";
/// Import banner button.
pub const PICK: &str = "Auswählen";
/// Import dialog heading.
pub const IMPORT_TITLE: &str = "Server aus FileZilla übernehmen";
/// Import dialog button.
#[must_use]
pub fn import_count(count: usize) -> String {
    format!("{count} Server übernehmen")
}
/// Import entry whose password cannot be read.
pub const LOCKED: &str = "Ohne Passwort";
/// Import dialog note.
pub const LOCKED_WHY: &str = "Passwörter hinter einem Masterpasswort kann Sluice nicht übernehmen.";
/// Import dialog note.
#[must_use]
pub fn skipped(count: usize) -> String {
    if count == 1 {
        "1 Eintrag nutzt ein Protokoll, das Sluice nicht kann.".to_owned()
    } else {
        format!("{count} Einträge nutzen ein Protokoll, das Sluice nicht kann.")
    }
}
/// `FileZilla`'s file could not be understood.
pub const IMPORT_FAILED: &str = "Die Serverliste von FileZilla konnte nicht gelesen werden.";

/// Date of today.
pub const TODAY: &str = "Heute";
/// Date of yesterday.
pub const YESTERDAY: &str = "Gestern";
/// Short month names, January first.
pub const MONTHS_SHORT: [&str; 12] = [
    "Jan.", "Feb.", "März", "Apr.", "Mai", "Juni", "Juli", "Aug.", "Sep.", "Okt.", "Nov.", "Dez.",
];
/// Month names, January first.
pub const MONTHS: [&str; 12] = [
    "Januar",
    "Februar",
    "März",
    "April",
    "Mai",
    "Juni",
    "Juli",
    "August",
    "September",
    "Oktober",
    "November",
    "Dezember",
];

/// Server form field.
pub const FIELD_IGNORE: &str = "Nicht hochladen";
/// Server form note.
pub const IGNORE_NOTE: &str = "Namen mit Komma getrennt, * steht für beliebigen Text.";
