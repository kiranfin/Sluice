//! Texts of the list of transfers.

use sluice_core::UiLanguage::{English, German};
use sluice_remote::RemoteError;

use super::{Text, language, remote_error};

/// Toolbar button and heading.
pub const TRANSFERS: Text = Text::new("Übertragungen", "Transfers");
/// Column heading.
pub const COLUMN_FILE: Text = Text::new("Datei", "File");
/// Column heading.
pub const COLUMN_TARGET: Text = Text::new("Ziel", "Destination");
/// Column heading.
pub const COLUMN_PROGRESS: Text = Text::new("Fortschritt", "Progress");
/// Takes finished transfers off the list.
pub const CLEAR_FINISHED: Text = Text::new("Fertige entfernen", "Remove finished");
/// Empty list of transfers.
pub const NO_TRANSFERS: Text = Text::new(
    "Noch nichts übertragen. Wähle Dateien aus und klicke auf \
    Hochladen oder Herunterladen.",
    "Nothing transferred yet. Select files and click Upload or Download.",
);
/// Stops every transfer.
pub const CANCEL_ALL: Text = Text::new("Alle abbrechen", "Cancel all");
/// Stops one transfer.
pub const CANCEL_TRANSFER: Text = Text::new("Übertragung abbrechen", "Cancel transfer");
/// Starts a transfer again.
pub const RETRY_TRANSFER: Text = Text::new("Erneut versuchen", "Try again");
/// State of a transfer.
pub const UPLOADED: Text = Text::new("Hochgeladen", "Uploaded");
/// State of a transfer.
pub const DOWNLOADED: Text = Text::new("Heruntergeladen", "Downloaded");
/// State of a transfer.
pub const WAITING: Text = Text::new("Wartet", "Waiting");
/// State of a transfer after a lost connection.
pub const RETRYING: Text = Text::new("Neuer Versuch …", "Trying again …");
/// State of a transfer.
pub const CANCELLED: Text = Text::new("Abgebrochen", "Cancelled");
/// State of a transfer.
pub const NEEDS_ANSWER: Text = Text::new("Wartet auf dich", "Waiting for you");
/// State of a transfer whose connection only the user can open again.
pub const AWAITING_LOGIN: Text = Text::new("Wartet auf Anmeldung", "Waiting for sign-in");
/// Why a transfer that waited for a login cannot go on.
pub const SERVER_GONE: Text = Text::new(
    "Der Server ist nicht mehr gespeichert",
    "The server is no longer saved",
);

/// State of a transfer.
pub const UPLOADING: Text = Text::new("Wird hochgeladen", "Uploading");
/// State of a transfer.
pub const DOWNLOADING: Text = Text::new("Wird heruntergeladen", "Downloading");

/// How far a transfer is.
#[must_use]
pub fn percent(percent: u8) -> String {
    match language() {
        German => format!("{percent} %"),
        English => format!("{percent}%"),
    }
}

/// Why a file could not be transferred.
#[must_use]
pub fn transfer_error(error: &RemoteError) -> gpui_kit::SharedString {
    match error {
        RemoteError::PermissionDenied => Text::new(
            "Keine Berechtigung, Rechte prüfen",
            "No permission, check the rights",
        )
        .into(),
        RemoteError::ServerChanged => Text::new(
            "Der Server wurde inzwischen geändert",
            "The server has been edited in the meantime",
        )
        .into(),
        RemoteError::NotFound => Text::new(
            "Datei oder Ordner fehlt, neu laden",
            "File or folder is gone, reload",
        )
        .into(),
        RemoteError::AlreadyExists => Text::new(
            "Dort liegt ein Ordner mit diesem Namen",
            "A folder with this name is there",
        )
        .into(),
        other => remote_error(other),
    }
}

/// Tab of the lower area, with the number of transfers under way.
#[must_use]
pub fn transfers_tab(active: usize) -> String {
    if active == 0 {
        TRANSFERS.into()
    } else {
        format!("{TRANSFERS} ({active})")
    }
}
