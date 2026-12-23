//! The settings dialog and the box that says what Sluice is. Changes apply at once and are
//! saved, so there is nothing to confirm.

mod editor;
mod options;
mod pages;

use gpui_kit::{
    AnyElement, Context, Entity, FocusHandle, IntoElement, ParentElement as _, Render, Styled as _,
    Window, div,
};
use sluice_core::Settings;

use crate::{
    components::{ActionButton, ButtonKind, Dialog},
    model::{Catalog, Transfers},
    strings, theme,
};
pub(crate) use options::{DENSITIES, SCHEMES};
use pages::Choices;

const SETTINGS_WIDTH: f32 = 620.;
const ABOUT_WIDTH: f32 = 340.;

/// A page of the settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SettingsPage {
    Look,
    Layout,
    Editor,
    Keys,
}

/// What the dialog on screen is about.
enum Open {
    Settings {
        page: SettingsPage,
        choices: Box<Choices>,
    },
    About,
}

/// The settings and about dialogs of the window, at most one of them.
pub(crate) struct SettingsDialog {
    catalog: Entity<Catalog>,
    transfers: Entity<Transfers>,
    open: Option<Open>,
    focus: FocusHandle,
    /// Where the keyboard was before.
    back: Option<FocusHandle>,
}

impl SettingsDialog {
    pub(crate) fn new(
        catalog: Entity<Catalog>,
        transfers: Entity<Transfers>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&catalog, |_, _, cx| cx.notify()).detach();
        cx.observe(&transfers, |_, _, cx| cx.notify()).detach();
        Self {
            catalog,
            transfers,
            open: None,
            focus: cx.focus_handle(),
            back: None,
        }
    }

    pub(crate) fn is_open(&self) -> bool {
        self.open.is_some()
    }

    pub(crate) fn show(&mut self, page: SettingsPage, window: &mut Window, cx: &mut Context<Self>) {
        let choices = Box::new(Choices::new(&self.catalog, window, cx));
        self.enter(Open::Settings { page, choices }, window, cx);
    }

    pub(crate) fn about(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.enter(Open::About, window, cx);
    }

    fn enter(&mut self, open: Open, window: &mut Window, cx: &mut Context<Self>) {
        if self.open.is_none() {
            self.back = window.focused(cx);
        }
        self.open = Some(open);
        let focus = self.focus.clone();
        // After this frame, so that a closing menu does not take the keyboard back.
        window.defer(cx, move |window, cx| focus.focus(window, cx));
        cx.notify();
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open = None;
        if let Some(back) = self.back.take() {
            back.focus(window, cx);
        }
        cx.notify();
    }

    fn change(&mut self, change: impl FnOnce(&mut Settings), cx: &mut Context<Self>) {
        self.catalog
            .update(cx, |catalog, cx| catalog.change_settings(change, cx));
    }

    /// A dialog with one button that closes it.
    fn frame(
        &self,
        title: &'static str,
        width: f32,
        button: (&'static str, &'static str, ButtonKind),
        cx: &mut Context<Self>,
    ) -> Dialog {
        let view = cx.entity();
        let (id, label, kind) = button;
        let close = ActionButton::new(id, label, kind)
            .on_click(cx.listener(|this, _, window, cx| this.close(window, cx)));
        Dialog::new(title, &self.focus, move |window, cx| {
            view.update(cx, |this, cx| this.close(window, cx));
        })
        .width(width)
        .buttons([close])
    }

    fn about_dialog(&self, cx: &mut Context<Self>) -> AnyElement {
        let muted = theme::current(cx).colors.muted;
        let button = ("about-ok", strings::OK, ButtonKind::Primary);
        self.frame(strings::ABOUT, ABOUT_WIDTH, button, cx)
            .child(div().child(strings::version(env!("CARGO_PKG_VERSION"))))
            .child(div().text_color(muted).child(strings::ABOUT_TEXT))
            .into_any_element()
    }
}

impl Render for SettingsDialog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dialog = match &self.open {
            None => None,
            Some(Open::About) => Some(self.about_dialog(cx)),
            Some(Open::Settings { page, choices }) => {
                let button = ("settings-close", strings::CLOSE, ButtonKind::Secondary);
                let body = self.pages(*page, choices, cx);
                let dialog = self.frame(strings::SETTINGS, SETTINGS_WIDTH, button, cx);
                Some(dialog.child(body).into_any_element())
            }
        };
        div().absolute().inset_0().children(dialog)
    }
}
