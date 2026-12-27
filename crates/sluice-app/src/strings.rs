//! Every text the user can read, in one place.

mod agent;
mod archives;
mod commands;
mod compare;
mod connect;
mod dates;
mod diff;
mod edit;
mod editor;
mod files;
mod folders;
mod import;
mod jump;
mod keys;
mod live;
mod local_file;
mod logs;
mod permissions;
mod plan;
mod preview;
mod queue;
mod saves;
mod search;
mod server_search;
mod servers;
mod settings;
mod sudo;
mod tabs;
mod terminal;
mod text;
mod transfer;
mod versions;

pub use agent::*;
pub use archives::*;
pub use commands::*;
pub use compare::*;
pub use connect::*;
pub use dates::*;
pub use diff::*;
pub use edit::*;
pub use editor::*;
pub use files::*;
pub use folders::*;
pub use import::*;
pub use jump::*;
pub use keys::*;
pub use live::*;
pub use local_file::*;
pub use logs::*;
pub use permissions::*;
pub use plan::*;
pub use preview::*;
pub use queue::*;
pub use saves::*;
pub use search::*;
pub use server_search::*;
pub use servers::*;
pub use settings::*;
pub use sudo::*;
pub use tabs::*;
pub use terminal::*;
pub use text::*;
pub use transfer::*;
pub use versions::*;

/// Name of the app.
pub const APP_NAME: &str = "Sluice";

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
/// Asked before quitting while something is under way.
pub const QUIT_TITLE: &str = "Sluice beenden?";
/// Menu entry.
pub const DISCONNECT: &str = "Verbindung trennen";
/// Menu entry.
pub const MANAGE_SERVERS: &str = "Server verwalten …";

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
pub const STATUS_SERVER_NEWER: &str = "Server neuer";
/// File status.
pub const STATUS_SERVER_ONLY: &str = "Nur auf dem Server";
/// State of a file an upload is working on.
pub const STATUS_UNDER_WAY: &str = "Wird übertragen";
