//! Texts about `sudo`: the buttons that use it, its password and why it does not work.

use super::{Text, language};
use sluice_core::UiLanguage::{English, German};
use sluice_remote::{NoRoot, RemoteError};

/// The buttons that go on with `sudo`.
pub const SAVE_AS_ROOT: Text = Text::new("Mit sudo speichern", "Save with sudo");
/// See above.
pub const OPEN_AS_ROOT: Text = Text::new("Mit sudo öffnen", "Open with sudo");
/// See above.
pub const FOLLOW_AS_ROOT: Text = Text::new("Mit sudo verfolgen", "Follow with sudo");

/// The mark below a file that is read and written with `sudo`, and what it means.
pub const WITH_ROOT: Text = Text::new("Mit sudo", "With sudo");
/// See above.
pub const WITH_ROOT_TIP: Text = Text::new(
    "Diese Datei wird als root gelesen und geschrieben",
    "This file is read and written as root",
);
/// In the status bar while a password is kept.
pub const ROOT_KNOWN: Text = Text::new("sudo-Passwort gemerkt", "sudo password remembered");

/// The question for the password.
pub const SUDO_TITLE: Text = Text::new("Passwort für sudo", "Password for sudo");
/// See above.
pub const SUDO_WRONG: Text = Text::new("Das Passwort stimmt nicht.", "The password is wrong.");
/// See above.
pub const SUDO_KEPT: Text = Text::new(
    "Sluice merkt es sich nur, bis du die Verbindung trennst.",
    "Sluice remembers it only until you disconnect.",
);
/// See above.
pub const SUDO_GO_ON: Text = Text::new("Weiter", "Continue");

/// Where `sudo` does not work.
pub const NO_ROOT_TITLE: Text = Text::new("Mit sudo geht es nicht", "sudo doesn't work here");
/// The button that leads to the terminal from there.
pub const OPEN_TERMINAL: Text = Text::new("Terminal öffnen", "Open terminal");

/// Beside "Direkt schreiben": what the other way does.
pub const ROOT_WRITES_BESIDE: Text = Text::new(
    "Mit sudo schreibt Sluice wie gewohnt neben die Datei und benennt um.",
    "With sudo Sluice writes next to the file as usual and renames.",
);
/// A file for another program that only `sudo` may read.
pub const ROOT_OPEN_BODY: Text = Text::new(
    "Du darfst die Datei nicht lesen. Mit sudo holt Sluice sie auf \
     diesen PC, und dein Programm öffnet die Kopie. Was du dort speicherst, schreibt Sluice wieder \
     mit sudo.",
    "You are not allowed to read the file. With sudo Sluice fetches it to this PC, and your \
     program opens the copy. What you save there, Sluice writes back with sudo.",
);
/// A save of another program that only `sudo` may write.
pub const ROOT_SAVE_BODY: Text = Text::new(
    "Du darfst die Datei nicht schreiben. Mit sudo schreibt Sluice \
     wie gewohnt neben die Datei und benennt um.",
    "You are not allowed to write the file. With sudo Sluice writes next to the file as usual \
     and renames.",
);
/// Why a file did not arrive or was not saved.
pub const DENIED: Text = Text::new("Keine Berechtigung.", "No permission.");

/// Who is asked for which password.
#[must_use]
pub fn sudo_lead(server: &str, user: &str) -> String {
    match language() {
        German => format!("Für sudo auf {server} braucht es das Passwort von {user}."),
        English => format!("sudo on {server} needs the password of {user}."),
    }
}

/// What is wrong with `sudo` here.
#[must_use]
pub fn no_root_lead(reason: NoRoot, server: &str, user: &str) -> String {
    match language() {
        German => match reason {
            NoRoot::NotAllowed => format!("{user} darf auf {server} kein sudo verwenden."),
            NoRoot::NeedsTerminal => format!("sudo verlangt auf {server} ein Terminal."),
            NoRoot::Missing => format!("Auf {server} gibt es kein sudo."),
            NoRoot::Unanswered => format!("sudo antwortet auf {server} nicht wie erwartet."),
        },
        English => match reason {
            NoRoot::NotAllowed => format!("{user} may not use sudo on {server}."),
            NoRoot::NeedsTerminal => format!("sudo on {server} demands a terminal."),
            NoRoot::Missing => format!("There is no sudo on {server}."),
            NoRoot::Unanswered => format!("sudo doesn't answer as expected on {server}."),
        },
    }
}

/// What can be done about it.
#[must_use]
pub fn no_root_hint(reason: NoRoot) -> Text {
    match reason {
        NoRoot::NotAllowed | NoRoot::Missing => Text::new(
            "Ein Konto mit mehr Rechten kann die Datei ändern, oder du fragst, wer den Server \
             verwaltet.",
            "An account with more rights can change the file, or ask whoever runs the server.",
        ),
        NoRoot::NeedsTerminal => Text::new(
            "Sluice kann das nicht. Im Terminal geht es.",
            "Sluice can't do that. It works in the terminal.",
        ),
        NoRoot::Unanswered => Text::new(
            "Im Terminal siehst du, was sudo will.",
            "The terminal shows you what sudo wants.",
        ),
    }
}

/// The question before another program gets a file that only `sudo` may read.
#[must_use]
pub fn root_open_title(name: &str) -> String {
    match language() {
        German => format!("{name} mit sudo öffnen?"),
        English => format!("Open {name} with sudo?"),
    }
}

/// The question before a save of another program goes up with `sudo`.
#[must_use]
pub fn root_save_title(name: &str) -> String {
    match language() {
        German => format!("{name} mit sudo speichern?"),
        English => format!("Save {name} with sudo?"),
    }
}

/// Why a job that needs `sudo` did not work, where no dialog says it.
#[must_use]
pub fn sudo_error(error: &RemoteError) -> String {
    match error {
        RemoteError::BrokenSudoers(why) => {
            let why = why.lines().next().unwrap_or_default();
            match language() {
                German => {
                    format!("visudo lehnt die Datei ab, auf dem Server ist nichts geändert: {why}")
                }
                English => {
                    format!("visudo rejects the file, nothing has changed on the server: {why}")
                }
            }
        }
        RemoteError::NeedsRootPassword { .. } => Text::new(
            "Für sudo braucht es das Passwort.",
            "sudo needs the password.",
        )
        .into(),
        _ => format!("{NO_ROOT_TITLE}."),
    }
}
