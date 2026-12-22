//! The building blocks of every screen. Views use these, never the UI toolkit directly.

mod action_button;
mod avatar;
mod file_list;
mod file_tile;
mod panel;
mod segmented;
mod status_tag;
mod surfaces;
mod transfer_popover;
mod window_header;

pub use action_button::{ActionButton, ButtonKind};
pub use avatar::{AvatarTint, avatar};
pub use file_list::{FileEntry, FileRow, file_list};
pub use file_tile::file_tile;
pub use panel::panel;
pub use segmented::Segmented;
pub use status_tag::{Status, status_tag};
pub use surfaces::{fingerprint_box, floating};
pub use transfer_popover::{Transfer, transfer_popover};
pub use window_header::window_header;
