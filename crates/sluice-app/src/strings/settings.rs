//! Texts of the settings, the help and the written keys.

/// Heading of the dialog and its menu entry.
pub const SETTINGS: &str = "Einstellungen";
/// Page of the settings.
pub const PAGE_LOOK: &str = "Aussehen";
/// Page of the settings.
pub const PAGE_LAYOUT: &str = "Layout";
/// Page of the settings and menu entry.
pub const PAGE_KEYS: &str = "Tastenkürzel";

/// Setting name, also a heading in the view menu.
pub const SCHEME: &str = "Farbschema";
/// Setting name.
pub const ACCENT: &str = "Akzentfarbe";
/// Setting name.
pub const TYPEFACE: &str = "Schrift";
/// Setting name, also a heading in the view menu.
pub const DENSITY: &str = "Zeilenhöhe";
/// Setting name.
pub const PANES: &str = "Dateilisten";
/// Setting value.
pub const SCHEME_GRAPHIT: &str = "Graphit";
/// Setting value.
pub const SCHEME_AUBERGINE: &str = "Aubergine";
/// Setting value.
pub const SCHEME_HELL: &str = "Hell";
/// Setting value.
pub const SCHEME_MITTERNACHT: &str = "Mitternacht";
/// Setting value.
pub const SCHEME_WALD: &str = "Wald";
/// Setting value.
pub const SCHEME_ESPRESSO: &str = "Espresso";
/// Setting value.
pub const SCHEME_SCHWARZ: &str = "Schwarz";
/// Setting value.
pub const SCHEME_SAND: &str = "Sand";
/// Setting value.
pub const SCHEME_NEBEL: &str = "Nebel";
/// Setting name: the files with colors of one's own.
pub const OWN_SCHEMES: &str = "Eigene Schemata";
/// Button that writes a file to change.
pub const SCHEME_NEW: &str = "Neu aus diesem";
/// Button that reads the files again.
pub const SCHEME_RELOAD: &str = "Neu laden";
/// Below the buttons.
pub const SCHEME_NOTE: &str = "Jedes Schema ist eine Datei im Ordner „themes“ deiner Sluice-Daten.";
/// A new file was written but no program opened it.
pub const SCHEME_NOT_OPENED: &str = "Die neue Datei konnte nicht geöffnet werden.";
/// A new file could not be written.
pub const SCHEME_NOT_CREATED: &str = "Das Farbschema konnte nicht angelegt werden.";
/// A file that is not a color scheme.
#[must_use]
pub fn scheme_unreadable(name: &str) -> String {
    format!("Das Farbschema „{name}“ kann nicht gelesen werden. Näheres steht im Protokoll.")
}
/// The chosen scheme has no file any more.
#[must_use]
pub fn scheme_missing(name: &str) -> String {
    format!("Das Farbschema „{name}“ fehlt. Sluice zeigt Graphit.")
}
/// Setting value.
pub const ACCENT_NEUTRAL: &str = "Wie das Farbschema";
/// Setting value.
pub const ACCENT_BLUE: &str = "Blau";
/// Setting value.
pub const ACCENT_PEACH: &str = "Pfirsich";
/// Setting value: a color from the wheel.
pub const ACCENT_OWN: &str = "Eigene Farbe";
/// Name of the slider below the color wheel.
pub const BRIGHTNESS: &str = "Helligkeit";
/// Name of the field that takes a color as `#RRGGBB`.
pub const COLOR_CODE: &str = "Farbcode";
/// Setting value.
pub const DENSITY_COMPACT: &str = "Kompakt";
/// Setting value.
pub const DENSITY_NORMAL: &str = "Normal";
/// Setting value.
pub const DENSITY_AIRY: &str = "Luftig";
/// Setting value.
pub const PANES_BOTH: &str = "PC und Server";
/// Setting value.
pub const PANES_SERVER: &str = "Nur Server";
/// Box on the layout page.
pub const SHOW_SIDEBAR: &str = "Serverliste anzeigen";
/// Box on the layout page.
pub const SHOW_BOTTOM: &str = "Unteren Bereich anzeigen";
/// Box on the layout page.
pub const SHOW_HIDDEN_FILES: &str = "Versteckte Dateien anzeigen";
/// Menu entry that shows or hides the list of servers.
pub const SIDEBAR: &str = "Serverliste";
/// Button of the list of servers, and what keys can be given to.
pub const COLLAPSE_SIDEBAR: &str = "Serverliste einklappen";
/// Button of the narrow list.
pub const EXPAND_SIDEBAR: &str = "Serverliste ausklappen";

/// Menu of the title line.
pub const MENU_HELP: &str = "Hilfe";
/// Menu entry and heading of its dialog.
pub const ABOUT: &str = "Über Sluice";
/// What the about dialog says.
pub const ABOUT_TEXT: &str =
    "Dateien zwischen diesem PC und deinen Servern, über SFTP, FTPS und FTP.";
/// The version line of the about dialog.
#[must_use]
pub fn version(number: &str) -> String {
    format!("Sluice {number}")
}

/// On the keys that wait to be pressed.
pub const PRESS_KEYS: &str = "Tasten drücken …";
/// Where something has no keys.
pub const NO_KEYS: &str = "Keine";
/// Heading on the page of the shortcuts.
pub const KEYS_FOR_FILES: &str = "Dateien";
/// Heading on the page of the shortcuts.
pub const KEYS_FOR_WINDOW: &str = "Fenster und Tabs";
/// Heading on the page of the shortcuts.
pub const KEYS_THAT_STAY: &str = "Nicht änderbar";
/// How the page of the shortcuts works.
pub const KEYS_NOTE: &str = "Klicke auf Tasten und drücke neue. Rücktaste entfernt, Esc bricht ab.";
/// Keys that mean something that cannot be changed.
pub const KEYS_FIXED: &str = "Diese Tasten haben schon eine feste Bedeutung.";
/// Keys that would get in the way of typing.
pub const KEYS_NEED_CONTROL: &str = "Nimm Strg oder eine F-Taste dazu.";
/// Alt and the Windows key are not used.
pub const KEYS_WITHOUT_ALT: &str = "Alt und die Windows-Taste gehen hier nicht.";
/// Button that brings back the keys of Sluice.
pub const KEYS_RESET: &str = "Alle zurücksetzen";
/// After keys moved from somebody else.
#[must_use]
pub fn keys_taken(from: &str) -> String {
    format!("Die Tasten gehörten zu „{from}“ und sind dort jetzt frei.")
}
/// A key that only counts in the terminal.
#[must_use]
pub fn in_terminal(label: &str) -> gpui_kit::SharedString {
    format!("{label} (Terminal)").into()
}

/// Written name of the Control key.
pub const KEY_CONTROL: &str = "Strg";
/// Written name of the Shift key.
pub const KEY_SHIFT: &str = "Umschalt";
/// Written name of the Escape key.
pub const KEY_ESCAPE: &str = "Esc";
/// Written name of the Tab key.
pub const KEY_TAB: &str = "Tab";
/// Written name of the Insert key.
pub const KEY_INSERT: &str = "Einfg";
/// Written name of the Home key.
pub const KEY_HOME: &str = "Pos1";
/// Written name of the End key.
pub const KEY_END: &str = "Ende";
/// Written name of the Page Up key.
pub const KEY_PAGE_UP: &str = "Bild auf";
/// Written name of the Page Down key.
pub const KEY_PAGE_DOWN: &str = "Bild ab";
