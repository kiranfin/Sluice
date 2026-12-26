//! The dialogs that lie over the page, and which of them is on top.

use gpui_kit::{AnyElement, AppContext as _, Context, Entity, IntoElement as _, Window};

use super::Shell;
use crate::{
    model::{Catalog, Edits, Transfers, Versions},
    services::Services,
    views::{
        diff::{DiffView, Opener, RestoreShown},
        editor::{EditorEvent, EditorView},
        files::Command,
        search::{Picked, SearchDialog},
        settings::SettingsDialog,
        versions::{Subject, VersionsEvent, VersionsView},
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

    /// The views of the differences and of the earlier versions, which lead to each other.
    pub(super) fn version_dialogs(
        services: &Services,
        catalog: &Entity<Catalog>,
        transfers: &Entity<Transfers>,
        cx: &mut Context<Self>,
    ) -> (Entity<DiffView>, Entity<VersionsView>) {
        Self::tidy_versions(catalog, cx);
        let data = services.store.folder().to_path_buf();
        let diff = cx.new(|cx| DiffView::new(data.clone(), cx));
        cx.observe(&diff, |_, _, cx| cx.notify()).detach();
        let (catalog, transfers) = (catalog.clone(), transfers.clone());
        let versions = cx.new(|cx| VersionsView::new(catalog, transfers, data, cx));
        cx.observe(&versions, |_, _, cx| cx.notify()).detach();
        cx.subscribe(&versions, |this, _, event, cx| match event {
            VersionsEvent::Differences(found) => {
                this.show_differences(found, Opener::Versions, cx);
            }
        })
        .detach();
        cx.subscribe(&diff, |this, _, _: &RestoreShown, cx| {
            this.versions.update(cx, VersionsView::restore_compared);
        })
        .detach();
        (diff, versions)
    }

    /// Removes what a crash may have left among the earlier versions.
    fn tidy_versions(catalog: &Entity<Catalog>, cx: &mut Context<Self>) {
        let vault = catalog.read(cx).vault();
        cx.background_executor()
            .spawn(async move {
                if let Err(error) = vault.tidy() {
                    tracing::warn!(%error, "the versions were not tidied");
                }
            })
            .detach();
    }

    pub(super) fn show_differences(
        &mut self,
        versions: &Versions,
        opener: Opener,
        cx: &mut Context<Self>,
    ) {
        let versions = versions.clone();
        self.diff
            .update(cx, |diff, cx| diff.show(versions, opener, cx));
        cx.notify();
    }

    pub(super) fn show_versions(&mut self, subject: &Subject, cx: &mut Context<Self>) {
        let subject = subject.clone();
        self.versions
            .update(cx, |versions, cx| versions.show(subject, cx));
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
        // Always there, so that it can give the keyboard back.
        let versions = Some(self.versions.clone().into_any_element());
        // Also once it is closed, so that it is drawn away.
        let diff = Some(self.diff.clone().into_any_element());
        // Questions about the connection lie above everything else.
        let question = tab.files.update(cx, |files, cx| files.dialog(window, cx));
        let keys = Some(tab.keys.clone().into_any_element());
        let prompt = Some(tab.prompt.clone().into_any_element());
        let login = Some(tab.questions.clone().into_any_element());
        let edit = self.edit_dialog(window, cx);
        // Below every question. Always there, so that it can give the keyboard back.
        let editor = Some(self.editor.clone().into_any_element());
        [
            manager,
            settings,
            search,
            editor,
            comparison,
            versions,
            diff,
            question,
            keys,
            prompt,
            login,
            edit,
            self.paste_dialog(cx),
            self.run_dialog(cx),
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
