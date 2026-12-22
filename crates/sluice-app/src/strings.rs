//! Every text the user can read, in one place.

mod connect;
mod files;
mod servers;

pub use connect::*;
pub use files::*;
pub use servers::*;

/// Name of the app.
pub const APP_NAME: &str = "Sluice";
/// Navigation entry for the component gallery.
pub const PAGE_GALLERY: &str = "Bausteine";

/// Window button.
pub const MINIMIZE: &str = "Minimieren";
/// Window button.
pub const MAXIMIZE: &str = "Maximieren";
/// Window button.
pub const CLOSE: &str = "Schließen";

/// Shown next to the server name.
pub const CONNECTED_SAFELY: &str = "Sicher verbunden";

/// Heading of the local file list.
pub const THIS_PC: &str = "Dieser PC";
/// Heading of the remote file list.
pub const SERVER: &str = "Server";

/// File status.
pub const STATUS_NEW: &str = "Neu";
/// File status.
pub const STATUS_CHANGED: &str = "Geändert";
/// File status.
pub const STATUS_OPEN: &str = "Offen";

/// Action bar button.
pub const RENAME: &str = "Umbenennen";
/// Action bar button.
pub const DELETE: &str = "Löschen";
/// Action bar button.
pub const EDIT: &str = "Bearbeiten";
/// Action bar button.
pub const UPLOAD: &str = "Hochladen";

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
pub const ACCENT_NEUTRAL: &str = "Neutral";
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
pub const GALLERY_PARTS: &str = "Bausteine";
/// Gallery heading.
pub const GALLERY_FINGERPRINT: &str = "Fingerabdruck (ED25519)";
