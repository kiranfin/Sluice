//! The buttons for the user's own color schemes on the look page.

use gpui_kit::{
    AnyElement, Context, IntoElement as _, ParentElement as _, Styled as _, Window, div, px,
};
use sluice_core::Launch;

use super::{SettingsDialog, SettingsPage};
use crate::{
    components::{ActionButton, ButtonKind, form_row},
    model::Catalog,
    strings, theme,
};

impl SettingsDialog {
    pub(super) fn own_schemes(cx: &mut Context<Self>) -> AnyElement {
        let new = ActionButton::new("scheme-new", strings::SCHEME_NEW, ButtonKind::Secondary)
            .on_click(cx.listener(|this, _, window, cx| this.new_scheme(window, cx)));
        let reload = ActionButton::new(
            "scheme-reload",
            strings::SCHEME_RELOAD,
            ButtonKind::Secondary,
        )
        // Opening the page again reads the files.
        .on_click(cx.listener(|this, _, window, cx| this.show(SettingsPage::Look, window, cx)));
        let buttons = div().flex().gap(px(6.)).child(new).child(reload);
        let note = div()
            .text_size(px(12.))
            .text_color(theme::current(cx).colors.muted)
            .child(strings::SCHEME_NOTE);
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(form_row(strings::OWN_SCHEMES, buttons))
            .child(note)
            .into_any_element()
    }

    /// Writes a copy of the chosen scheme and opens it in the editor.
    fn new_scheme(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(path) = self.catalog.update(cx, Catalog::new_scheme) else {
            return;
        };
        let chosen = self.catalog.read(cx).settings().editor.clone();
        let name = path.file_name().and_then(|name| name.to_str());
        let launch = Launch::of(name.unwrap_or_default(), chosen.as_deref());
        if let Err(error) = self.editor.open(&path, &launch) {
            tracing::warn!(%error, "the editor did not start");
            self.catalog.update(cx, |catalog, cx| {
                catalog.warn(strings::SCHEME_NOT_OPENED, cx);
            });
        }
        // The list of schemes has one more now.
        self.show(SettingsPage::Look, window, cx);
    }
}
