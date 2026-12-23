//! The dialogs that lie over the page, and which of them is on top.

use gpui_kit::{AnyElement, AppContext as _, Context, Entity, IntoElement as _, Window};

use super::{Page, Shell};
use crate::{
    model::{Catalog, Transfers},
    services::Services,
    views::{
        search::{Picked, SearchDialog},
        settings::SettingsDialog,
    },
};

impl Shell {
    /// The settings and the search, which the window draws and listens to.
    pub(super) fn dialogs(
        services: &Services,
        catalog: &Entity<Catalog>,
        transfers: &Entity<Transfers>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Entity<SettingsDialog>, Entity<SearchDialog>) {
        let settings = cx.new(|cx| {
            let editor = services.editor.clone();
            SettingsDialog::new(catalog.clone(), transfers.clone(), editor, cx)
        });
        cx.observe(&settings, |_, _, cx| cx.notify()).detach();
        let search = cx.new(|cx| SearchDialog::new(window, cx));
        cx.observe(&search, |_, _, cx| cx.notify()).detach();
        cx.subscribe_in(&search, window, |this, _, picked: &Picked, window, cx| {
            this.found(&picked.0, window, cx);
        })
        .detach();
        (settings, search)
    }

    /// The dialogs that lie over the page, the lowest first.
    pub(super) fn over_the_page(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let on_files = self.page == Page::Files;
        let tab = self.tabs.front();
        let manager = self
            .managing
            .then(|| self.servers.clone().into_any_element());
        let settings = self.settings.read(cx).is_open();
        let settings = settings.then(|| self.settings.clone().into_any_element());
        let search = self.search.read(cx).is_open();
        let search = search.then(|| self.search.clone().into_any_element());
        // Questions about the connection lie above everything else.
        let question = on_files
            .then(|| tab.files.update(cx, |files, cx| files.dialog(window, cx)))
            .flatten();
        let keys = on_files.then(|| tab.keys.clone().into_any_element());
        let prompt = on_files.then(|| tab.prompt.clone().into_any_element());
        let edit = self.edit_dialog(window, cx);
        [
            manager,
            settings,
            search,
            question,
            keys,
            prompt,
            edit,
            self.paste_dialog(cx),
            self.closing_dialog(cx),
        ]
        .into_iter()
        .flatten()
        .collect()
    }

    /// The question before something is pasted into the shell of the front tab.
    fn paste_dialog(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let terminal = self.tabs.front().terminal.clone();
        self.terminal_shown(cx)
            .then(|| terminal.update(cx, |terminal, cx| terminal.dialog(cx)))
            .flatten()
    }
}
