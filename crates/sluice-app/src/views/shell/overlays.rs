//! The dialogs that lie over the page, and which of them is on top.

use gpui_kit::{AnyElement, AppContext as _, Context, Entity, IntoElement as _, Window};

use super::Shell;
use crate::{
    model::{Catalog, Edits, Transfers, Versions},
    services::Services,
    views::{
        diff::DiffView,
        editor::{EditorEvent, EditorView},
        files::Command,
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

    /// The editor, which takes what it cannot do to the files of the front tab. The window
    /// is also drawn again whenever an edit changes.
    pub(super) fn editor_dialog(
        edits: &Entity<Edits>,
        catalog: &Entity<Catalog>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<EditorView> {
        cx.observe(edits, |_, _, cx| cx.notify()).detach();
        let editor = cx.new(|cx| EditorView::new(edits.clone(), catalog.clone(), cx));
        cx.subscribe_in(&editor, window, |this, _, event, window, cx| match event {
            EditorEvent::Download => {
                let files = this.tabs.front().files.clone();
                files.update(cx, |files, cx| files.run(Command::Download, window, cx));
            }
        })
        .detach();
        editor
    }

    /// The view of the differences.
    pub(super) fn diff_dialog(services: &Services, cx: &mut Context<Self>) -> Entity<DiffView> {
        let data = services.store.folder().to_path_buf();
        let diff = cx.new(|cx| DiffView::new(data, cx));
        cx.observe(&diff, |_, _, cx| cx.notify()).detach();
        diff
    }

    pub(super) fn show_differences(
        &mut self,
        versions: &Versions,
        from_comparison: bool,
        cx: &mut Context<Self>,
    ) {
        let versions = versions.clone();
        self.diff
            .update(cx, |diff, cx| diff.show(versions, from_comparison, cx));
        cx.notify();
    }

    /// The dialogs that lie over the page, the lowest first.
    pub(super) fn over_the_page(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let tab = self.tabs.front();
        let manager = self
            .managing
            .then(|| self.servers.clone().into_any_element());
        let settings = self.settings.read(cx).is_open();
        let settings = settings.then(|| self.settings.clone().into_any_element());
        let search = self.search.read(cx).is_open();
        let search = search.then(|| self.search.clone().into_any_element());
        let comparison = tab
            .files
            .update(cx, |files, cx| files.comparison(window, cx));
        // Also once it is closed, so that it is drawn away.
        let diff = Some(self.diff.clone().into_any_element());
        // Questions about the connection lie above everything else.
        let question = tab.files.update(cx, |files, cx| files.dialog(window, cx));
        let keys = Some(tab.keys.clone().into_any_element());
        let prompt = Some(tab.prompt.clone().into_any_element());
        let edit = self.edit_dialog(window, cx);
        // Below every question. Always there, so that it can give the keyboard back.
        let editor = Some(self.editor.clone().into_any_element());
        [
            manager,
            settings,
            search,
            editor,
            comparison,
            diff,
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
