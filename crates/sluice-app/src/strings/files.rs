//! Texts of the file view and its errors.

use std::io;

use sluice_remote::{DirectWrite, RemoteError};

/// Shown while logging in.
pub const CONNECTING: &str = "Verbindet …";
/// Shown when the connection did not work.
pub const NOT_CONNECTED: &str = "Nicht verbunden";
/// Server side while no server is chosen.
pub const CHOOSE_CONNECTION: &str = "Womit möchtest du dich verbinden?";
/// Server side before the first server.
pub const NO_SERVERS: &str = "Noch kein Server.";
/// Connects again to the server that was left.
#[must_use]
pub fn connect_to(name: &str) -> String {
    format!("Mit {name} verbinden")
}

/// Column heading and sort button.
pub const COLUMN_NAME: &str = "Name";
/// Column heading and sort button.
pub const COLUMN_MODIFIED: &str = "Geändert";
/// Column heading and sort button.
pub const COLUMN_SIZE: &str = "Größe";
/// Column heading.
pub const COLUMN_STATUS: &str = "Status";
/// Button above a column.
pub const PARENT_FOLDER: &str = "Übergeordneter Ordner";
/// Menu entry.
pub const CHOOSE_LOCAL_FOLDER: &str = "Ordner auf diesem PC wählen …";
/// Menu entry.
pub const SELECT_ALL: &str = "Alles auswählen";
/// Menu entry.
pub const DESELECT: &str = "Auswahl aufheben";
/// Toolbar button and menu entry.
pub const REFRESH: &str = "Aktualisieren";
/// Name of the Delete key.
pub const KEY_DELETE: &str = "Entf";
/// Toggle for dot files and Windows hidden files.
pub const SHOW_HIDDEN: &str = "Versteckte Dateien";
/// Picks another local folder.
pub const CHOOSE_FOLDER: &str = "Ordner wählen";
/// Shown while a folder is read.
pub const LOADING: &str = "Lädt …";
/// Shown in a folder without entries.
pub const EMPTY_FOLDER: &str = "Dieser Ordner ist leer.";
/// A folder that is not there.
pub const NO_SUCH_FOLDER: &str = "Diesen Ordner gibt es nicht.";
/// Title over a typed folder that cannot be read.
pub const FOLDER_NOT_OPENED: &str = "Der Ordner lässt sich nicht öffnen.";
/// Below the title for a typed folder that is not there.
#[must_use]
pub fn folder_not_found(path: &str) -> String {
    format!("{path} wurde nicht gefunden. Prüfe die Schreibweise.")
}
/// Menu entry that turns the path into a field.
pub const TYPE_PATH: &str = "Pfad eingeben …";
/// Menu entry that opens the field above the list.
pub const FILTER_LIST: &str = "Liste filtern";
/// Grey text in that field.
pub const FILTER_HINT: &str = "Liste filtern";
/// Button behind that field.
pub const CLOSE_FILTER: &str = "Filter schließen (Esc)";
/// Shown in place of a list the filter leaves nothing of.
pub const NOTHING_MATCHES: &str = "Nichts passt zum Filter.";
/// Button below that.
pub const CLEAR_FILTER: &str = "Filter löschen";
/// How many entries the filter found.
#[must_use]
pub fn filter_hits(found: usize, all: usize) -> String {
    format!("{found} von {all}")
}

/// Menu entry.
pub const COPY_PATH: &str = "Pfad kopieren";
/// The same with several entries selected.
pub const COPY_PATHS: &str = "Pfade kopieren";
/// Menu entry.
pub const COPY_SCP: &str = "scp-Befehl kopieren";
/// Said after one path went to the clipboard.
pub const PATH_COPIED: &str = "Pfad kopiert:";
/// Said after the command went there.
pub const SCP_COPIED: &str = "scp-Befehl kopiert:";
/// Menu entry.
pub const COPY_WEB: &str = "Webadresse kopieren";
/// Said after the address went to the clipboard.
pub const WEB_COPIED: &str = "Webadresse kopiert:";
/// Said after several paths went there.
#[must_use]
pub fn paths_copied(count: usize) -> String {
    format!("{count} Pfade kopiert")
}
/// Said instead for a name that could do something when pasted.
pub const NOT_COPIED: &str =
    "Nicht kopiert: Ein Name enthält Steuerzeichen und könnte beim Einfügen etwas ausführen.";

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
        io::ErrorKind::NotFound => NO_SUCH_FOLDER.into(),
        io::ErrorKind::PermissionDenied => "Du hast keinen Zugriff auf diesen Ordner.".into(),
        _ => format!("{FOLDER_FAILED} {error}").into(),
    }
}

/// Why only writing into the file itself would work.
fn direct_error(reason: DirectWrite) -> &'static str {
    match reason {
        DirectWrite::ClosedFolder => "Der Ordner erlaubt keine Zwischendatei.",
        DirectWrite::Permissions => "Die Zugriffsrechte der Datei lassen sich nicht übernehmen.",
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
        RemoteError::AnswerRejected => super::ANSWER_REJECTED.into(),
        RemoteError::NoAgent
        | RemoteError::AgentEmpty
        | RemoteError::AgentDeclined
        | RemoteError::AgentKeyMissing(_)
        | RemoteError::AgentKeysRejected { .. } => super::agent_error(error).into(),
        RemoteError::HungUp => super::LOGIN_EXPIRED.into(),
        RemoteError::NoChannel => super::NO_SESSION.into(),
        RemoteError::NoForwarding => "Der Zwischenserver erlaubt keine Weiterleitung.".into(),
        RemoteError::JumpUnreachable => "Der Zwischenserver erreicht den Server nicht.".into(),
        RemoteError::ServerChanged => "Der Server wurde inzwischen geändert.".into(),
        RemoteError::PassphraseRequired | RemoteError::PassphraseRejected => {
            "Die Passphrase passt nicht zur Schlüsseldatei.".into()
        }
        RemoteError::KeyUnreadable(_) => "Die Schlüsseldatei kann nicht gelesen werden. Sluice \
             versteht Schlüssel von OpenSSH und PuTTY."
            .into(),
        RemoteError::NoTls => "Der Server bietet keine verschlüsselte Verbindung an, deshalb \
             hat Sluice nichts gesendet. Wenn du unverschlüsselt verbinden willst, stell beim \
             Server FTP ein."
            .into(),
        RemoteError::LinkUnfollowed => "Sluice kann nicht feststellen, wohin dieser Link führt. \
             Öffne das Ziel selbst."
            .into(),
        RemoteError::NoShell => "Der Server bietet keine Shell an.".into(),
        RemoteError::NeedsRootPassword { .. }
        | RemoteError::NoRoot(_)
        | RemoteError::BrokenSudoers(_) => super::sudo_error(error).into(),
        RemoteError::PermissionDenied => "Du hast keinen Zugriff auf diesen Ordner.".into(),
        RemoteError::ChmodUnsupported => "Dieser Server kann keine Rechte ändern.".into(),
        RemoteError::NotFound => NO_SUCH_FOLDER.into(),
        RemoteError::Disconnected => "Die Verbindung wurde getrennt.".into(),
        RemoteError::AlreadyExists => "Dort gibt es schon etwas mit diesem Namen.".into(),
        RemoteError::NeedsDirectWrite(reason) => direct_error(*reason).into(),
        RemoteError::SetAside(path) => format!(
            "Die Verbindung ist beim Ersetzen abgebrochen. Die bisherige Datei kann auf dem \
             Server unter {path} liegen."
        )
        .into(),
        RemoteError::Changed(_) => "Die Datei auf dem Server hat sich geändert.".into(),
        RemoteError::Cancelled => "Abgebrochen.".into(),
        RemoteError::Incomplete { .. } => "Die Kopie ist unvollständig.".into(),
        RemoteError::NoVersion(_) => "Nicht hochgeladen: Die frühere Version ließ sich auf \
             diesem PC nicht speichern."
            .into(),
        RemoteError::Local(message) => {
            format!("Die Datei auf diesem PC macht Probleme: {message}").into()
        }
        RemoteError::Protocol(message) => format!("Der Server meldet: {message}").into(),
    }
}
