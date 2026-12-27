//! Texts of the server management and dates.

use super::{Text, language};
use sluice_core::Protocol;
use sluice_core::UiLanguage::{English, German};

/// Status bar: an unencrypted connection.
pub const HOW_FTP: Text = Text::new("FTP, unverschlüsselt", "FTP, unencrypted");

/// Dialog heading.
pub const MANAGE_TITLE: Text = Text::new("Server verwalten", "Manage servers");
/// Adds a server.
pub const NEW_SERVER: Text = Text::new("Neuer Server", "New server");
/// Empties the form for a new server.
pub const NEW: Text = Text::new("Neu", "New");
/// Field label.
pub const FIELD_NAME: Text = Text::new("Name", "Name");
/// Field hint.
pub const NAME_HINT: Text = Text::new("Sonst die Adresse", "Otherwise the address");
/// Field label.
pub const FIELD_GROUP: Text = Text::new("Gruppe", "Group");
/// Field hint, and the menu entry that takes a server out of its group.
pub const NO_GROUP: Text = Text::new("Keine Gruppe", "No group");
/// Opens the list of the known groups.
pub const CHOOSE_GROUP: Text = Text::new("Gruppe wählen", "Choose group");
/// Makes a new server from a saved one.
pub const DUPLICATE: Text = Text::new("Duplizieren", "Duplicate");
/// The name the new one starts with.
#[must_use]
pub fn copy_name(name: &str) -> String {
    match language() {
        German => format!("{name} (Kopie)"),
        English => format!("{name} (copy)"),
    }
}
/// Explanation below the password of a duplicated server.
pub const PASSWORD_COPIED: Text = Text::new(
    "Das Passwort wird beim Speichern mitkopiert, solange Server, \
     Benutzer und Protokoll gleich bleiben.",
    "The password is copied along when you save, as long as server, user and protocol stay the \
     same.",
);
/// Field label.
pub const FIELD_ICON: Text = Text::new("Symbol", "Icon");
/// The icons of a server, in the order of `ServerIcon::ALL`.
pub const SERVER_ICON_NAMES: [Text; 59] = [
    Text::new("Server", "Server"),
    Text::new("Weltkugel", "Globe"),
    Text::new("Wolke", "Cloud"),
    Text::new("Datenbank", "Database"),
    Text::new("Haus", "House"),
    Text::new("Computer", "Computer"),
    Text::new("Terminal", "Terminal"),
    Text::new("Code", "Code"),
    Text::new("Einkaufswagen", "Shopping cart"),
    Text::new("Stern", "Star"),
    Text::new("Festplatte", "Hard drive"),
    Text::new("Prozessor", "Processor"),
    Text::new("Netzwerk", "Network"),
    Text::new("Router", "Router"),
    Text::new("WLAN", "Wi-Fi"),
    Text::new("Laptop", "Laptop"),
    Text::new("Smartphone", "Smartphone"),
    Text::new("Drucker", "Printer"),
    Text::new("Brief", "Letter"),
    Text::new("Sprechblase", "Speech bubble"),
    Text::new("Feed", "Feed"),
    Text::new("Verknüpfung", "Link"),
    Text::new("Schloss", "Lock"),
    Text::new("Schlüssel", "Key"),
    Text::new("Schild", "Shield"),
    Text::new("Git-Zweig", "Git branch"),
    Text::new("Käfer", "Bug"),
    Text::new("Klammern", "Braces"),
    Text::new("Würfel", "Cube"),
    Text::new("Paket", "Package"),
    Text::new("Container", "Container"),
    Text::new("Roboter", "Robot"),
    Text::new("Testkolben", "Test tube"),
    Text::new("Schraubenschlüssel", "Wrench"),
    Text::new("Zahnrad", "Gear"),
    Text::new("Laden", "Shop"),
    Text::new("Firma", "Company"),
    Text::new("Aktentasche", "Briefcase"),
    Text::new("Kreditkarte", "Credit card"),
    Text::new("Diagramm", "Chart"),
    Text::new("Gruppe", "Group"),
    Text::new("Doktorhut", "Graduation cap"),
    Text::new("Buch", "Book"),
    Text::new("Zeitung", "Newspaper"),
    Text::new("Kamera", "Camera"),
    Text::new("Musik", "Music"),
    Text::new("Film", "Film"),
    Text::new("Spiel", "Game"),
    Text::new("Farbpalette", "Palette"),
    Text::new("Herz", "Heart"),
    Text::new("Fahne", "Flag"),
    Text::new("Blitz", "Lightning"),
    Text::new("Flamme", "Flame"),
    Text::new("Rakete", "Rocket"),
    Text::new("Blatt", "Leaf"),
    Text::new("Kaffee", "Coffee"),
    Text::new("Edelstein", "Gem"),
    Text::new("Krone", "Crown"),
    Text::new("Pfote", "Paw"),
];
/// Heading of the server list and the button that opens its dialog.
pub const SERVERS: Text = Text::new("Server", "Servers");
/// Opens the list of all icons.
pub const MORE_ICONS: Text = Text::new("Alle Symbole zeigen", "Show all icons");
/// Closes it.
pub const FEWER_ICONS: Text = Text::new("Weniger Symbole zeigen", "Show fewer icons");
/// Field label.
pub const FIELD_COLOR: Text = Text::new("Farbe", "Color");
/// The colors of a server, in the order of their numbers.
pub const SERVER_COLOR_NAMES: [Text; 7] = [
    Text::new("Blau", "Blue"),
    Text::new("Orange", "Orange"),
    Text::new("Lila", "Purple"),
    Text::new("Türkis", "Teal"),
    Text::new("Gelb", "Yellow"),
    Text::new("Rot", "Red"),
    Text::new("Grau", "Gray"),
];
/// Field label.
pub const FIELD_PROTOCOL: Text = Text::new("Protokoll", "Protocol");
/// The protocols as offered in the form.
pub const PROTOCOLS: [(Protocol, Text); 3] = [
    (
        Protocol::Sftp,
        Text::new("SFTP (über SSH)", "SFTP (over SSH)"),
    ),
    (
        Protocol::Ftps,
        Text::new("FTPS (verschlüsselt)", "FTPS (encrypted)"),
    ),
    (
        Protocol::Ftp,
        Text::new("FTP (unverschlüsselt)", "FTP (unencrypted)"),
    ),
];
/// Below the protocol while it is plain FTP.
pub const FTP_WARNING: Text = Text::new(
    "FTP überträgt Passwort und Dateien unverschlüsselt. Nimm es nur im eigenen Netz.",
    "FTP sends password and files unencrypted. Use it only in your own network.",
);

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
pub const FIELD_HOST: Text = Text::new("Adresse", "Address");
/// Field hint.
pub const HOST_HINT: &str = "server.example.net";
/// Field label.
pub const FIELD_PORT: Text = Text::new("Port", "Port");
/// Field label.
pub const FIELD_USER: Text = Text::new("Benutzer", "User");
/// Field label.
pub const FIELD_LOCAL_DIR: Text = Text::new("Ordner auf diesem PC", "Folder on this PC");
/// Field label.
pub const FIELD_REMOTE_DIR: Text = Text::new("Ordner auf dem Server", "Folder on the server");
/// Field hint.
pub const REMOTE_DIR_HINT: Text = Text::new("Sonst der Startordner", "Otherwise the start folder");
/// Field label.
pub const FIELD_LOGIN: Text = Text::new("Anmeldung", "Sign-in");
/// Login choice.
pub const LOGIN_PASSWORD: Text = Text::new("Passwort", "Password");
/// Login choice.
pub const LOGIN_KEY: Text = Text::new("Schlüsseldatei", "Key file");
/// Login choice that keeps the password out of the Credential Manager.
pub const LOGIN_ASK: Text = Text::new("Immer fragen", "Always ask");
/// Explanation below the password.
pub const PASSWORD_NOTE: Text = Text::new(
    "Wird in der Windows-Anmeldeinformationsverwaltung gespeichert.",
    "Saved in Windows Credential Manager.",
);
/// Hint of the password field when one is saved.
pub const PASSWORD_KEPT: Text = Text::new("Unverändert", "Unchanged");
/// Picks a file or folder.
pub const BROWSE: Text = Text::new("Durchsuchen …", "Browse …");
/// Shown while no key file is chosen.
pub const NO_KEY_FILE: Text = Text::new("Noch keine Datei", "No file yet");
/// Shown while a server has no folder of its own on this PC.
pub const HOME_FOLDER: Text = Text::new("Sonst dein Benutzerordner", "Otherwise your user folder");
/// Form button.
pub const SAVE: Text = Text::new("Speichern", "Save");
/// Keeps nothing of what was typed.
pub const DISCARD: Text = Text::new("Verwerfen", "Discard");
/// Heading of the question before changes are lost; `None` for a server never saved.
#[must_use]
pub fn unsaved_title(name: Option<&str>) -> String {
    match (language(), name) {
        (German, None) => "Neuen Server speichern?".to_owned(),
        (German, Some(name)) => format!("Änderungen an {name} speichern?"),
        (English, None) => "Save the new server?".to_owned(),
        (English, Some(name)) => format!("Save the changes to {name}?"),
    }
}
/// Explanation of that question.
pub const UNSAVED_BODY: Text = Text::new(
    "Deine Eingaben sind noch nicht gespeichert.",
    "Your entries are not saved yet.",
);
/// Form button and dialog.
pub const REMOVE: Text = Text::new("Entfernen", "Remove");
/// Remove dialog heading.
#[must_use]
pub fn remove_title(name: &str) -> String {
    match language() {
        German => format!("{name} entfernen?"),
        English => format!("Remove {name}?"),
    }
}
/// Remove dialog explanation.
pub const REMOVE_BODY: Text = Text::new(
    "Sluice vergisst den Server und sein gespeichertes Passwort. Auf \
     dem Server ändert sich nichts.",
    "Sluice forgets the server and its saved password. Nothing changes on the server.",
);
/// Form validation.
pub const NEED_HOST: Text = Text::new(
    "Gib die Adresse deines Servers ein.",
    "Enter the address of your server.",
);
/// Form validation.
pub const NEED_PORT: Text = Text::new(
    "Der Port ist eine Zahl von 1 bis 65535.",
    "The port is a number from 1 to 65535.",
);
/// Form validation.
pub const NEED_USER: Text = Text::new("Gib den Benutzernamen ein.", "Enter the user name.");
/// Form validation.
pub const NEED_KEY: Text = Text::new("Wähle eine Schlüsseldatei aus.", "Choose a key file.");

/// Heading of what most people do not need, in the server form and the right click menu.
pub const ADVANCED: Text = Text::new("Erweitert", "Advanced");

/// That heading in the server form, saying how much below it is in use.
#[must_use]
pub fn advanced(count: usize) -> String {
    match (language(), count) {
        (_, 0) => ADVANCED.into(),
        (German, count) => format!("{ADVANCED} ({count} aktiv)"),
        (English, count) => format!("{ADVANCED} ({count} in use)"),
    }
}

/// Server form field.
pub const FIELD_IGNORE: Text = Text::new("Nicht hochladen", "Don't upload");
/// Server form note.
pub const IGNORE_NOTE: Text = Text::new(
    "Namen mit Komma getrennt, * steht für beliebigen Text.",
    "Names separated by commas, * stands for any text.",
);
