//! Core of Sluice: models and rules without any user interface or network code.

mod appearance;
mod entry;
mod file_kind;
mod filezilla;
mod known_hosts;
mod local;
mod profile;
mod remote_path;
mod settings;
mod store;

pub use appearance::{Accent, Appearance, ColorScheme, Density, Typeface};
pub use entry::{Entry, EntryKind, SortKey, SortOrder, visible};
pub use file_kind::FileKind;
pub use filezilla::{Import, ImportError, ImportedServer, parse_sitemanager};
pub use known_hosts::{HostKey, KnownHost, KnownHosts, Trust};
pub use local::list_folder;
pub use profile::{Login, Protocol, ServerId, ServerProfile};
pub use remote_path::RemotePath;
pub use settings::Settings;
pub use store::{Store, StoreError};
