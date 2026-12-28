//! Texts about `sudo`: the buttons that use it, its password and why it does not work.

use sluice_remote::{NoRoot, RemoteError};

/// The buttons that go on with `sudo`.
pub const SAVE_AS_ROOT: &str = "Mit sudo speichern";
/// See above.
pub const OPEN_AS_ROOT: &str = "Mit sudo öffnen";
/// See above.
pub const FOLLOW_AS_ROOT: &str = "Mit sudo verfolgen";

/// The mark below a file that is read and written with `sudo`, and what it means.
pub const WITH_ROOT: &str = "Mit sudo";
/// See above.
pub const WITH_ROOT_TIP: &str = "Diese Datei wird als root gelesen und geschrieben";
/// In the status bar while a password is kept.
pub const ROOT_KNOWN: &str = "sudo-Passwort gemerkt";

/// The question for the password.
pub const SUDO_TITLE: &str = "Passwort für sudo";
/// See above.
pub const SUDO_WRONG: &str = "Das Passwort stimmt nicht.";
/// See above.
pub const SUDO_KEPT: &str = "Sluice merkt es sich nur, bis du die Verbindung trennst.";
/// See above.
pub const SUDO_GO_ON: &str = "Weiter";

/// Where `sudo` does not work.
pub const NO_ROOT_TITLE: &str = "Mit sudo geht es nicht";
/// The button that leads to the terminal from there.
pub const OPEN_TERMINAL: &str = "Terminal öffnen";

/// Beside "Direkt schreiben": what the other way does.
pub const ROOT_WRITES_BESIDE: &str =
    "Mit sudo schreibt Sluice wie gewohnt neben die Datei und benennt um.";
/// A file for another program that only `sudo` may read.
pub const ROOT_OPEN_BODY: &str = "Du darfst die Datei nicht lesen. Mit sudo holt Sluice sie auf \
     diesen PC, und dein Programm öffnet die Kopie. Was du dort speicherst, schreibt Sluice wieder \
     mit sudo.";
/// A save of another program that only `sudo` may write.
pub const ROOT_SAVE_BODY: &str = "Du darfst die Datei nicht schreiben. Mit sudo schreibt Sluice \
     wie gewohnt neben die Datei und benennt um.";
/// Why a file did not arrive or was not saved.
pub const DENIED: &str = "Keine Berechtigung.";

/// Who is asked for which password.
#[must_use]
pub fn sudo_lead(server: &str, user: &str) -> String {
    format!("Für sudo auf {server} braucht es das Passwort von {user}.")
}

/// What is wrong with `sudo` here.
#[must_use]
pub fn no_root_lead(reason: NoRoot, server: &str, user: &str) -> String {
    match reason {
        NoRoot::NotAllowed => format!("{user} darf auf {server} kein sudo verwenden."),
        NoRoot::NeedsTerminal => format!("sudo verlangt auf {server} ein Terminal."),
        NoRoot::Missing => format!("Auf {server} gibt es kein sudo."),
        NoRoot::Unanswered => format!("sudo antwortet auf {server} nicht wie erwartet."),
    }
}

/// What can be done about it.
#[must_use]
pub fn no_root_hint(reason: NoRoot) -> &'static str {
    match reason {
        NoRoot::NotAllowed | NoRoot::Missing => {
            "Ein Konto mit mehr Rechten kann die Datei ändern, oder du fragst, wer den Server \
             verwaltet."
        }
        NoRoot::NeedsTerminal => "Sluice kann das nicht. Im Terminal geht es.",
        NoRoot::Unanswered => "Im Terminal siehst du, was sudo will.",
    }
}

/// The question before another program gets a file that only `sudo` may read.
#[must_use]
pub fn root_open_title(name: &str) -> String {
    format!("{name} mit sudo öffnen?")
}

/// The question before a save of another program goes up with `sudo`.
#[must_use]
pub fn root_save_title(name: &str) -> String {
    format!("{name} mit sudo speichern?")
}

/// Why a job that needs `sudo` did not work, where no dialog says it.
#[must_use]
pub fn sudo_error(error: &RemoteError) -> String {
    match error {
        RemoteError::BrokenSudoers(why) => format!(
            "visudo lehnt die Datei ab, auf dem Server ist nichts geändert: {}",
            why.lines().next().unwrap_or_default()
        ),
        RemoteError::NeedsRootPassword { .. } => "Für sudo braucht es das Passwort.".to_owned(),
        _ => format!("{NO_ROOT_TITLE}."),
    }
}
