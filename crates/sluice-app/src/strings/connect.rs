//! Texts on the way to a server: errors, fingerprints and secrets.

use super::{Text, language};
use sluice_core::UiLanguage::{English, German};

/// The server refused the key file.
pub const KEY_REJECTED: Text = Text::new(
    "Der Server hat den Schlüssel abgelehnt.",
    "The server rejected the key.",
);
/// The trusted keys are damaged.
pub const KEYS_UNREADABLE: Text = Text::new(
    "Die gemerkten Serverschlüssel sind nicht lesbar. Ohne sie \
     verbindet Sluice nicht.",
    "The remembered server keys can't be read. Sluice doesn't connect without them.",
);

/// Data files could not be read. All of them are named, so that none is overlooked.
#[must_use]
pub fn unreadable(files: &[&str]) -> String {
    let (names, one) = (files.join(", "), files.len() == 1);
    match language() {
        German if one => {
            format!("{names} konnte nicht gelesen werden. Sluice ändert die Datei nicht.")
        }
        German => {
            format!("{names} konnten nicht gelesen werden. Sluice ändert die Dateien nicht.")
        }
        English if one => format!("{names} couldn't be read. Sluice leaves the file as it is."),
        English => format!("{names} couldn't be read. Sluice leaves these files as they are."),
    }
}

/// A data file could not be saved.
#[must_use]
pub fn unsaved(file: &str) -> String {
    match language() {
        German => format!("{file} konnte nicht gespeichert werden."),
        English => format!("{file} couldn't be saved."),
    }
}

/// Another instance holds the file.
#[must_use]
pub fn busy(file: &str) -> String {
    match language() {
        German => format!("{file} ist gerade belegt. Die Änderung wurde nicht gespeichert."),
        English => format!("{file} is in use. The change was not saved."),
    }
}

/// The Credential Manager refused.
pub const SECRET_UNSAVED: Text = Text::new(
    "Das Passwort konnte nicht in der Windows-Anmeldeinformationsverwaltung gespeichert werden.",
    "The password couldn't be saved in Windows Credential Manager.",
);

/// Heading of the dialog about a key never seen before.
pub const UNKNOWN_SERVER: Text = Text::new("Unbekannter Server", "Unknown server");
/// Heading of the dialog about a changed key.
pub const CONNECTION_STOPPED: Text = Text::new("Verbindung gestoppt", "Connection stopped");

/// Explanation for a certificate that cannot be verified.
pub const UNKNOWN_CERTIFICATE_BODY: Text = Text::new(
    "Windows kann das Zertifikat dieses Servers nicht \
     prüfen, zum Beispiel weil er es selbst ausgestellt hat. Vergleiche den Fingerabdruck mit \
     dem, den dein Anbieter angibt. Stimmt er überein, merkt Sluice ihn sich.",
    "Windows can't verify the certificate of this server, for example because the server issued \
     it itself. Compare the fingerprint with the one your provider gives. If it matches, Sluice \
     remembers it.",
);
/// Changed certificate explanation.
pub const CHANGED_CERTIFICATE_BODY: Text = Text::new(
    "Sluice hat die Verbindung gestoppt und kein Passwort \
     gesendet. Entweder hat der Server ein neues Zertifikat, oder jemand gibt sich als dein \
     Server aus.",
    "Sluice stopped the connection and sent no password. Either the server has a new \
     certificate, or someone is pretending to be your server.",
);
/// Heading of a certificate's fingerprint.
pub const CERTIFICATE_LABEL: Text = Text::new(
    "Fingerabdruck des Zertifikats (SHA-256)",
    "Fingerprint of the certificate (SHA-256)",
);
/// Accepts a changed certificate.
pub const ACCEPT_NEW_CERTIFICATE: Text =
    Text::new("Neues Zertifikat übernehmen", "Accept new certificate");
/// What happened when a certificate changed.
#[must_use]
pub fn changed_certificate_title(name: &str) -> String {
    match language() {
        German => format!("{name} meldet sich mit einem anderen Zertifikat"),
        English => format!("{name} presents a different certificate"),
    }
}

/// Explanation for a server whose valid certificate is gone.
pub const LOST_CERTIFICATE_BODY: Text = Text::new(
    "Bisher hatte dieser Server ein Zertifikat, das \
     Windows prüfen konnte, jetzt nicht mehr. Sluice hat die Verbindung gestoppt und kein \
     Passwort gesendet. Entweder ist das Zertifikat abgelaufen oder falsch eingerichtet, oder \
     jemand gibt sich als dein Server aus.",
    "Until now this server had a certificate that Windows could verify, now it has not. Sluice \
     stopped the connection and sent no password. Either the certificate has expired or is set \
     up wrongly, or someone is pretending to be your server.",
);
/// Heading for that.
#[must_use]
pub fn lost_certificate_title(name: &str) -> String {
    match language() {
        German => format!("{name} hat kein gültiges Zertifikat mehr"),
        English => format!("{name} no longer has a valid certificate"),
    }
}
/// Since when the certificate had been valid.
#[must_use]
pub fn certified_since(date: &str) -> String {
    match language() {
        German => format!("Gültiges Zertifikat bekannt seit {date}"),
        English => format!("Valid certificate known since {date}"),
    }
}

/// Question about a key never seen before.
#[must_use]
pub fn unknown_title(name: &str) -> String {
    match language() {
        German => format!("Ist das wirklich {name}?"),
        English => format!("Is this really {name}?"),
    }
}
/// Explanation of that question.
pub const UNKNOWN_BODY: Text = Text::new(
    "Du verbindest dich zum ersten Mal. Vergleiche den Fingerabdruck \
     mit dem, den dein Anbieter angibt. Stimmt er überein, merkt Sluice ihn sich und fragt nicht \
     wieder.",
    "You are connecting for the first time. Compare the fingerprint with the one your provider \
     gives. If it matches, Sluice remembers it and doesn't ask again.",
);
/// Accepts a key never seen before.
pub const TRUST_AND_CONNECT: Text = Text::new("Stimmt, verbinden", "It matches, connect");
/// Heading of a fingerprint.
#[must_use]
pub fn fingerprint_label(algorithm: &str) -> String {
    match language() {
        German => format!("Fingerabdruck ({algorithm})"),
        English => format!("Fingerprint ({algorithm})"),
    }
}

/// What happened when a key changed.
#[must_use]
pub fn changed_title(name: &str) -> String {
    match language() {
        German => format!("{name} meldet sich mit einem anderen Schlüssel"),
        English => format!("{name} presents a different key"),
    }
}
/// Changed key explanation.
pub const CHANGED_BODY: Text = Text::new(
    "Sluice hat die Verbindung gestoppt und kein Passwort gesendet. \
     Entweder wurde der Server neu eingerichtet, oder jemand gibt sich als dein Server aus.",
    "Sluice stopped the connection and sent no password. Either the server was set up again, or \
     someone is pretending to be your server.",
);
/// When the old key was trusted.
#[must_use]
pub fn known_since(date: &str) -> String {
    match language() {
        German => format!("Bekannt seit {date}"),
        English => format!("Known since {date}"),
    }
}
/// Heading of the new key.
pub const REPORTED_NOW: Text = Text::new("Jetzt gemeldet", "Reported now");
/// Confirmation before a new key can be accepted.
pub const CHECKED_FINGERPRINT: Text = Text::new(
    "Ich habe den neuen Fingerabdruck am Server geprüft",
    "I checked the new fingerprint on the server",
);
/// The safe choice.
pub const STAY_DISCONNECTED: Text = Text::new("Getrennt bleiben", "Stay disconnected");
/// Accepts the new key.
pub const ACCEPT_NEW_KEY: Text = Text::new("Neuen Schlüssel übernehmen", "Accept new key");

/// Dialog button.
pub const CANCEL: Text = Text::new("Abbrechen", "Cancel");
/// Dialog button and form button.
pub const CONNECT: Text = Text::new("Verbinden", "Connect");
/// Password dialog heading.
#[must_use]
pub fn password_title(name: &str) -> String {
    match language() {
        German => format!("Passwort für {name}"),
        English => format!("Password for {name}"),
    }
}
/// Passphrase dialog heading.
#[must_use]
pub fn passphrase_title(name: &str) -> String {
    match language() {
        German => format!("Passphrase für den Schlüssel von {name}"),
        English => format!("Passphrase for the key of {name}"),
    }
}
/// The last password was wrong.
pub const PASSWORD_WRONG: Text = Text::new(
    "Der Server hat das Passwort abgelehnt.",
    "The server rejected the password.",
);
/// The last passphrase was wrong.
pub const PASSPHRASE_WRONG: Text = Text::new(
    "Die Passphrase passt nicht.",
    "The passphrase doesn't match.",
);
/// Field label.
pub const PASSWORD: Text = Text::new("Passwort", "Password");
/// Field label.
pub const PASSPHRASE: Text = Text::new("Passphrase", "Passphrase");
/// Checkbox in the dialog.
pub const REMEMBER: Text = Text::new(
    "In der Windows-Anmeldeinformationsverwaltung speichern",
    "Save in Windows Credential Manager",
);

/// Heading of the dialog with the server's own questions.
#[must_use]
pub fn login_title(name: &str) -> String {
    match language() {
        German => format!("Anmeldung bei {name}"),
        English => format!("Sign in to {name}"),
    }
}
/// First line of that dialog.
pub const MORE_THAN_PASSWORD: Text = Text::new(
    "Der Server fragt nach mehr als dem Passwort.",
    "The server asks for more than the password.",
);
/// The same where the login is by key.
pub const MORE_THAN_KEY: Text = Text::new(
    "Der Server fragt nach mehr als dem Schlüssel.",
    "The server asks for more than the key.",
);
/// Above the words of the server.
pub const SERVER_SAYS: Text = Text::new("Nachricht vom Server", "Message from the server");
/// Note below the fields.
pub const ANSWERS_NOT_SAVED: Text = Text::new(
    "Sluice speichert deine Antwort nicht. Die Verbindung bleibt \
     offen, solange sie hält, und wird für Dateien, Übertragungen und Terminal gemeinsam genutzt.",
    "Sluice doesn't save your answer. The connection stays open as long as it lasts and is \
     shared by files, transfers and terminal.",
);
/// Dialog button.
pub const LOG_IN: Text = Text::new("Anmelden", "Sign in");
/// Label of a field the server gave no words for.
pub const ANSWER: Text = Text::new("Antwort", "Answer");
/// Heading of the dialog about a server that did not wait.
pub const LOGIN_ABORTED: Text = Text::new("Anmeldung abgebrochen", "Sign-in cancelled");
/// Explanation of that dialog.
pub const HUNG_UP_BODY: Text = Text::new(
    "Der Server hat die Verbindung beendet, während Sluice auf deine \
     Antwort gewartet hat.",
    "The server ended the connection while Sluice was waiting for your answer.",
);
/// What stays on screen afterwards.
pub const LOGIN_EXPIRED: Text = Text::new(
    "Der Server hat die Anmeldung beendet, weil die Antwort zu lange \
     gedauert hat.",
    "The server ended the sign-in because the answer took too long.",
);
/// The server refused what was answered.
pub const ANSWER_REJECTED: Text = Text::new(
    "Passwort oder Code stimmt nicht.",
    "Password or code is wrong.",
);
/// Starts the same login again.
pub const TRY_AGAIN: Text = Text::new("Noch einmal", "Try again");
/// Asks for the password before the next try.
pub const OTHER_PASSWORD: Text = Text::new("Anderes Passwort", "Another password");
/// The server limits the sessions of a connection.
pub const NO_SESSION: Text = Text::new(
    "Der Server erlaubt keine weitere Sitzung auf dieser Verbindung.",
    "The server allows no further session on this connection.",
);
