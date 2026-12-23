//! Texts on the way to a server: errors, fingerprints and secrets.

/// The server refused the key file.
pub const KEY_REJECTED: &str = "Der Server hat den Schlüssel abgelehnt.";
/// The trusted keys are damaged.
pub const KEYS_UNREADABLE: &str = "Die gemerkten Serverschlüssel sind nicht lesbar. Ohne sie \
     verbindet Sluice nicht.";

/// A data file could not be read.
#[must_use]
pub fn unreadable(file: &str) -> String {
    format!("{file} konnte nicht gelesen werden. Sluice ändert die Datei nicht.")
}

/// A data file could not be saved.
#[must_use]
pub fn unsaved(file: &str) -> String {
    format!("{file} konnte nicht gespeichert werden.")
}

/// Another instance holds the file.
#[must_use]
pub fn busy(file: &str) -> String {
    format!("{file} ist gerade belegt. Die Änderung wurde nicht gespeichert.")
}

/// The Credential Manager refused.
pub const SECRET_UNSAVED: &str =
    "Das Passwort konnte nicht in der Windows-Anmeldeinformationsverwaltung gespeichert werden.";

/// Heading of the dialog about a key never seen before.
pub const UNKNOWN_SERVER: &str = "Unbekannter Server";
/// Heading of the dialog about a changed key.
pub const CONNECTION_STOPPED: &str = "Verbindung gestoppt";

/// Explanation for a certificate that cannot be verified.
pub const UNKNOWN_CERTIFICATE_BODY: &str = "Windows kann das Zertifikat dieses Servers nicht \
     prüfen, zum Beispiel weil er es selbst ausgestellt hat. Vergleiche den Fingerabdruck mit \
     dem, den dein Anbieter angibt. Stimmt er überein, merkt Sluice ihn sich.";
/// Changed certificate explanation.
pub const CHANGED_CERTIFICATE_BODY: &str = "Sluice hat die Verbindung gestoppt und kein Passwort \
     gesendet. Entweder hat der Server ein neues Zertifikat, oder jemand gibt sich als dein \
     Server aus.";
/// Heading of a certificate's fingerprint.
pub const CERTIFICATE_LABEL: &str = "Fingerabdruck des Zertifikats (SHA-256)";
/// Accepts a changed certificate.
pub const ACCEPT_NEW_CERTIFICATE: &str = "Neues Zertifikat übernehmen";
/// What happened when a certificate changed.
#[must_use]
pub fn changed_certificate_title(name: &str) -> String {
    format!("{name} meldet sich mit einem anderen Zertifikat")
}

/// Explanation for a server whose valid certificate is gone.
pub const LOST_CERTIFICATE_BODY: &str = "Bisher hatte dieser Server ein Zertifikat, das \
     Windows prüfen konnte, jetzt nicht mehr. Sluice hat die Verbindung gestoppt und kein \
     Passwort gesendet. Entweder ist das Zertifikat abgelaufen oder falsch eingerichtet, oder \
     jemand gibt sich als dein Server aus.";
/// Heading for that.
#[must_use]
pub fn lost_certificate_title(name: &str) -> String {
    format!("{name} hat kein gültiges Zertifikat mehr")
}
/// Since when the certificate had been valid.
#[must_use]
pub fn certified_since(date: &str) -> String {
    format!("Gültiges Zertifikat bekannt seit {date}")
}

/// Question about a key never seen before.
#[must_use]
pub fn unknown_title(name: &str) -> String {
    format!("Ist das wirklich {name}?")
}
/// Explanation of that question.
pub const UNKNOWN_BODY: &str = "Du verbindest dich zum ersten Mal. Vergleiche den Fingerabdruck \
     mit dem, den dein Anbieter angibt. Stimmt er überein, merkt Sluice ihn sich und fragt nicht \
     wieder.";
/// Accepts a key never seen before.
pub const TRUST_AND_CONNECT: &str = "Stimmt, verbinden";
/// Heading of a fingerprint.
#[must_use]
pub fn fingerprint_label(algorithm: &str) -> String {
    format!("Fingerabdruck ({algorithm})")
}

/// What happened when a key changed.
#[must_use]
pub fn changed_title(name: &str) -> String {
    format!("{name} meldet sich mit einem anderen Schlüssel")
}
/// Changed key explanation.
pub const CHANGED_BODY: &str = "Sluice hat die Verbindung gestoppt und kein Passwort gesendet. \
     Entweder wurde der Server neu eingerichtet, oder jemand gibt sich als dein Server aus.";
/// When the old key was trusted.
#[must_use]
pub fn known_since(date: &str) -> String {
    format!("Bekannt seit {date}")
}
/// Heading of the new key.
pub const REPORTED_NOW: &str = "Jetzt gemeldet";
/// Confirmation before a new key can be accepted.
pub const CHECKED_FINGERPRINT: &str = "Ich habe den neuen Fingerabdruck am Server geprüft";
/// The safe choice.
pub const STAY_DISCONNECTED: &str = "Getrennt bleiben";
/// Accepts the new key.
pub const ACCEPT_NEW_KEY: &str = "Neuen Schlüssel übernehmen";

/// Dialog button.
pub const CANCEL: &str = "Abbrechen";
/// Dialog button and form button.
pub const CONNECT: &str = "Verbinden";
/// Password dialog heading.
#[must_use]
pub fn password_title(name: &str) -> String {
    format!("Passwort für {name}")
}
/// Passphrase dialog heading.
#[must_use]
pub fn passphrase_title(name: &str) -> String {
    format!("Passphrase für den Schlüssel von {name}")
}
/// The last password was wrong.
pub const PASSWORD_WRONG: &str = "Der Server hat das Passwort abgelehnt.";
/// The last passphrase was wrong.
pub const PASSPHRASE_WRONG: &str = "Die Passphrase passt nicht.";
/// Field label.
pub const PASSWORD: &str = "Passwort";
/// Field label.
pub const PASSPHRASE: &str = "Passphrase";
/// Checkbox in the dialog.
pub const REMEMBER: &str = "In der Windows-Anmeldeinformationsverwaltung speichern";
