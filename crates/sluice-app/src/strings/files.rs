//! Texts of the file view and its errors.

use std::io;

use sluice_remote::RemoteError;

/// Navigation and page title of the server list.
pub const ALL_SERVERS: &str = "Alle Server";
/// Shown while logging in.
pub const CONNECTING: &str = "Verbindet …";
/// Shown when the connection did not work.
pub const NOT_CONNECTED: &str = "Nicht verbunden";

/// Column heading and sort button.
pub const COLUMN_NAME: &str = "Name";
/// Column heading and sort button.
pub const COLUMN_MODIFIED: &str = "Geändert";
/// Column heading and sort button.
pub const COLUMN_SIZE: &str = "Größe";
/// Toggle for dot files and Windows hidden files.
pub const SHOW_HIDDEN: &str = "Versteckte Dateien";
/// Picks another local folder.
pub const CHOOSE_FOLDER: &str = "Ordner wählen";
/// Shown while a folder is read.
pub const LOADING: &str = "Lädt …";
/// Shown in a folder without entries.
pub const EMPTY_FOLDER: &str = "Dieser Ordner ist leer.";
/// Button next to an error.
pub const RETRY: &str = "Erneut versuchen";
/// Button after the connection dropped.
pub const RECONNECT: &str = "Neu verbinden";
/// Fallback when a listing fails in an unexpected way.
pub const FOLDER_FAILED: &str = "Der Ordner konnte nicht gelesen werden.";

/// Why a local folder could not be read.
#[must_use]
pub fn local_error(error: &io::Error) -> gpui_kit::SharedString {
    match error.kind() {
        io::ErrorKind::NotFound => "Diesen Ordner gibt es nicht.".into(),
        io::ErrorKind::PermissionDenied => "Du hast keinen Zugriff auf diesen Ordner.".into(),
        _ => format!("{FOLDER_FAILED} {error}").into(),
    }
}

/// Why something on the server failed.
#[must_use]
pub fn remote_error(error: &RemoteError) -> gpui_kit::SharedString {
    match error {
        RemoteError::Unreachable(_) => {
            "Der Server ist nicht erreichbar. Prüfe Adresse, Port und Netzwerk.".into()
        }
        RemoteError::HostKeyChanged { .. } | RemoteError::NoHostKey => {
            "Der Schlüssel des Servers konnte nicht geprüft werden.".into()
        }
        RemoteError::AuthRejected => "Der Server hat die Anmeldung abgelehnt.".into(),
        RemoteError::PassphraseRequired | RemoteError::PassphraseRejected => {
            "Die Passphrase passt nicht zur Schlüsseldatei.".into()
        }
        RemoteError::KeyUnreadable(_) => "Die Schlüsseldatei kann nicht gelesen werden. Sluice \
             versteht Schlüssel von OpenSSH und PuTTY."
            .into(),
        RemoteError::PermissionDenied => "Du hast keinen Zugriff auf diesen Ordner.".into(),
        RemoteError::NotFound => "Diesen Ordner gibt es nicht.".into(),
        RemoteError::Disconnected => "Die Verbindung wurde getrennt.".into(),
        RemoteError::Protocol(message) => format!("Der Server meldet: {message}").into(),
    }
}
