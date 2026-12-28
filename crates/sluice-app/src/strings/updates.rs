//! Texts of the updates, the changelog and the credits.

use super::{Text, language};
use sluice_core::UiLanguage::{English, German};

/// Menu entry, link and title of the dialog with all versions.
pub const CHANGELOG: Text = Text::new("Changelog", "Changelog");
/// Beside the version that is running.
pub const INSTALLED_VERSION: Text = Text::new("Installiert", "Installed");
/// Who made Sluice, in the about dialog.
pub const DEVELOPED_BY: Text = Text::new("Entwickelt von kiranfin", "Developed by kiranfin");

/// Menu entry and search command.
pub const CHECK_UPDATES: Text = Text::new("Nach Updates suchen", "Check for updates");
/// Page of the settings.
pub const PAGE_UPDATES: Text = Text::new("Updates", "Updates");
/// Box on that page.
pub const CHECK_AT_START: Text = Text::new(
    "Beim Start nach Updates suchen",
    "Check for updates at start",
);
/// Below it.
pub const CHECK_AT_START_DETAIL: Text = Text::new(
    "Sluice fragt dafür GitHub nach der neuesten Version.",
    "Sluice asks GitHub for the newest version.",
);
/// Button that searches now.
pub const CHECK_NOW: Text = Text::new("Jetzt suchen", "Check now");
/// While it searches.
pub const CHECKING: Text = Text::new("Suche nach Updates …", "Checking for updates …");
/// The search failed.
pub const CHECK_FAILED: Text = Text::new(
    "Nach Updates konnte nicht gesucht werden. Prüfe die Internetverbindung.",
    "Couldn't check for updates. Check the internet connection.",
);
/// Button in the settings that brings up the update dialog.
pub const SHOW_UPDATE: Text = Text::new("Anzeigen …", "Show …");

/// Title of the dialog that offers a newer version.
pub const UPDATE_TITLE: Text = Text::new("Update verfügbar", "Update available");
/// Title while the new version is loaded.
pub const UPDATING_TITLE: Text = Text::new("Sluice wird aktualisiert", "Updating Sluice");
/// Title of a search by hand.
pub const SEARCHING_TITLE: Text = Text::new("Updates", "Updates");
/// Title when the new version could not be loaded.
pub const UPDATE_FAILED_TITLE: Text = Text::new("Update nicht möglich", "Update failed");
/// Button that loads and installs.
pub const UPDATE_NOW: Text = Text::new("Jetzt aktualisieren", "Update now");
/// Button that stops asking about this version.
pub const SKIP_VERSION: Text = Text::new("Diese Version überspringen", "Skip this version");
/// Button and link to the release in the browser.
pub const RELEASE_PAGE: Text = Text::new("Releaseseite öffnen", "Open release page");
/// Why the portable program does not update itself.
pub const PORTABLE_NOTE: Text = Text::new(
    "Das tragbare Sluice aktualisiert sich nicht selbst. Die neue Version liegt auf der Releaseseite.",
    "The portable Sluice doesn't update itself. The new version is on the release page.",
);
/// Under the notes of an update, before it is started.
pub const RESTART_NOTE: Text = Text::new(
    "Sluice schließt sich kurz und öffnet sich danach wieder mit deinen Tabs.",
    "Sluice closes for a moment and then opens again with your tabs.",
);
/// While the file is loaded and its size is not known yet.
pub const UPDATE_LOADING: Text = Text::new("Wird geladen …", "Downloading …");
/// While the loaded file is checked.
pub const VERIFYING: Text = Text::new("Wird geprüft …", "Checking the file …");
/// The download did not get through.
pub const LOAD_UNREACHABLE: Text = Text::new(
    "Die neue Version konnte nicht geladen werden. Prüfe die Internetverbindung.",
    "The new version couldn't be downloaded. Check the internet connection.",
);
/// The file or its signature is wrong.
pub const LOAD_NOT_VERIFIED: Text = Text::new(
    "Die neue Version ließ sich nicht prüfen und wurde nicht gestartet.",
    "The new version couldn't be verified and wasn't started.",
);
/// The file could not be written.
pub const LOAD_NOT_SAVED: Text = Text::new(
    "Die neue Version konnte nicht gespeichert werden.",
    "The new version couldn't be saved.",
);

/// No newer version.
#[must_use]
pub fn up_to_date(version: &str) -> String {
    match language() {
        German => format!("Sluice {version} ist auf dem neuesten Stand."),
        English => format!("Sluice {version} is up to date."),
    }
}
/// A newer version, in the dialog and the settings.
#[must_use]
pub fn newer_version(version: &str, current: &str) -> String {
    match language() {
        German => format!("Sluice {version} ist verfügbar, installiert ist {current}."),
        English => format!("Sluice {version} is available, you have {current}."),
    }
}
/// How far the download is.
#[must_use]
pub fn update_loading(percent: u64) -> String {
    match language() {
        German => format!("Wird geladen, {percent} %"),
        English => format!("Downloading, {percent}%"),
    }
}
