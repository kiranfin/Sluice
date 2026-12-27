//! Why something did not work, in words for the user.

use std::io;

use sluice_core::UiLanguage::{English, German};
use sluice_remote::{DirectWrite, RemoteError};

use super::{FOLDER_FAILED, NO_SUCH_FOLDER, Text, language, local_reason};

const UNREACHABLE: Text = Text::new(
    "Der Server ist nicht erreichbar. Prüfe Adresse, Port und Netzwerk.",
    "The server can't be reached. Check address, port and network.",
);
const KEY_UNCHECKED: Text = Text::new(
    "Der Schlüssel des Servers konnte nicht geprüft werden.",
    "The key of the server couldn't be checked.",
);
const SIGN_IN_REJECTED: Text = Text::new(
    "Der Server hat die Anmeldung abgelehnt.",
    "The server rejected the sign-in.",
);
const NO_FORWARDING: Text = Text::new(
    "Der Zwischenserver erlaubt keine Weiterleitung.",
    "The jump host doesn't allow forwarding.",
);
const JUMP_UNREACHABLE: Text = Text::new(
    "Der Zwischenserver erreicht den Server nicht.",
    "The jump host can't reach the server.",
);
const SERVER_EDITED: Text = Text::new(
    "Der Server wurde inzwischen geändert.",
    "The server has been edited in the meantime.",
);
const WRONG_PASSPHRASE: Text = Text::new(
    "Die Passphrase passt nicht zur Schlüsseldatei.",
    "The passphrase doesn't match the key file.",
);
const KEY_FILE_UNREADABLE: Text = Text::new(
    "Die Schlüsseldatei kann nicht gelesen werden. Sluice versteht Schlüssel von \
             OpenSSH und PuTTY.",
    "The key file can't be read. Sluice understands keys of OpenSSH and PuTTY.",
);
const NO_ENCRYPTION: Text = Text::new(
    "Der Server bietet keine verschlüsselte Verbindung an, deshalb hat Sluice nichts \
             gesendet. Wenn du unverschlüsselt verbinden willst, stell beim Server FTP ein.",
    "The server offers no encrypted connection, so Sluice sent nothing. To connect \
             without encryption, set the server to FTP.",
);
const LINK_UNFOLLOWED: Text = Text::new(
    "Sluice kann nicht feststellen, wohin dieser Link führt. Öffne das Ziel selbst.",
    "Sluice can't tell where this link leads. Open the target itself.",
);
const NO_SHELL: Text = Text::new(
    "Der Server bietet keine Shell an.",
    "The server offers no shell.",
);
const NO_ACCESS: Text = Text::new(
    "Du hast keinen Zugriff auf diesen Ordner.",
    "You don't have access to this folder.",
);
const NO_CHMOD: Text = Text::new(
    "Dieser Server kann keine Rechte ändern.",
    "This server can't change permissions.",
);
const NAME_EXISTS: Text = Text::new(
    "Dort gibt es schon etwas mit diesem Namen.",
    "There is already something with this name.",
);
const CHANGED_ON_SERVER: Text = Text::new(
    "Die Datei auf dem Server hat sich geändert.",
    "The file on the server has changed.",
);
const NO_VERSION_KEPT: Text = Text::new(
    "Nicht hochgeladen: Die frühere Version ließ sich auf diesem PC nicht speichern.",
    "Not uploaded: the earlier version couldn't be saved on this PC.",
);
const CONNECTION_LOST: Text =
    Text::new("Die Verbindung wurde getrennt.", "The connection was lost.");
const INCOMPLETE: Text = Text::new("Die Kopie ist unvollständig.", "The copy is incomplete.");
const STOPPED: Text = Text::new("Abgebrochen.", "Cancelled.");

/// Where the previous file may lie after a lost connection.
fn set_aside(path: &impl std::fmt::Display) -> String {
    match language() {
        German => format!(
            "Die Verbindung ist beim Ersetzen abgebrochen. Die bisherige Datei kann auf dem \
             Server unter {path} liegen."
        ),
        English => format!(
            "The connection dropped while replacing. The previous file may be on the server \
             at {path}."
        ),
    }
}

/// What went wrong with the file on this PC.
fn local_trouble(error: &io::Error) -> String {
    let reason = local_reason(error).get();
    match language() {
        German => format!("Die Datei auf diesem PC macht Probleme: {reason}"),
        English => format!("There is a problem with the file on this PC: {reason}"),
    }
}

/// The words of the server as they came, and what can be done about them.
fn server_says(message: &impl std::fmt::Display) -> String {
    let message = message.to_string();
    let words = message.trim().trim_end_matches('.');
    match language() {
        German => format!("Der Server meldet: {words}. Versuch es noch einmal."),
        English => format!("The server says: {words}. Please try again."),
    }
}

/// Why a local folder could not be read.
#[must_use]
pub fn local_error(error: &io::Error) -> gpui_kit::SharedString {
    let denied = Text::new(
        "Du hast keinen Zugriff auf diesen Ordner.",
        "You don't have access to this folder.",
    );
    match error.kind() {
        io::ErrorKind::NotFound => NO_SUCH_FOLDER.into(),
        io::ErrorKind::PermissionDenied => denied.into(),
        _ => format!("{FOLDER_FAILED} {}", local_reason(error).get()).into(),
    }
}

/// Why only writing into the file itself would work.
fn direct_error(reason: DirectWrite) -> Text {
    match reason {
        DirectWrite::ClosedFolder => Text::new(
            "Der Ordner erlaubt keine Zwischendatei.",
            "The folder doesn't allow a temporary file.",
        ),
        DirectWrite::Permissions => Text::new(
            "Die Zugriffsrechte der Datei lassen sich nicht übernehmen.",
            "The permissions of the file can't be kept.",
        ),
    }
}

/// Why something on the server failed.
#[must_use]
pub fn remote_error(error: &RemoteError) -> gpui_kit::SharedString {
    match error {
        RemoteError::Unreachable(_) => UNREACHABLE.into(),
        RemoteError::HostKeyChanged { .. } | RemoteError::NoHostKey => KEY_UNCHECKED.into(),
        RemoteError::AuthRejected => SIGN_IN_REJECTED.into(),
        RemoteError::AnswerRejected => super::ANSWER_REJECTED.into(),
        RemoteError::NoAgent
        | RemoteError::AgentEmpty
        | RemoteError::AgentDeclined
        | RemoteError::AgentKeyMissing(_)
        | RemoteError::AgentKeysRejected { .. } => super::agent_error(error).into(),
        RemoteError::HungUp => super::LOGIN_EXPIRED.into(),
        RemoteError::NoChannel => super::NO_SESSION.into(),
        RemoteError::NoForwarding => NO_FORWARDING.into(),
        RemoteError::JumpUnreachable => JUMP_UNREACHABLE.into(),
        RemoteError::ServerChanged => SERVER_EDITED.into(),
        RemoteError::PassphraseRequired | RemoteError::PassphraseRejected => {
            WRONG_PASSPHRASE.into()
        }
        RemoteError::KeyUnreadable(_) => KEY_FILE_UNREADABLE.into(),
        RemoteError::NoTls => NO_ENCRYPTION.into(),
        RemoteError::LinkUnfollowed => LINK_UNFOLLOWED.into(),
        RemoteError::NoShell => NO_SHELL.into(),
        RemoteError::NeedsRootPassword { .. }
        | RemoteError::NoRoot(_)
        | RemoteError::BrokenSudoers(_) => super::sudo_error(error).into(),
        RemoteError::PermissionDenied => NO_ACCESS.into(),
        RemoteError::ChmodUnsupported => NO_CHMOD.into(),
        RemoteError::NotFound => NO_SUCH_FOLDER.into(),
        RemoteError::Disconnected => CONNECTION_LOST.into(),
        RemoteError::AlreadyExists => NAME_EXISTS.into(),
        RemoteError::NeedsDirectWrite(reason) => direct_error(*reason).into(),
        RemoteError::SetAside(path) => set_aside(path).into(),
        RemoteError::Changed(_) => CHANGED_ON_SERVER.into(),
        RemoteError::Cancelled => STOPPED.into(),
        RemoteError::Incomplete { .. } => INCOMPLETE.into(),
        RemoteError::NoVersion(_) => NO_VERSION_KEPT.into(),
        RemoteError::Local(error) => local_trouble(error).into(),
        RemoteError::Protocol(message) => server_says(message).into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_server_says_is_followed_by_what_to_do() {
        let said = server_says(&"550 Failed to open file.");
        assert!(said.contains("550 Failed to open file. "), "{said}");
        assert!(!said.contains(".."), "{said}");
    }
}
