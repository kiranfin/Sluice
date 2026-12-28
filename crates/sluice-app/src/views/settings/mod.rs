//! The settings dialog and the box that says what Sluice is. Changes apply at once and are
//! saved, so there is nothing to confirm.

mod accent;
mod editor;
mod keys;
mod options;
mod pages;
mod schemes;
mod updates;
mod versions;

use std::sync::Arc;

use gpui_kit::{
    AnyElement, Context, Entity, EventEmitter, FocusHandle, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, Styled as _, Window, base::TestSupportExt as _, div, px,
};
use sluice_core::{PROJECT_PAGE, Settings};

use crate::{
    components::{ActionButton, ButtonKind, Dialog, Link, logo, said},
    model::{Catalog, Transfers, Updates},
    services::Editor,
    strings, theme,
};
use keys::Listening;
pub(crate) use options::{DENSITIES, schemes};
use pages::Choices;

const SETTINGS_WIDTH: f32 = 780.;
const ABOUT_WIDTH: f32 = 340.;
const ABOUT_LOGO: f32 = 48.;

/// A page of the settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SettingsPage {
    Look,
    Layout,
    Editor,
    Versions,
    Keys,
    Updates,
}

/// What the dialog on screen is about.
enum Open {
    Settings {
        page: SettingsPage,
        choices: Box<Choices>,
    },
    About,
}

/// What the dialogs ask the window for.
pub(crate) enum SettingsEvent {
    /// Show what changed in every version.
    Changelog,
}

impl EventEmitter<SettingsEvent> for SettingsDialog {}

/// The settings and about dialogs of the window, at most one of them.
pub(crate) struct SettingsDialog {
    catalog: Entity<Catalog>,
    transfers: Entity<Transfers>,
    updates: Entity<Updates>,
    /// Opens a new color scheme.
    editor: Arc<dyn Editor>,
    open: Option<Open>,
    focus: FocusHandle,
    /// Where the keyboard was before.
    back: Option<FocusHandle>,
    /// The page of the shortcuts waiting for keys.
    listening: Listening,
    /// The page of the earlier versions.
    kept: versions::Kept,
}

impl SettingsDialog {
    pub(crate) fn new(
        catalog: Entity<Catalog>,
        transfers: Entity<Transfers>,
        updates: Entity<Updates>,
        editor: Arc<dyn Editor>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&catalog, |_, _, cx| cx.notify()).detach();
        cx.observe(&transfers, |_, _, cx| cx.notify()).detach();
        cx.observe(&updates, |_, _, cx| cx.notify()).detach();
        Self {
            catalog,
            transfers,
            updates,
            editor,
            open: None,
            focus: cx.focus_handle(),
            back: None,
            listening: Listening::default(),
            kept: versions::Kept::default(),
        }
    }

    pub(crate) fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// Whether the next key is chosen as a shortcut and means nothing else.
    pub(crate) fn is_capturing(&self) -> bool {
        self.listening.to.is_some()
    }

    pub(crate) fn show(&mut self, page: SettingsPage, window: &mut Window, cx: &mut Context<Self>) {
        // A scheme may have been added or changed since the last time.
        self.catalog.update(cx, Catalog::reload_schemes);
        let choices = Box::new(Choices::new(&self.catalog, window, cx));
        self.kept = versions::Kept::default();
        self.count_versions(cx);
        self.enter(Open::Settings { page, choices }, window, cx);
    }

    /// The language changed: the lists to choose from are made with their texts.
    pub(crate) fn say_anew(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(Open::Settings { choices, .. }) = &mut self.open {
            **choices = Choices::new(&self.catalog, window, cx);
            // The list that had the keyboard is gone.
            self.take_keyboard(window, cx);
        }
    }

    pub(crate) fn about(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.enter(Open::About, window, cx);
    }

    fn enter(&mut self, open: Open, window: &mut Window, cx: &mut Context<Self>) {
        if self.open.is_none() {
            self.back = window.focused(cx);
        }
        self.open = Some(open);
        self.listening = Listening::default();
        self.take_keyboard(window, cx);
        cx.notify();
    }

    /// Puts the keyboard on the dialog, whose last holder may be gone.
    fn take_keyboard(&self, window: &mut Window, cx: &mut Context<Self>) {
        let focus = self.focus.clone();
        // After this frame, so that a closing menu does not take the keyboard back.
        window.defer(cx, move |window, cx| focus.focus(window, cx));
    }

    /// Escape and the cross: first give up waiting for keys, then close.
    fn cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_capturing() {
            self.listening = Listening::default();
            cx.notify();
        } else {
            self.close(window, cx);
        }
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open = None;
        self.listening = Listening::default();
        if let Some(back) = self.back.take() {
            back.focus(window, cx);
        }
        cx.notify();
    }

    fn change(&mut self, change: impl Fn(&mut Settings), cx: &mut Context<Self>) {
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
            view.update(cx, |this, cx| this.cancel(window, cx));
        })
        .width(width)
        .buttons([close])
    }

    fn about_dialog(&self, cx: &mut Context<Self>) -> AnyElement {
        let muted = theme::current(cx).colors.muted;
        let button = ("about-ok", strings::OK.get(), ButtonKind::Primary);
        self.frame(strings::ABOUT.get(), ABOUT_WIDTH, button, cx)
            .child(logo(ABOUT_LOGO, cx).id("about-logo").test_support())
            .child(said(strings::version(env!("CARGO_PKG_VERSION"))))
            .child(said(strings::ABOUT_TEXT).text_color(muted))
            .child(said(strings::DEVELOPED_BY).text_color(muted))
            .child(Self::about_links(cx))
            .into_any_element()
    }

    fn about_links(cx: &mut Context<Self>) -> AnyElement {
        let page = Link::new("about-github", "github.com/kiranfin/Sluice", |_, _, cx| {
            cx.open_url(PROJECT_PAGE);
        });
        let changelog = Link::new(
            "about-changelog",
            strings::CHANGELOG,
            cx.listener(|this, _, window, cx| {
                this.close(window, cx);
                cx.emit(SettingsEvent::Changelog);
            }),
        );
        div()
            .flex()
            .items_center()
            .gap(px(16.))
            .child(page)
            .child(changelog)
            .into_any_element()
    }
}

impl Render for SettingsDialog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dialog = match &self.open {
            None => None,
            Some(Open::About) => Some(self.about_dialog(cx)),
            Some(Open::Settings { .. }) if self.kept.asking => Some(self.delete_question(cx)),
            Some(Open::Settings { page, choices }) => {
                let button = (
                    "settings-close",
                    strings::CLOSE.get(),
                    ButtonKind::Secondary,
                );
                let body = self.pages(*page, choices, cx);
                let dialog = self.frame(strings::SETTINGS.get(), SETTINGS_WIDTH, button, cx);
                Some(dialog.child(body).into_any_element())
            }
        };
        div()
            .absolute()
            .inset_0()
            // A click anywhere ends the waiting for keys; one on keys starts it again.
            .capture_any_mouse_down(cx.listener(|this, _, _, cx| {
                if this.is_capturing() {
                    this.listening = Listening::default();
                    cx.notify();
                }
            }))
            .children(dialog)
    }
}
