//! Texts of the preview of pictures.

use super::{Text, language};
use crate::format;
use sluice_core::UiLanguage::{English, German};

/// Menu entry and command that shows a picture.
pub const PREVIEW: Text = Text::new("Vorschau", "Preview");
/// Menu entry for a picture that is written as text.
pub const EDIT_AS_TEXT: Text = Text::new("Als Text bearbeiten", "Edit as text");
/// Shows the whole picture.
pub const FIT: Text = Text::new("Einpassen", "Fit");
/// How large a picture is shown.
#[must_use]
pub fn zoom(percent: f32) -> String {
    match language() {
        German => format!("{percent:.0} %"),
        English => format!("{percent:.0}%"),
    }
}
/// Shows the picture in its own size.
pub const ACTUAL_SIZE: Text = Text::new("100 %", "100%");
/// Tooltip.
pub const SMALLER_TIP: Text =
    Text::new("Kleiner (-, Strg+Mausrad)", "Smaller (-, Ctrl+mouse wheel)");
/// Tooltip.
pub const LARGER_TIP: Text = Text::new("Größer (+, Strg+Mausrad)", "Larger (+, Ctrl+mouse wheel)");
/// Tooltip.
pub const PICTURE_BEFORE_TIP: Text = Text::new(
    "Vorheriges Bild (Pfeil links)",
    "Previous picture (left arrow)",
);
/// Tooltip.
pub const PICTURE_AFTER_TIP: Text =
    Text::new("Nächstes Bild (Pfeil rechts)", "Next picture (right arrow)");
/// Heading while a picture is fetched and decoded.
pub const PICTURE_LOADING: Text = Text::new("Wird geladen …", "Loading …");
/// What explains it.
pub const PICTURE_UNKNOWN_BODY: Text = Text::new(
    "Die Datei sieht nicht wie ein Bild aus.",
    "The file doesn't look like a picture.",
);
/// Why vector graphics are not on screen.
pub const SVG_NOT_DRAWN: Text = Text::new(
    "Sluice kann diese Grafik nicht zeichnen.",
    "Sluice can't draw this graphic.",
);
/// What explains it.
pub const PICTURE_TOO_SLOW_BODY: Text = Text::new(
    "Sluice hat nach 10 Sekunden aufgehört.",
    "Sluice stopped after 10 seconds.",
);
/// Why a server file that may not be read is not shown.
pub const PICTURE_DENIED: Text = Text::new(
    "Der Server lässt dich diese Datei nicht lesen.",
    "The server doesn't let you read this file.",
);
/// Above an animation of which only the first frame is held.
pub const FIRST_FRAME_ONLY: Text = Text::new(
    "Große Animation, darum nur das erste Bild.",
    "Large animation, so only the first frame.",
);
/// Above a picture with a side too long for the screen.
pub const SCALED_DOWN: Text = Text::new(
    "Auf 8.192 Pixel Kantenlänge verkleinert.",
    "Scaled down to 8,192 pixels along the longer side.",
);
/// Above a picture whose file ends early.
pub const PICTURE_INCOMPLETE: Text = Text::new(
    "Die Datei ist unvollständig, darum fehlt ein Teil des Bildes.",
    "The file is incomplete, so a part of the picture is missing.",
);

/// Heading for a file or picture beyond the limits.
#[must_use]
pub fn picture_too_large(name: &str) -> String {
    match language() {
        German => format!("{name} ist zu groß für die Vorschau"),
        English => format!("{name} is too large for the preview"),
    }
}

/// Heading for a kind that is known but not drawn.
#[must_use]
pub fn picture_not_shown(name: &str) -> String {
    match language() {
        German => format!("{name} zeigt Sluice nicht an"),
        English => format!("Sluice doesn't show {name}"),
    }
}

/// Heading for a picture that cannot be read to its end.
#[must_use]
pub fn picture_is_broken(name: &str) -> String {
    match language() {
        German => format!("{name} ist beschädigt"),
        English => format!("{name} is damaged"),
    }
}

/// Heading for a file that is no picture at all.
#[must_use]
pub fn picture_unknown(name: &str) -> String {
    match language() {
        German => format!("{name} ist kein lesbares Bild"),
        English => format!("{name} is not a readable picture"),
    }
}

/// Heading for vector graphics that take too long.
#[must_use]
pub fn picture_too_slow(name: &str) -> String {
    match language() {
        German => format!("{name} ist zu aufwendig zu zeichnen"),
        English => format!("{name} takes too long to draw"),
    }
}

/// Heading for a file that did not arrive.
#[must_use]
pub fn picture_not_loaded(name: &str) -> String {
    match language() {
        German => format!("{name} konnte nicht geladen werden"),
        English => format!("{name} couldn't be loaded"),
    }
}

/// Heading for a file that may not or cannot be read.
#[must_use]
pub fn picture_unreadable(name: &str) -> String {
    match language() {
        German => format!("{name} ließ sich nicht lesen"),
        English => format!("{name} couldn't be read"),
    }
}

/// Why a file is not read at all.
#[must_use]
pub fn picture_file_too_large(size: &str, most: &str) -> String {
    // The limits are round numbers, written without their ",0".
    let most = most.replace(",0 ", " ").replace(".0 ", " ");
    match language() {
        German => format!("Die Datei hat {size}. Sluice zeigt Bilder dieser Art bis {most}."),
        English => format!("The file has {size}. Sluice shows pictures of this kind up to {most}."),
    }
}

/// Why a picture is not decoded.
#[must_use]
pub fn picture_too_many_pixels(width: u32, height: u32, most: u64) -> String {
    let (width, height) = (
        format::grouped(width.into()),
        format::grouped(height.into()),
    );
    let millions = most / 1_000_000;
    match language() {
        German => format!(
            "Das Bild hat {width} × {height} Pixel. Sluice zeigt Bilder bis {millions} \
             Millionen Pixel."
        ),
        English => format!(
            "The picture has {width} × {height} pixels. Sluice shows pictures up to {millions} \
             million pixels."
        ),
    }
}

/// Why a kind is not drawn.
#[must_use]
pub fn picture_kind_not_shown(kind: &str) -> String {
    match language() {
        German => format!("{kind} gehört nicht zu den Bildern der Vorschau."),
        English => format!("{kind} is not one of the pictures of the preview."),
    }
}

/// Why a picture is not on screen.
#[must_use]
pub fn picture_broken(kind: &str) -> String {
    match language() {
        German => {
            format!("Die Datei beginnt wie ein {kind}, lässt sich aber nicht bis zum Ende lesen.")
        }
        English => format!("The file starts like {kind}, but can't be read to the end."),
    }
}

/// The size of a picture.
#[must_use]
pub fn pixels(width: u32, height: u32) -> String {
    let (width, height) = (
        format::grouped(width.into()),
        format::grouped(height.into()),
    );
    let unit = Text::new("Pixel", "pixels");
    format!("{width} × {height} {unit}")
}

/// Which picture of the list is on screen.
#[must_use]
pub fn picture_of(number: usize, count: usize) -> String {
    match language() {
        German => format!("{number} von {count}"),
        English => format!("{number} of {count}"),
    }
}
