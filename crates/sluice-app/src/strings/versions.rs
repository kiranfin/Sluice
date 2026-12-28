//! Texts of the earlier versions of server files.

use sluice_remote::Unkept;

/// Menu entry of a server file and page of the settings.
pub const EARLIER_VERSIONS: &str = "Frühere Versionen";
/// Page of the settings.
pub const PAGE_VERSIONS: &str = "Versionen";

/// Above the list.
pub const VERSIONS_INTRO: &str = "Sluice hebt auf diesem PC auf, was ein Upload ersetzt hat.";
/// Instead of the list.
pub const NO_VERSIONS: &str = "Von dieser Datei gibt es noch keine. Sobald ein Upload sie \
    ersetzt, hebt Sluice die alte Fassung auf diesem PC auf.";
/// Instead of the list while keeping is off for this server or altogether.
pub const NO_VERSIONS_OFF: &str = "Von dieser Datei gibt es keine. Das Aufheben ist für \
    diesen Server ausgeschaltet.";
/// The list of versions cannot be read.
pub const VERSIONS_UNREADABLE: &str = "Die früheren Versionen können nicht gelesen werden. \
    Näheres steht im Protokoll.";
/// Column of the list: when the content was last changed.
pub const VERSION_FROM: &str = "Stand vom";
/// Column of the list.
pub const VERSION_SIZE: &str = "Größe";
/// Column of the list: when an upload replaced it.
pub const VERSION_REPLACED: &str = "Ersetzt";
/// Button of a version.
pub const VERSION_COMPARE: &str = "Vergleichen";
/// Button of a version.
pub const VERSION_RESTORE: &str = "Wiederherstellen";
/// Button below the differences of a version.
pub const VERSION_RESTORE_THIS: &str = "Diese Version wiederherstellen";
/// Name of the older side of the differences.
pub const EARLIER_VERSION: &str = "Frühere Version";
/// After the button, until the upload is through.
pub const RESTORING: &str = "Wird wiederhergestellt …";
/// After the upload, when what it replaced was kept.
pub const RESTORED: &str = "Wiederhergestellt. Was dabei ersetzt wurde, steht jetzt oben.";
/// After the upload, when nothing was kept of what it replaced.
pub const RESTORED_ONLY: &str = "Wiederhergestellt.";
/// A version whose content cannot be copied for the upload.
pub const RESTORE_FAILED: &str = "Die Version ließ sich nicht öffnen.";
/// Question before restoring over a file that is not kept.
pub const RESTORE_LOSES: &str = "Die Fassung, die jetzt auf dem Server liegt, hebt Sluice \
    dabei nicht auf. Sie geht verloren.";

/// Heading of the list.
#[must_use]
pub fn versions_title(name: &str) -> String {
    format!("Frühere Versionen von {name}")
}

/// An upload of a restored version that did not arrive.
#[must_use]
pub fn not_restored(reason: &str) -> String {
    format!("Nicht wiederhergestellt: {reason}")
}

/// Why an upload replaced a file without keeping it.
#[must_use]
pub fn without_version(why: Unkept) -> String {
    match why {
        Unkept::TooLarge(megabytes) => format!("ohne frühere Version (über {megabytes} MB)"),
        Unkept::Unreadable => {
            "ohne frühere Version (der Server lässt die alte Datei nicht lesen)".to_owned()
        }
    }
}

/// Box in the settings.
pub const KEEP_VERSIONS: &str = "Frühere Versionen aufheben";
/// Below the box.
pub const KEEP_VERSIONS_NOTE: &str = "Bevor ein Upload eine Datei auf dem Server ersetzt, \
    speichert Sluice die alte Fassung auf diesem PC.";
/// Setting name.
pub const VERSIONS_PER_FILE: &str = "Pro Datei";
/// Setting name.
pub const VERSIONS_LARGEST: &str = "Größte Datei";
/// Setting name.
pub const VERSIONS_TOTAL: &str = "Insgesamt";
/// Below the limits.
pub const VERSIONS_LIMIT_NOTE: &str = "Wird es mehr, löscht Sluice die ältesten zuerst.";
/// Setting name: how much the versions take.
pub const VERSIONS_USED: &str = "Belegt";
/// Where nothing is kept yet.
pub const VERSIONS_NOTHING: &str = "Nichts";
/// Button of the settings and of its question.
pub const DELETE_ALL_VERSIONS: &str = "Alle löschen";
/// Heading of the question.
pub const DELETE_VERSIONS_TITLE: &str = "Alle früheren Versionen löschen?";
/// Body of the question.
pub const DELETE_VERSIONS_BODY: &str = "Danach lässt sich kein ersetzter Stand mehr \
    zurückholen. Die Dateien auf dem Server und auf diesem PC bleiben, wie sie sind.";
/// The versions could not be deleted.
pub const DELETE_VERSIONS_FAILED: &str = "Die früheren Versionen ließen sich nicht löschen.";

/// How much is kept.
#[must_use]
pub fn versions_used(count: usize, size: &str) -> String {
    let noun = if count == 1 { "Version" } else { "Versionen" };
    format!("{count} {noun}, {size}")
}

/// Box in the server form.
pub const SERVER_KEEPS_VERSIONS: &str = "Frühere Versionen auf diesem PC aufheben";
/// Below it.
pub const SERVER_VERSIONS_NOTE: &str =
    "Schalte das aus, wenn auf dem Server Zugangsdaten oder andere Geheimnisse liegen.";
