//! Every text the user can read, in one place.

use sluice_core::UiLanguage::{English, German};

mod agent;
mod archive_failures;
mod archives;
mod commands;
mod compare;
mod connect;
#[cfg(test)]
mod counts;
mod dates;
mod diff;
mod edit;
mod edit_closing;
mod editor;
mod errors;
mod files;
mod folders;
mod import;
mod jump;
mod keys;
mod live;
mod local_file;
mod logs;
mod moving;
mod overview;
mod permissions;
mod plan;
mod preview;
mod queue;
#[cfg(test)]
mod rules;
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
mod transfers;
mod unavailable;
mod updates;
mod versions;

pub use agent::*;
pub use archive_failures::*;
pub use archives::*;
pub use commands::*;
pub use compare::*;
pub use connect::*;
pub use dates::*;
pub use diff::*;
pub use edit::*;
pub use edit_closing::*;
pub use editor::*;
pub use errors::*;
pub use files::*;
pub use folders::*;
pub use import::*;
pub use jump::*;
pub use keys::*;
pub use live::*;
pub use local_file::*;
pub use logs::*;
pub use moving::*;
pub use overview::*;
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
pub use transfers::*;
pub use unavailable::*;
pub use updates::*;
pub use versions::*;

/// Name of the app.
pub const APP_NAME: &str = "Sluice";

/// Window button.
pub const MINIMIZE: Text = Text::new("Minimieren", "Minimize");
/// Window button.
pub const MAXIMIZE: Text = Text::new("Maximieren", "Maximize");
/// Window button.
pub const CLOSE: Text = Text::new("Schließen", "Close");

/// Menu of the title line.
pub const MENU_FILE: Text = Text::new("Datei", "File");
/// Menu of the title line.
pub const MENU_EDIT: Text = Text::new("Bearbeiten", "Edit");
/// Menu of the title line.
pub const MENU_VIEW: Text = Text::new("Ansicht", "View");
/// Menu of the title line.
pub const MENU_TRANSFER: Text = Text::new("Übertragung", "Transfer");
/// Menu entry.
pub const QUIT: Text = Text::new("Beenden", "Exit");
/// Asked before quitting while something is under way.
pub const QUIT_TITLE: Text = Text::new("Sluice beenden?", "Exit Sluice?");
/// Menu entry.
pub const DISCONNECT: Text = Text::new("Verbindung trennen", "Disconnect");
/// Menu entry.
pub const MANAGE_SERVERS: Text = Text::new("Server verwalten …", "Manage servers …");

/// Status bar, with the address of the server.
#[must_use]
pub fn connected_to(host: &str) -> String {
    match language() {
        German => format!("Verbunden mit {host}"),
        English => format!("Connected to {host}"),
    }
}
/// Status bar: how the connection is protected.
pub const SAFE_SFTP: Text = Text::new("SFTP, verschlüsselt", "SFTP, encrypted");
/// Status bar: how the connection is protected.
pub const SAFE_FTPS: Text = Text::new("FTPS, verschlüsselt", "FTPS, encrypted");

/// Heading of the local file list.
pub const THIS_PC: Text = Text::new("Dieser PC", "This PC");
/// Toolbar button, menu and list of servers. Also heading of the remote file list while
/// no server is chosen.
pub const SERVER: Text = Text::new("Server", "Server");

/// File status.
pub const STATUS_NEW: Text = Text::new("Neu", "New");
/// File status.
pub const STATUS_CHANGED: Text = Text::new("Geändert", "Changed");
/// File status.
pub const STATUS_SERVER_NEWER: Text = Text::new("Server neuer", "Server newer");
/// File status.
pub const STATUS_SERVER_ONLY: Text = Text::new("Nur auf dem Server", "Only on server");
/// State of a file an upload is working on.
pub const STATUS_UNDER_WAY: Text = Text::new("Wird übertragen", "Transferring");
