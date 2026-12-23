//! The rules of the terminal: what a key sends, what a paste sends, where a link is and
//! what a cell on screen looks like.

mod cell;
mod keys;
mod link;
mod paste;

pub use cell::{Cell, CellColor, Cursor, CursorKind, Screenful, Style, TerminalSize, xterm_rgb};
pub use keys::{KeyPress, key_bytes};
pub use link::link_at;
pub use paste::{paste_asks, paste_bytes, pasted_lines};
