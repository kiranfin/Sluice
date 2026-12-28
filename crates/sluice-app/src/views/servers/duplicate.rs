//! A new server made from a saved one. It only exists in the form until it is saved.

use gpui_kit::{Context, Window};
use sluice_core::{ServerId, ServerProfile};

use super::{Servers, store::goes_elsewhere};
use crate::strings;

impl Servers {
    /// Puts a duplicate of the server `id` into the form.
    pub(super) fn show_copy(&mut self, id: &ServerId, window: &mut Window, cx: &mut Context<Self>) {
        let Some(original) = self.catalog.read(cx).server(id).cloned() else {
            return;
        };
        let saved = matches!(self.services.secrets.get(id), Ok(Some(_)));
        self.form.load_copy(original, saved, window, cx);
        self.refresh_jump_choice(window, cx);
        self.point_out_missing_jump(cx);
        self.refresh_agent_keys(window, cx);
        cx.notify();
    }

    /// Gives the saved duplicate the password or passphrase of its original, if it still
    /// opens the same account in the same way.
    pub(super) fn copy_secret(&mut self, new: &ServerProfile, cx: &mut Context<Self>) {
        let Some(original) = &self.form.copy_of else {
            return;
        };
        if !same_secret(original, new) {
            return;
        }
        let secrets = &self.services.secrets;
        let copied = secrets.get(&original.id).and_then(|secret| match secret {
            Some(secret) => secrets.set(&new.id, &secret),
            None => Ok(()),
        });
        if let Err(error) = copied {
            tracing::error!(%error, "copying the secret failed");
            self.catalog
                .update(cx, |catalog, cx| catalog.warn(strings::SECRET_UNSAVED, cx));
        }
    }
}

/// Whether what is saved for `old` is also meant for `new`.
fn same_secret(old: &ServerProfile, new: &ServerProfile) -> bool {
    std::mem::discriminant(&old.login) == std::mem::discriminant(&new.login)
        && old.protocol == new.protocol
        && !goes_elsewhere(old, new)
}
