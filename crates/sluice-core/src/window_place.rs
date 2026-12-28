//! Where the main window was, so that it comes back there.

use serde::{Deserialize, Serialize};

/// The main window as it was left, in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowPlace {
    /// Left edge while not maximized.
    pub x: i16,
    /// Top edge while not maximized.
    pub y: i16,
    /// Width while not maximized.
    pub width: u16,
    /// Height while not maximized.
    pub height: u16,
    /// Whether it filled the screen.
    pub maximized: bool,
}
