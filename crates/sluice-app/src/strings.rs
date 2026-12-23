//! Every text the user can read, in one place.

mod connect;
mod files;
mod servers;
mod transfer;

pub use connect::*;
pub use files::*;
pub use servers::*;
pub use transfer::*;

/// Name of the app.
pub const APP_NAME: &str = "Sluice";
/// Menu entry for the component gallery.
pub const PAGE_GALLERY: &str = "Bausteine";

/// Window button.
pub const MINIMIZE: &str = "Minimieren";
/// Window button.
pub const MAXIMIZE: &str = "Maximieren";
/// Window button.
pub const CLOSE: &str = "Schließen";

/// Menu of the title line.
pub const MENU_FILE: &str = "Datei";
/// Menu of the title line.
pub const MENU_EDIT: &str = "Bearbeiten";
/// Menu of the title line.
pub const MENU_VIEW: &str = "Ansicht";
/// Menu of the title line.
pub const MENU_TRANSFER: &str = "Übertragung";
/// Menu entry.
pub const QUIT: &str = "Beenden";
/// Menu entry.
pub const DISCONNECT: &str = "Verbindung trennen";
/// Menu entry.
pub const MANAGE_SERVERS: &str = "Server verwalten …";

/// Middle of the title line.
#[must_use]
pub fn window_title(server: &str) -> String {
    format!("{server} - {APP_NAME}")
}

/// Status bar, with the address of the server.
#[must_use]
pub fn connected_to(host: &str) -> String {
    format!("Verbunden mit {host}")
}
/// Status bar: how the connection is protected.
pub const SAFE_SFTP: &str = "SFTP, verschlüsselt";
/// Status bar: how the connection is protected.
pub const SAFE_FTPS: &str = "FTPS, verschlüsselt";

/// Heading of the local file list.
pub const THIS_PC: &str = "Dieser PC";
/// Toolbar button, menu and list of servers. Also heading of the remote file list while
/// no server is chosen.
pub const SERVER: &str = "Server";

/// File status.
pub const STATUS_NEW: &str = "Neu";
/// File status.
pub const STATUS_CHANGED: &str = "Geändert";
/// File status.
pub const STATUS_OPEN: &str = "Offen";
/// File status.
pub const STATUS_SERVER_NEWER: &str = "Server neuer";

/// Setting name and explanation.
pub const SCHEME: (&str, &str) = ("Farbschema", "Gilt sofort für die ganze App.");
/// Setting name and explanation.
pub const ACCENT: (&str, &str) = ("Akzentfarbe", "Für Hauptknöpfe und Fortschritt.");
/// Setting name and explanation.
pub const DENSITY: (&str, &str) = ("Zeilenhöhe", "Kompakt zeigt mehr Dateien auf einmal.");
/// Setting name and explanation.
pub const TYPEFACE: (&str, &str) = ("Schrift", "Das Terminal behält seine eigene Schrift.");

/// Setting values.
pub const SCHEME_GRAPHIT: &str = "Graphit";
/// Setting values.
pub const SCHEME_AUBERGINE: &str = "Aubergine";
/// Setting values.
pub const SCHEME_HELL: &str = "Hell";
/// Setting values.
pub const ACCENT_NEUTRAL: &str = "Standard";
/// Setting values.
pub const ACCENT_BLUE: &str = "Blau";
/// Setting values.
pub const ACCENT_PEACH: &str = "Pfirsich";
/// Setting values.
pub const DENSITY_COMPACT: &str = "Kompakt";
/// Setting values.
pub const DENSITY_NORMAL: &str = "Normal";
/// Setting values.
pub const DENSITY_AIRY: &str = "Luftig";

/// Gallery heading.
pub const GALLERY_FINGERPRINT: &str = "Fingerabdruck (ED25519)";
