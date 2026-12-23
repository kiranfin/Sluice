//! Texts of the settings, the help and the written keys.

/// Heading of the dialog and, with an ellipsis, its menu entry.
pub const SETTINGS: &str = "Einstellungen";
/// Menu entry.
pub const SETTINGS_ENTRY: &str = "Einstellungen …";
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
pub const ACCENT_NEUTRAL: &str = "Wie das Farbschema";
/// Setting value.
pub const ACCENT_BLUE: &str = "Blau";
/// Setting value.
pub const ACCENT_PEACH: &str = "Pfirsich";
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

/// Menu of the title line.
pub const MENU_HELP: &str = "Hilfe";
/// Menu entry and heading of its dialog.
pub const ABOUT: &str = "Über Sluice";
/// What the about dialog says.
pub const ABOUT_TEXT: &str = "Dateien zwischen diesem PC und deinen Servern, über SFTP.";
/// The version line of the about dialog.
#[must_use]
pub fn version(number: &str) -> String {
    format!("Sluice {number}")
}

/// Written name of the Control key.
pub const KEY_CONTROL: &str = "Strg";
/// Written name of the Shift key.
pub const KEY_SHIFT: &str = "Umschalt";
/// Written name of the Escape key.
pub const KEY_ESCAPE: &str = "Esc";
/// Written name of the Tab key.
pub const KEY_TAB: &str = "Tab";
