//! What the queue says about the uploads of one server, for the command that follows them.

use gpui_kit::EventEmitter;
use sluice_core::{ServerId, Uploads};

use super::{Outcome, Transfers};

/// An upload to this server has ended, whatever came of it.
pub struct UploadEnded(pub ServerId);

impl EventEmitter<UploadEnded> for Transfers {}

impl Transfers {
    /// How many uploads of `server` are under way, and how many in the list did not arrive.
    #[must_use]
    pub fn uploads_of(&self, server: &ServerId) -> Uploads {
        let mut uploads = Uploads::default();
        let of_server = self.items.iter().filter(|item| item.server == *server);
        for item in of_server.filter(|item| item.is_upload()) {
            match item.outcome {
                None => uploads.under_way += 1,
                Some(Outcome::Done) => {}
                Some(_) => uploads.missing += 1,
            }
        }
        uploads
    }
}
