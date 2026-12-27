//! Writing the form to disk and to the Credential Manager, and forgetting a server.

use gpui_kit::{Context, Window};
use secrecy::SecretString;
use sluice_core::{Login, Protocol, ServerId, ServerProfile};

use super::{
    Servers,
    advanced::{Reveal, about_advanced},
};
use crate::strings;

impl Servers {
    /// Saves the form. Returns the server, or `None` if the form is not complete; then it
    /// says what is missing.
    pub(super) fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<ServerId> {
        let catalog = self.catalog.read(cx);
        let old = self
            .form
            .editing
            .as_ref()
            .and_then(|id| catalog.server(id))
            .cloned();
        let next = self.next_color(cx);
        let profile = match self.form.draft(cx).profile(old.as_ref(), next) {
            Ok(profile) => profile,
            Err(error) => {
                self.form.error = Some(error);
                if about_advanced(error) {
                    self.advanced.open(Reveal::Error);
                }
                cx.notify();
                return None;
            }
        };
        let id = profile.id.clone();
        self.keep_secret(old.as_ref(), &profile, cx);
        let shown = self.form.shown.clone();
        self.catalog.update(cx, |catalog, cx| match shown {
            Some(shown) => catalog.save_edited(&profile, &shown, cx),
            None => catalog.save_server(&profile, cx),
        });
        self.show(Some(&id), window, cx);
        Some(id)
    }

    /// The color a new server gets if none is chosen, so that neighbours differ.
    pub(super) fn next_color(&self, cx: &gpui_kit::App) -> u8 {
        u8::try_from(self.catalog.read(cx).servers().len() % 4).unwrap_or(0)
    }

    /// Brings the Credential Manager in line with what the form says.
    fn keep_secret(
        &mut self,
        old: Option<&ServerProfile>,
        new: &ServerProfile,
        cx: &mut Context<Self>,
    ) {
        let secrets = &self.services.secrets;
        let typed = self.form.password(cx);
        let other_method = old.is_some_and(|old| {
            std::mem::discriminant(&old.login) != std::mem::discriminant(&new.login)
        });
        let elsewhere =
            new.login == Login::Password && old.is_some_and(|old| goes_elsewhere(old, new));
        let result = if new.login == Login::Password && !typed.is_empty() {
            secrets.set(&new.id, &SecretString::from(typed))
        } else if other_method || elsewhere {
            secrets.delete(&new.id)
        } else {
            self.copy_secret(new, cx);
            return;
        };
        if let Err(error) = result {
            tracing::error!(%error, "saving the secret failed");
            self.catalog
                .update(cx, |catalog, cx| catalog.warn(strings::SECRET_UNSAVED, cx));
        }
    }

    /// Forgets the server in the form, and shows the first of the others.
    pub(super) fn remove(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.form.editing.clone() else {
            return;
        };
        if let Err(error) = self.services.secrets.delete(&id) {
            tracing::error!(%error, "removing the secret failed");
        }
        self.catalog
            .update(cx, |catalog, cx| catalog.remove_server(&id, cx));
        let first = self.catalog.read(cx).servers().first();
        let first = first.map(|server| server.id.clone());
        self.show(first.as_ref(), window, cx);
    }
}

/// Whether the saved password would now go to someone else, or unencrypted. Then it is
/// asked for again.
pub(super) fn goes_elsewhere(old: &ServerProfile, new: &ServerProfile) -> bool {
    !old.host.eq_ignore_ascii_case(&new.host)
        || old.user != new.user
        // The same address by another way may be another machine.
        || old.jump != new.jump
        || (old.protocol != new.protocol && new.protocol == Protocol::Ftp)
}
