//! The page with all saved servers and the form for a new one.

mod draft;
mod form;
mod form_view;
mod import;
mod list;

use std::collections::HashSet;

use gpui_kit::{
    AnyElement, Context, Entity, EventEmitter, FocusHandle, IntoElement, ParentElement as _,
    Render, Styled as _, Window, div, px,
};
use secrecy::SecretString;
use sluice_core::{ImportedServer, ServerId};

use crate::{model::Catalog, services::Services, strings};
use form::Form;

/// What the page asks of its owner.
pub(crate) enum ServersEvent {
    /// Connect to this server.
    Connect(ServerId),
}

pub(crate) struct Servers {
    services: Services,
    catalog: Entity<Catalog>,
    form: Form,
    /// Holds the keyboard while a dialog is open.
    dialog_focus: FocusHandle,
    /// The server waiting for "remove it" to be confirmed.
    removing: bool,
    /// Everything `FileZilla` knows.
    filezilla: Vec<ImportedServer>,
    filezilla_skipped: usize,
    filezilla_failed: bool,
    /// Ticked entries while the import dialog is open.
    picking: Option<HashSet<ServerId>>,
}

impl EventEmitter<ServersEvent> for Servers {}

impl Servers {
    pub(crate) fn new(
        services: Services,
        catalog: Entity<Catalog>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&catalog, |_, _, cx| cx.notify()).detach();
        let form = Form::new(window, cx);
        let mut this = Self {
            services,
            catalog,
            form,
            dialog_focus: cx.focus_handle(),
            removing: false,
            filezilla: Vec::new(),
            filezilla_skipped: 0,
            filezilla_failed: false,
            picking: None,
        };
        this.read_filezilla(cx);
        this
    }

    /// Saves the form and, for a new server, connects.
    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let old = self
            .form
            .editing
            .as_ref()
            .and_then(|id| self.catalog.read(cx).server(id))
            .cloned();
        let color = u8::try_from(self.catalog.read(cx).servers().len() % 4).unwrap_or(0);
        let profile = match self.form.draft(cx).profile(old.as_ref(), color) {
            Ok(profile) => profile,
            Err(error) => {
                self.form.error = Some(error);
                return cx.notify();
            }
        };
        let id = profile.id.clone();
        self.keep_secret(old.as_ref(), &profile, cx);
        self.catalog
            .update(cx, |catalog, cx| catalog.save_server(profile, cx));
        self.form.reset(window, cx);
        if old.is_none() {
            cx.emit(ServersEvent::Connect(id));
        }
        cx.notify();
    }

    /// Brings the Credential Manager in line with what the form says.
    fn keep_secret(
        &self,
        old: Option<&sluice_core::ServerProfile>,
        new: &sluice_core::ServerProfile,
        cx: &mut Context<Self>,
    ) {
        let secrets = &self.services.secrets;
        let typed = self.form.password(cx);
        let other_method = old.is_some_and(|old| {
            std::mem::discriminant(&old.login) != std::mem::discriminant(&new.login)
        });
        let result = if new.login == sluice_core::Login::Password && !typed.is_empty() {
            secrets.set(&new.id, &SecretString::from(typed))
        } else if other_method {
            secrets.delete(&new.id)
        } else {
            return;
        };
        if let Err(error) = result {
            tracing::error!(%error, "saving the secret failed");
            self.catalog
                .update(cx, |catalog, cx| catalog.warn(strings::SECRET_UNSAVED, cx));
        }
    }

    fn edit(&mut self, id: &ServerId, window: &mut Window, cx: &mut Context<Self>) {
        let Some(server) = self.catalog.read(cx).server(id).cloned() else {
            return;
        };
        let saved = matches!(self.services.secrets.get(id), Ok(Some(_)));
        self.form.load(&server, saved, window, cx);
        cx.notify();
    }

    fn remove(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.removing = false;
        let Some(id) = self.form.editing.clone() else {
            return;
        };
        if let Err(error) = self.services.secrets.delete(&id) {
            tracing::error!(%error, "removing the secret failed");
        }
        self.catalog
            .update(cx, |catalog, cx| catalog.remove_server(&id, cx));
        self.form.reset(window, cx);
        cx.notify();
    }
}

impl Servers {
    /// The open question, which the window draws above everything.
    pub(crate) fn dialog(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        self.import_dialog(cx).or_else(|| self.remove_dialog(cx))
    }
}

impl Render for Servers {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .gap(px(14.))
            .child(div().flex_1().min_w_0().child(self.list(cx)))
            .child(div().w(px(350.)).flex_shrink_0().child(self.form(cx)))
    }
}
