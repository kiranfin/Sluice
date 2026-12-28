//! The order in which Tab goes through the window: the sidebar, this PC, the server and
//! the lower area. Each of them is one stop. Everything else comes after them.

use gpui_kit::{App, FocusHandle};

/// The list of the servers.
pub(crate) const SIDEBAR: isize = -40;
/// The files of this PC.
pub(crate) const THIS_PC: isize = -30;
/// The files of the server.
pub(crate) const SERVER: isize = -20;
/// The transfers, the terminal and whatever else is below the files.
pub(crate) const LOWER: isize = -10;

/// The focus of one of these areas, which Tab stops at.
pub(crate) fn stop(place: isize, cx: &mut App) -> FocusHandle {
    cx.focus_handle().tab_stop(true).tab_index(place)
}
