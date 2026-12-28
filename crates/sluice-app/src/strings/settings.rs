//! Texts of the settings, the help and the written keys.

use super::{Text, language};
use sluice_core::UiLanguage::{English, German};

/// Heading of the dialog and its menu entry.
pub const SETTINGS: Text = Text::new("Einstellungen", "Settings");
/// Page of the settings.
pub const PAGE_LOOK: Text = Text::new("Aussehen", "Appearance");
/// Page of the settings.
pub const PAGE_LAYOUT: Text = Text::new("Layout", "Layout");
/// Page of the settings and menu entry.
pub const PAGE_KEYS: Text = Text::new("Tastenkürzel", "Shortcuts");

/// Setting name.
pub const LANGUAGE: Text = Text::new("Sprache", "Language");
/// The value of that setting that follows Windows.
pub const LANGUAGE_WINDOWS: Text = Text::new("Wie Windows", "Like Windows");
/// A language is called the same in every language, namely as it calls itself.
pub const LANGUAGE_GERMAN: &str = "Deutsch";
/// See above.
pub const LANGUAGE_ENGLISH: &str = "English";

/// Setting name, also a heading in the view menu.
pub const SCHEME: Text = Text::new("Farbschema", "Color theme");
/// Setting name.
pub const ACCENT: Text = Text::new("Akzentfarbe", "Accent color");
/// Setting name.
pub const TYPEFACE: Text = Text::new("Schrift", "Font");
/// Setting name, also a heading in the view menu.
pub const DENSITY: Text = Text::new("Zeilenhöhe", "Row height");
/// Setting name.
pub const PANES: Text = Text::new("Dateilisten", "File lists");
/// Setting value.
pub const SCHEME_GRAPHIT: Text = Text::new("Graphit", "Graphite");
/// Setting value.
pub const SCHEME_AUBERGINE: Text = Text::new("Aubergine", "Aubergine");
/// Setting value.
pub const SCHEME_HELL: Text = Text::new("Hell", "Light");
/// Setting value.
pub const SCHEME_MITTERNACHT: Text = Text::new("Mitternacht", "Midnight");
/// Setting value.
pub const SCHEME_WALD: Text = Text::new("Wald", "Forest");
/// Setting value.
pub const SCHEME_ESPRESSO: Text = Text::new("Espresso", "Espresso");
/// Setting value.
pub const SCHEME_SCHWARZ: Text = Text::new("Schwarz", "Black");
/// Setting value.
pub const SCHEME_SAND: Text = Text::new("Sand", "Sand");
/// Setting value.
pub const SCHEME_NEBEL: Text = Text::new("Nebel", "Mist");
/// Setting name: the files with colors of one's own.
pub const OWN_SCHEMES: Text = Text::new("Eigene Schemata", "Own themes");
/// Button that writes a file to change.
pub const SCHEME_NEW: Text = Text::new("Neu aus diesem", "New from this one");
/// What a new file of that button is called.
pub const OWN_SCHEME_NAME: Text = Text::new("eigenes", "custom");
/// Button that reads the files again.
pub const SCHEME_RELOAD: Text = Text::new("Neu laden", "Reload");
/// Below the buttons.
pub const SCHEME_NOTE: Text = Text::new(
    "Jedes Schema ist eine Datei im Ordner „themes“ deiner Sluice-Daten.",
    "Each theme is a file in the folder “themes” of your Sluice data.",
);
/// A new file was written but no program opened it.
pub const SCHEME_NOT_OPENED: Text = Text::new(
    "Die neue Datei konnte nicht geöffnet werden.",
    "The new file couldn't be opened.",
);
/// A new file could not be written.
pub const SCHEME_NOT_CREATED: Text = Text::new(
    "Das Farbschema konnte nicht angelegt werden.",
    "The color theme couldn't be created.",
);
/// A file that is not a color scheme.
#[must_use]
pub fn scheme_unreadable(name: &str) -> String {
    match language() {
        German => format!(
            "Das Farbschema „{name}“ kann nicht gelesen werden. Näheres steht im Protokoll."
        ),
        English => format!("The color theme “{name}” can't be read. The log says more."),
    }
}
/// The chosen scheme has no file any more.
#[must_use]
pub fn scheme_missing(name: &str) -> String {
    match language() {
        German => format!("Das Farbschema „{name}“ fehlt. Sluice zeigt Graphit."),
        English => format!("The color theme “{name}” is missing. Sluice shows Graphite."),
    }
}
/// Setting value.
pub const ACCENT_NEUTRAL: Text = Text::new("Wie das Farbschema", "Like the color theme");
/// Setting value.
pub const ACCENT_BLUE: Text = Text::new("Blau", "Blue");
/// Setting value.
pub const ACCENT_PEACH: Text = Text::new("Pfirsich", "Peach");
/// Setting value: a color from the wheel.
pub const ACCENT_OWN: Text = Text::new("Eigene Farbe", "Own color");
/// Name of the slider below the color wheel.
pub const BRIGHTNESS: Text = Text::new("Helligkeit", "Brightness");
/// Name of the field that takes a color as `#RRGGBB`.
pub const COLOR_CODE: Text = Text::new("Farbcode", "Color code");
/// Setting value.
pub const DENSITY_COMPACT: Text = Text::new("Kompakt", "Compact");
/// Setting value.
pub const DENSITY_NORMAL: Text = Text::new("Normal", "Normal");
/// Setting value.
pub const DENSITY_AIRY: Text = Text::new("Luftig", "Spacious");
/// Setting value.
pub const PANES_BOTH: Text = Text::new("PC und Server", "PC and server");
/// Setting value.
pub const PANES_SERVER: Text = Text::new("Nur Server", "Server only");
/// Box on the look page.
pub const REDUCE_MOTION: Text = Text::new("Animationen reduzieren", "Reduce motion");
/// Below it.
pub const REDUCE_MOTION_DETAIL: Text = Text::new(
    "Listen springen dann wie bisher, ohne weiches Scrollen.",
    "Lists then jump as before, without smooth scrolling.",
);
/// Box on the layout page.
pub const SHOW_SIDEBAR: Text = Text::new("Serverliste anzeigen", "Show the server list");
/// Box on the layout page.
pub const SHOW_BOTTOM: Text = Text::new("Unteren Bereich anzeigen", "Show the bottom area");
/// Box on the layout page.
pub const SHOW_HIDDEN_FILES: Text = Text::new("Versteckte Dateien anzeigen", "Show hidden files");
/// Menu entry that shows or hides the list of servers.
pub const SIDEBAR: Text = Text::new("Serverliste", "Server list");
/// Button of the list of servers, and what keys can be given to.
pub const COLLAPSE_SIDEBAR: Text = Text::new("Serverliste einklappen", "Collapse the server list");
/// Button of the narrow list.
pub const EXPAND_SIDEBAR: Text = Text::new("Serverliste ausklappen", "Expand the server list");

/// Menu of the title line.
pub const MENU_HELP: Text = Text::new("Hilfe", "Help");
/// Menu entry and heading of its dialog.
pub const ABOUT: Text = Text::new("Über Sluice", "About Sluice");
/// What the about dialog says.
pub const ABOUT_TEXT: Text = Text::new(
    "Dateien zwischen diesem PC und deinen Servern, über SFTP, FTPS und FTP.",
    "Files between this PC and your servers, over SFTP, FTPS and FTP.",
);
/// The version line of the about dialog.
#[must_use]
pub fn version(number: &str) -> String {
    format!("Sluice {number}")
}

/// On the keys that wait to be pressed.
pub const PRESS_KEYS: Text = Text::new("Tasten drücken …", "Press keys …");
/// Where something has no keys.
pub const NO_KEYS: Text = Text::new("Keine", "None");
/// Heading on the page of the shortcuts.
pub const KEYS_FOR_FILES: Text = Text::new("Dateien", "Files");
/// Heading on the page of the shortcuts.
pub const KEYS_FOR_WINDOW: Text = Text::new("Fenster und Tabs", "Window and tabs");
/// Heading on the page of the shortcuts.
pub const KEYS_THAT_STAY: Text = Text::new("Nicht änderbar", "Can't be changed");
/// How the page of the shortcuts works.
pub const KEYS_NOTE: Text = Text::new(
    "Klicke auf Tasten und drücke neue. Rücktaste entfernt, Esc bricht ab.",
    "Click on keys and press new ones. Backspace removes, Esc cancels.",
);
/// Keys that mean something that cannot be changed.
pub const KEYS_FIXED: Text = Text::new(
    "Diese Tasten haben schon eine feste Bedeutung.",
    "These keys already have a fixed meaning.",
);
/// Keys that would get in the way of typing.
pub const KEYS_NEED_CONTROL: Text = Text::new(
    "Nimm Strg oder eine F-Taste dazu.",
    "Add Ctrl or use an F key.",
);
/// Alt and the Windows key are not used.
pub const KEYS_WITHOUT_ALT: Text = Text::new(
    "Alt und die Windows-Taste gehen hier nicht.",
    "Alt and the Windows key don't work here.",
);
/// Button that brings back the keys of Sluice.
pub const KEYS_RESET: Text = Text::new("Alle zurücksetzen", "Reset all");
/// After keys moved from somebody else.
#[must_use]
pub fn keys_taken(from: &str) -> String {
    match language() {
        German => format!("Die Tasten gehörten zu „{from}“ und sind dort jetzt frei."),
        English => format!("These keys belonged to “{from}” and are now free there."),
    }
}
/// A key that only counts in the terminal.
#[must_use]
pub fn in_terminal(label: &str) -> gpui_kit::SharedString {
    format!("{label} (Terminal)").into()
}
