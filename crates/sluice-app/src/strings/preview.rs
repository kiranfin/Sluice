//! Texts of the preview of pictures.

use crate::format;

/// Menu entry and command that shows a picture.
pub const PREVIEW: &str = "Vorschau";
/// Menu entry for a picture that is written as text.
pub const EDIT_AS_TEXT: &str = "Als Text bearbeiten";
/// Shows the whole picture.
pub const FIT: &str = "Einpassen";
/// Shows the picture in its own size.
pub const ACTUAL_SIZE: &str = "100 %";
/// Tooltip.
pub const SMALLER_TIP: &str = "Kleiner (-, Strg+Mausrad)";
/// Tooltip.
pub const LARGER_TIP: &str = "Größer (+, Strg+Mausrad)";
/// Tooltip.
pub const PICTURE_BEFORE_TIP: &str = "Vorheriges Bild (Pfeil links)";
/// Tooltip.
pub const PICTURE_AFTER_TIP: &str = "Nächstes Bild (Pfeil rechts)";
/// Heading while a picture is fetched and decoded.
pub const PICTURE_LOADING: &str = "Wird geladen …";
/// What explains it.
pub const PICTURE_UNKNOWN_BODY: &str = "Die Datei sieht nicht wie ein Bild aus.";
/// Why vector graphics are not on screen.
pub const SVG_NOT_DRAWN: &str = "Sluice kann diese Grafik nicht zeichnen.";
/// What explains it.
pub const PICTURE_TOO_SLOW_BODY: &str = "Sluice hat nach 10 Sekunden aufgehört.";
/// Why a server file that may not be read is not shown.
pub const PICTURE_DENIED: &str = "Der Server lässt dich diese Datei nicht lesen.";
/// Above an animation of which only the first frame is held.
pub const FIRST_FRAME_ONLY: &str = "Große Animation, darum nur das erste Bild.";
/// Above a picture with a side too long for the screen.
pub const SCALED_DOWN: &str = "Auf 8.192 Pixel Kantenlänge verkleinert.";
/// Above a picture whose file ends early.
pub const PICTURE_INCOMPLETE: &str =
    "Die Datei ist unvollständig, darum fehlt ein Teil des Bildes.";

/// Heading for a file or picture beyond the limits.
#[must_use]
pub fn picture_too_large(name: &str) -> String {
    format!("{name} ist zu groß für die Vorschau")
}

/// Heading for a kind that is known but not drawn.
#[must_use]
pub fn picture_not_shown(name: &str) -> String {
    format!("{name} zeigt Sluice nicht an")
}

/// Heading for a picture that cannot be read to its end.
#[must_use]
pub fn picture_is_broken(name: &str) -> String {
    format!("{name} ist beschädigt")
}

/// Heading for a file that is no picture at all.
#[must_use]
pub fn picture_unknown(name: &str) -> String {
    format!("{name} ist kein lesbares Bild")
}

/// Heading for vector graphics that take too long.
#[must_use]
pub fn picture_too_slow(name: &str) -> String {
    format!("{name} ist zu aufwendig zu zeichnen")
}

/// Heading for a file that did not arrive.
#[must_use]
pub fn picture_not_loaded(name: &str) -> String {
    format!("{name} konnte nicht geladen werden")
}

/// Heading for a file that may not or cannot be read.
#[must_use]
pub fn picture_unreadable(name: &str) -> String {
    format!("{name} ließ sich nicht lesen")
}

/// Why a file is not read at all.
#[must_use]
pub fn picture_file_too_large(size: &str, most: &str) -> String {
    let most = most.replace(",0 ", " ");
    format!("Die Datei hat {size}. Sluice zeigt Bilder dieser Art bis {most}.")
}

/// Why a picture is not decoded.
#[must_use]
pub fn picture_too_many_pixels(width: u32, height: u32, most: u64) -> String {
    format!(
        "Das Bild hat {} × {} Pixel. Sluice zeigt Bilder bis {} Millionen Pixel.",
        format::grouped(width.into()),
        format::grouped(height.into()),
        most / 1_000_000
    )
}

/// Why a kind is not drawn.
#[must_use]
pub fn picture_kind_not_shown(kind: &str) -> String {
    format!("{kind} gehört nicht zu den Bildern der Vorschau.")
}

/// Why a picture is not on screen.
#[must_use]
pub fn picture_broken(kind: &str) -> String {
    format!("Die Datei beginnt wie ein {kind}, lässt sich aber nicht bis zum Ende lesen.")
}

/// The size of a picture.
#[must_use]
pub fn pixels(width: u32, height: u32) -> String {
    format!(
        "{} × {} Pixel",
        format::grouped(width.into()),
        format::grouped(height.into())
    )
}

/// Which picture of the list is on screen.
#[must_use]
pub fn picture_of(number: usize, count: usize) -> String {
    format!("{number} von {count}")
}
