//! Core of Sluice: models and rules without any user interface or network code.

mod appearance;
mod file_kind;

pub use appearance::{Accent, Appearance, ColorScheme, Density, Typeface};
pub use file_kind::FileKind;
