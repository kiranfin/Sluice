//! Texts of the server management, the import and dates.

use sluice_core::Protocol;

/// Status bar: an unencrypted connection.
pub const HOW_FTP: &str = "FTP, unverschlüsselt";

/// Dialog heading.
pub const MANAGE_TITLE: &str = "Server verwalten";
/// Adds a server.
pub const NEW_SERVER: &str = "Neuer Server";
/// Empties the form for a new server.
pub const NEW: &str = "Neu";
/// Opens the import.
pub const IMPORT: &str = "Aus FileZilla übernehmen …";
/// Field label.
pub const FIELD_NAME: &str = "Name";
/// Field hint.
pub const NAME_HINT: &str = "Sonst die Adresse";
/// Field label.
pub const FIELD_GROUP: &str = "Gruppe";
/// Field hint, and the menu entry that takes a server out of its group.
pub const NO_GROUP: &str = "Keine Gruppe";
/// Opens the list of the known groups.
pub const CHOOSE_GROUP: &str = "Gruppe wählen";
/// Makes a new server from a saved one.
pub const DUPLICATE: &str = "Duplizieren";
/// The name the new one starts with.
#[must_use]
pub fn copy_name(name: &str) -> String {
    format!("{name} (Kopie)")
}
/// Explanation below the password of a duplicated server.
pub const PASSWORD_COPIED: &str = "Das Passwort wird beim Speichern mitkopiert, solange Server, \
     Benutzer und Protokoll gleich bleiben.";
/// Field label.
pub const FIELD_ICON: &str = "Symbol";
/// The icons of a server, in the order of `ServerIcon::ALL`.
pub const SERVER_ICON_NAMES: [&str; 59] = [
    "Server",
    "Weltkugel",
    "Wolke",
    "Datenbank",
    "Haus",
    "Computer",
    "Terminal",
    "Code",
    "Einkaufswagen",
    "Stern",
    "Festplatte",
    "Prozessor",
    "Netzwerk",
    "Router",
    "WLAN",
    "Laptop",
    "Smartphone",
    "Drucker",
    "Brief",
    "Sprechblase",
    "Feed",
    "Verknüpfung",
    "Schloss",
    "Schlüssel",
    "Schild",
    "Git-Zweig",
    "Käfer",
    "Klammern",
    "Würfel",
    "Paket",
    "Container",
    "Roboter",
    "Testkolben",
    "Schraubenschlüssel",
    "Zahnrad",
    "Laden",
    "Firma",
    "Aktentasche",
    "Kreditkarte",
    "Diagramm",
    "Gruppe",
    "Doktorhut",
    "Buch",
    "Zeitung",
    "Kamera",
    "Musik",
    "Film",
    "Spiel",
    "Farbpalette",
    "Herz",
    "Fahne",
    "Blitz",
    "Flamme",
    "Rakete",
    "Blatt",
    "Kaffee",
    "Edelstein",
    "Krone",
    "Pfote",
];
/// Opens the list of all icons.
pub const MORE_ICONS: &str = "Alle Symbole zeigen";
/// Closes it.
pub const FEWER_ICONS: &str = "Weniger Symbole zeigen";
/// Field label.
pub const FIELD_COLOR: &str = "Farbe";
/// The colors of a server, in the order of their numbers.
pub const SERVER_COLOR_NAMES: [&str; 7] =
    ["Blau", "Orange", "Lila", "Türkis", "Gelb", "Rot", "Grau"];
/// Field label.
pub const FIELD_PROTOCOL: &str = "Protokoll";
/// The protocols as offered in the form.
pub const PROTOCOLS: [(Protocol, &str); 3] = [
    (Protocol::Sftp, "SFTP (über SSH)"),
    (Protocol::Ftps, "FTPS (verschlüsselt)"),
    (Protocol::Ftp, "FTP (unverschlüsselt)"),
];
/// Below the protocol while it is plain FTP.
pub const FTP_WARNING: &str =
    "FTP überträgt Passwort und Dateien unverschlüsselt. Nimm es nur im eigenen Netz.";

/// The name of a protocol.
#[must_use]
pub fn protocol_name(protocol: Protocol) -> &'static str {
    match protocol {
        Protocol::Sftp => "SFTP",
        Protocol::Ftps => "FTPS",
        Protocol::Ftp => "FTP",
    }
}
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
/// Field label.
pub const FIELD_LOGIN: &str = "Anmeldung";
/// Login choice.
pub const LOGIN_PASSWORD: &str = "Passwort";
/// Login choice.
pub const LOGIN_KEY: &str = "Schlüsseldatei";
/// Login choice that keeps the password out of the Credential Manager.
pub const LOGIN_ASK: &str = "Immer fragen";
/// Explanation below the password.
pub const PASSWORD_NOTE: &str = "Wird in der Windows-Anmeldeinformationsverwaltung gespeichert.";
/// Hint of the password field when one is saved.
pub const PASSWORD_KEPT: &str = "Unverändert";
/// Picks a file or folder.
pub const BROWSE: &str = "Durchsuchen …";
/// Shown while no key file is chosen.
pub const NO_KEY_FILE: &str = "Noch keine Datei";
/// Shown while a server has no folder of its own on this PC.
pub const HOME_FOLDER: &str = "Sonst dein Benutzerordner";
/// Form button.
pub const SAVE: &str = "Speichern";
/// Keeps nothing of what was typed.
pub const DISCARD: &str = "Verwerfen";
/// Heading of the question before changes are lost; `None` for a server never saved.
#[must_use]
pub fn unsaved_title(name: Option<&str>) -> String {
    name.map_or_else(
        || "Neuen Server speichern?".to_owned(),
        |name| format!("Änderungen an {name} speichern?"),
    )
}
/// Explanation of that question.
pub const UNSAVED_BODY: &str = "Deine Eingaben sind noch nicht gespeichert.";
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

/// Import dialog heading.
pub const IMPORT_TITLE: &str = "Server aus FileZilla übernehmen";
/// Import dialog explanation.
pub const IMPORT_INTRO: &str =
    "Wähle aus, welche Server Sluice übernimmt. FileZilla bleibt unverändert.";
/// Heading when the import has nothing to offer.
pub const NOTHING_TO_IMPORT: &str = "Nichts zu übernehmen";
/// Every entry of `FileZilla` is already saved.
pub const ALL_IMPORTED: &str = "Alle Server aus FileZilla sind schon in Sluice.";
/// `FileZilla` is not installed or has no servers.
pub const NONE_IN_FILEZILLA: &str = "Auf diesem PC sind keine Server von FileZilla gespeichert.";
/// Closes a note.
pub const OK: &str = "OK";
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
