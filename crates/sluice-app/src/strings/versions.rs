//! Texts of the earlier versions of server files.

use super::{Text, language};
use sluice_core::UiLanguage::{English, German};
use sluice_remote::Unkept;

/// Menu entry of a server file and page of the settings.
pub const EARLIER_VERSIONS: Text = Text::new("Frühere Versionen", "Earlier versions");
/// Page of the settings.
pub const PAGE_VERSIONS: Text = Text::new("Versionen", "Versions");

/// Above the list.
pub const VERSIONS_INTRO: Text = Text::new(
    "Sluice hebt auf diesem PC auf, was ein Upload ersetzt hat.",
    "Sluice keeps on this PC what an upload replaced.",
);
/// Instead of the list.
pub const NO_VERSIONS: Text = Text::new(
    "Von dieser Datei gibt es noch keine. Sobald ein Upload sie \
    ersetzt, hebt Sluice die alte Fassung auf diesem PC auf.",
    "There are none of this file yet. As soon as an upload replaces it, Sluice keeps the old \
     version on this PC.",
);
/// Instead of the list while keeping is off for this server or altogether.
pub const NO_VERSIONS_OFF: Text = Text::new(
    "Von dieser Datei gibt es keine. Das Aufheben ist für \
    diesen Server ausgeschaltet.",
    "There are none of this file. Keeping them is turned off for this server.",
);
/// The list of versions cannot be read.
pub const VERSIONS_UNREADABLE: Text = Text::new(
    "Die früheren Versionen können nicht gelesen werden. \
    Näheres steht im Protokoll.",
    "The earlier versions can't be read. The log says more.",
);
/// Column of the list: when the content was last changed.
pub const VERSION_FROM: Text = Text::new("Stand vom", "Version of");
/// Column of the list.
pub const VERSION_SIZE: Text = Text::new("Größe", "Size");
/// Column of the list: when an upload replaced it.
pub const VERSION_REPLACED: Text = Text::new("Ersetzt", "Replaced");
/// Button of a version.
pub const VERSION_COMPARE: Text = Text::new("Vergleichen", "Compare");
/// Button of a version.
pub const VERSION_RESTORE: Text = Text::new("Wiederherstellen", "Restore");
/// Button below the differences of a version.
pub const VERSION_RESTORE_THIS: Text =
    Text::new("Diese Version wiederherstellen", "Restore this version");
/// Name of the older side of the differences.
pub const EARLIER_VERSION: Text = Text::new("Frühere Version", "Earlier version");
/// After the button, until the upload is through.
pub const RESTORING: Text = Text::new("Wird wiederhergestellt …", "Restoring …");
/// After the upload, when what it replaced was kept.
pub const RESTORED: Text = Text::new(
    "Wiederhergestellt. Was dabei ersetzt wurde, steht jetzt oben.",
    "Restored. What it replaced is now at the top.",
);
/// After the upload, when nothing was kept of what it replaced.
pub const RESTORED_ONLY: Text = Text::new("Wiederhergestellt.", "Restored.");
/// A version whose content cannot be copied for the upload.
pub const RESTORE_FAILED: Text = Text::new(
    "Die Version ließ sich nicht öffnen.",
    "The version couldn't be opened.",
);
/// Question before restoring over a file that is not kept.
pub const RESTORE_LOSES: Text = Text::new(
    "Die Fassung, die jetzt auf dem Server liegt, hebt Sluice \
    dabei nicht auf. Sie geht verloren.",
    "Sluice doesn't keep the version that is on the server now. It is lost.",
);

/// Heading of the list.
#[must_use]
pub fn versions_title(name: &str) -> String {
    match language() {
        German => format!("Frühere Versionen von {name}"),
        English => format!("Earlier versions of {name}"),
    }
}

/// An upload of a restored version that did not arrive.
#[must_use]
pub fn not_restored(reason: &str) -> String {
    match language() {
        German => format!("Nicht wiederhergestellt: {reason}"),
        English => format!("Not restored: {reason}"),
    }
}

/// Why an upload replaced a file without keeping it.
#[must_use]
pub fn without_version(why: Unkept) -> String {
    match why {
        Unkept::TooLarge(megabytes) => match language() {
            German => format!("ohne frühere Version (über {megabytes} MB)"),
            English => format!("without an earlier version (over {megabytes} MB)"),
        },
        Unkept::Unreadable => Text::new(
            "ohne frühere Version (der Server lässt die alte Datei nicht lesen)",
            "without an earlier version (the server doesn't let the old file be read)",
        )
        .into(),
    }
}

/// Box in the settings.
pub const KEEP_VERSIONS: Text = Text::new("Frühere Versionen aufheben", "Keep earlier versions");
/// Below the box.
pub const KEEP_VERSIONS_NOTE: Text = Text::new(
    "Bevor ein Upload eine Datei auf dem Server ersetzt, \
    speichert Sluice die alte Fassung auf diesem PC.",
    "Before an upload replaces a file on the server, Sluice saves the old version on this PC.",
);
/// Setting name.
pub const VERSIONS_PER_FILE: Text = Text::new("Pro Datei", "Per file");
/// Setting name.
pub const VERSIONS_LARGEST: Text = Text::new("Größte Datei", "Largest file");
/// Setting name.
pub const VERSIONS_TOTAL: Text = Text::new("Insgesamt", "In total");
/// Below the limits.
pub const VERSIONS_LIMIT_NOTE: Text = Text::new(
    "Wird es mehr, löscht Sluice die ältesten zuerst.",
    "If there is more, Sluice deletes the oldest first.",
);
/// Setting name: how much the versions take.
pub const VERSIONS_USED: Text = Text::new("Belegt", "In use");
/// Where nothing is kept yet.
pub const VERSIONS_NOTHING: Text = Text::new("Nichts", "Nothing");
/// Button of the settings and of its question.
pub const DELETE_ALL_VERSIONS: Text = Text::new("Alle löschen", "Delete all");
/// Heading of the question.
pub const DELETE_VERSIONS_TITLE: Text = Text::new(
    "Alle früheren Versionen löschen?",
    "Delete all earlier versions?",
);
/// Body of the question.
pub const DELETE_VERSIONS_BODY: Text = Text::new(
    "Danach lässt sich kein ersetzter Stand mehr \
    zurückholen. Die Dateien auf dem Server und auf diesem PC bleiben, wie sie sind.",
    "After that no replaced version can be brought back. The files on the server and on this PC \
     stay as they are.",
);
/// The versions could not be deleted.
pub const DELETE_VERSIONS_FAILED: Text = Text::new(
    "Die früheren Versionen ließen sich nicht löschen.",
    "The earlier versions couldn't be deleted.",
);

/// How much is kept.
#[must_use]
pub fn versions_used(count: usize, size: &str) -> String {
    let noun = match (language(), count) {
        (German, 1) => "Version",
        (German, _) => "Versionen",
        (English, 1) => "version",
        (English, _) => "versions",
    };
    format!("{count} {noun}, {size}")
}

/// Box in the server form.
pub const SERVER_KEEPS_VERSIONS: Text = Text::new(
    "Frühere Versionen auf diesem PC aufheben",
    "Keep earlier versions on this PC",
);
/// Below it.
pub const SERVER_VERSIONS_NOTE: Text = Text::new(
    "Schalte das aus, wenn auf dem Server Zugangsdaten oder andere Geheimnisse liegen.",
    "Turn this off if the server holds credentials or other secrets.",
);
