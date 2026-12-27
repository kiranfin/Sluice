//! The dialog that manages the saved servers: the list on the left, one server's form on the
//! right. Nothing is saved without the user saying so.

mod actions;
mod advanced;
mod after;
mod agent;
mod ask;
mod commands;
mod draft;
mod duplicate;
mod folders;
mod form;
mod form_view;
mod group;
mod import;
mod jump;
mod list;
mod look;
mod store;

use gpui_kit::{
    Context, Entity, EventEmitter, FocusHandle, Focusable as _, InteractiveElement as _,
    IntoElement, ParentElement as _, Render, Styled as _, Window, div, px,
};
use sluice_core::ServerId;

use crate::{
    components::{Dialog, OpenMenu},
    model::Catalog,
    services::Services,
    strings, theme,
};
use advanced::{Advanced, Reveal};
use ask::{Ask, Next};
use form::Form;
use import::Found;

/// Width of the dialog.
const WIDTH: f32 = 840.;
/// Height of the list and the form, so that the dialog does not jump between servers.
const HEIGHT: f32 = 580.;

/// What the dialog asks of its owner.
pub(crate) enum ServersEvent {
    /// Close the dialog and connect to this server.
    Connect(ServerId),
    /// Close the dialog.
    Close,
}

pub(crate) struct Servers {
    services: Services,
    catalog: Entity<Catalog>,
    form: Form,
    /// The part of the form that is folded away until it is asked for.
    advanced: Advanced,
    /// Holds the keyboard while the dialog is open.
    focus: FocusHandle,
    /// The open list of known groups.
    group_menu: Option<OpenMenu>,
    /// Holds the keyboard while a question is on top of it.
    ask_focus: FocusHandle,
    ask: Option<Ask>,
    /// What could be taken over from other programs.
    found: Found,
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
        Self {
            services,
            catalog,
            form,
            advanced: Advanced::default(),
            focus: cx.focus_handle(),
            group_menu: None,
            ask_focus: cx.focus_handle(),
            ask: None,
            found: Found::default(),
        }
    }

    /// Prepares the dialog: the form shows `server`, or is empty for a new one.
    pub(crate) fn open(
        &mut self,
        server: Option<&ServerId>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.ask = None;
        self.group_menu = None;
        self.found.picking = None;
        self.found.wanted = false;
        self.advanced = Advanced::default();
        self.read_sources(window, cx);
        self.show(server, window, cx);
        // The keyboard starts in the first field of the form.
        let focus = self.form.name.focus_handle(cx);
        // After this frame, so that a closing menu does not take the keyboard back.
        window.defer(cx, move |window, cx| focus.focus(window, cx));
    }

    /// Prepares the dialog on `server` with its pairs and bookmarks in reach.
    pub(crate) fn open_at_folders(
        &mut self,
        server: &ServerId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open(Some(server), window, cx);
        self.advanced.open(Reveal::Heading);
    }

    /// Prepares the dialog with a duplicate of the server `id` in the form.
    pub(crate) fn open_copy(&mut self, id: &ServerId, window: &mut Window, cx: &mut Context<Self>) {
        self.open(Some(id), window, cx);
        self.show_copy(id, window, cx);
    }

    /// Prepares the dialog with the import on top, once its sources are read.
    pub(crate) fn open_with_import(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open(None, window, cx);
        self.found.wanted = true;
    }

    /// The language changed: the lists to choose from are made with their texts.
    pub(crate) fn say_anew(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.form.say_anew(window, cx);
        self.refresh_jump_choice(window, cx);
        self.refresh_after_choice(window, cx);
        self.renew_agent_keys(window, cx);
    }

    /// Puts a saved server into the form, or empties it.
    fn show(&mut self, id: Option<&ServerId>, window: &mut Window, cx: &mut Context<Self>) {
        let server = id.and_then(|id| self.catalog.read(cx).server(id)).cloned();
        match server {
            Some(server) => {
                let saved = matches!(self.services.secrets.get(&server.id), Ok(Some(_)));
                self.form.load(&server, saved, window, cx);
            }
            None => self.form.reset(window, cx),
        }
        self.refresh_jump_choice(window, cx);
        self.point_out_missing_jump(cx);
        self.refresh_agent_keys(window, cx);
        cx.notify();
    }

    /// Leaves the current form for `next`, asking first if something would be lost.
    fn go(&mut self, next: Next, window: &mut Window, cx: &mut Context<Self>) {
        let stays = matches!(&next, Next::Show(id) if id.is_some() && *id == self.form.editing);
        if stays {
            return;
        }
        if self.form.dirty(cx) {
            self.put_question(Ask::Unsaved(next), window, cx);
        } else {
            self.proceed(next, window, cx);
        }
    }

    fn proceed(&mut self, next: Next, window: &mut Window, cx: &mut Context<Self>) {
        match next {
            Next::Show(id) => self.show(id.as_ref(), window, cx),
            Next::Copy(id) => self.show_copy(&id, window, cx),
            Next::Close => cx.emit(ServersEvent::Close),
        }
    }

    /// Saves what is not saved yet and connects to the server in the form.
    fn connect(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let unchanged = !self.form.dirty(cx);
        let saved = self.form.editing.clone().filter(|_| unchanged);
        if let Some(id) = saved.or_else(|| self.save(window, cx)) {
            cx.emit(ServersEvent::Connect(id));
        }
    }
}

impl Render for Servers {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = theme::current(cx).colors.clone();
        let problem = self.catalog.read(cx).problem().cloned();
        let columns = div()
            .h(px(HEIGHT))
            .min_h_0()
            .flex()
            .gap(px(16.))
            .child(self.list(cx))
            .child(self.form_view(cx));
        let view = cx.entity();
        let close = move |window: &mut Window, cx: &mut gpui_kit::App| {
            view.update(cx, |this, cx| this.go(Next::Close, window, cx));
        };
        let mut dialog = Dialog::new(strings::MANAGE_TITLE, &self.focus, close).width(WIDTH);
        if let Some(problem) = problem {
            dialog = dialog.child(div().text_color(colors.bad).child(problem));
        }
        div()
            .id("manage")
            .absolute()
            .inset_0()
            .child(dialog.child(columns).buttons(self.footer(cx)))
            .children(self.question(cx))
            // Beside the dialog, so that Escape only closes the menu.
            .children(self.group_menu.as_ref().map(OpenMenu::element))
    }
}
