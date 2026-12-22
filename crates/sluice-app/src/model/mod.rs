//! State of the app, without any layout.

mod catalog;
mod column;
mod session;

pub use catalog::Catalog;
pub use column::{Column, Listing, Place, Source};
pub use session::{Phase, SecretKind, SecretRequest, Session};

/// The current time in seconds since 1970.
pub(crate) fn now() -> i64 {
    jiff::Timestamp::now().as_second()
}
