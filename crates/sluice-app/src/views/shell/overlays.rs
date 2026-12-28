//! The dialogs that lie over the page, and which of them is on top.

use gpui_kit::{AnyElement, AppContext as _, Context, Entity, IntoElement as _, Window};

use super::Shell;
use crate::{
    model::{Catalog, Edits, Logs, SavedHere, Saves, Transfers, Updates, Versions},
    services::Services,
    views::{
        changelog::Changelog,
        diff::{DiffView, Opener, RestoreShown},
        editor::{EditorEvent, EditorView},
        overview::{ChangeKeys, Overview},
        search::{Picked, SearchDialog},
        settings::{SettingsDialog, SettingsEvent, SettingsPage},
        sudo::{SudoDialog, TerminalWanted},
        versions::{Subject, VersionsEvent, VersionsView},
    },
};

impl Shell {
    /// The settings, the search and the overview, which the window draws and listens to.
    pub(super) fn dialogs(
        services: &Services,
        catalog: &Entity<Catalog>,
        transfers: &Entity<Transfers>,
        updates: &Entity<Updates>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (
        Entity<SettingsDialog>,
        Entity<SearchDialog>,
        Entity<Overview>,
    ) {
        let settings = cx.new(|cx| {
            let editor = services.editor.clone();
            let updates = updates.clone();
            SettingsDialog::new(catalog.clone(), transfers.clone(), updates, editor, cx)
        });
        cx.observe(&settings, |_, _, cx| cx.notify()).detach();
        Self::follow_settings_dialog(&settings, window, cx);
        let search = cx.new(|cx| SearchDialog::new(window, cx));
        cx.observe(&search, |_, _, cx| cx.notify()).detach();
        cx.subscribe_in(&search, window, |this, _, picked: &Picked, window, cx| {
            this.found(&picked.0, window, cx);
        })
        .detach();
        (settings, search, Self::overview(window, cx))
    }

    /// What changed in every version.
    pub(super) fn changelog_dialog(cx: &mut Context<Self>) -> Entity<Changelog> {
        let changelog = cx.new(Changelog::new);
        cx.observe(&changelog, |_, _, cx| cx.notify()).detach();
        changelog
    }

    /// What the settings and the about dialog lead to.
    fn follow_settings_dialog(
        settings: &Entity<SettingsDialog>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        cx.subscribe_in(settings, window, |this, _, event, window, cx| match event {
            SettingsEvent::Changelog => this.show_changelog(window, cx),
        })
        .detach();
    }

    pub(super) fn show_changelog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.changelog
            .update(cx, |changelog, cx| changelog.show(window, cx));
    }

    /// The overview of the keys, which leads to their page of the settings.
    fn overview(window: &mut Window, cx: &mut Context<Self>) -> Entity<Overview> {
        let overview = cx.new(|cx| Overview::new(window, cx));
        cx.observe(&overview, |_, _, cx| cx.notify()).detach();
        cx.subscribe_in(&overview, window, |this, _, _: &ChangeKeys, window, cx| {
            this.settings.update(cx, |settings, cx| {
                settings.show(SettingsPage::Keys, window, cx);
            });
        })
        .detach();
        overview
    }

    /// The editor and what `sudo` asks for, which lies above it.
    pub(super) fn editor_dialogs(
        edits: &Entity<Edits>,
        catalog: &Entity<Catalog>,
        saves: &Entity<Saves>,
        logs: &Entity<Logs>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Entity<EditorView>, Entity<SudoDialog>) {
        let editor = Self::editor_dialog(edits, catalog, saves, window, cx);
        (editor, Self::sudo_dialog(catalog, edits, logs, window, cx))
    }

    /// The editor, which takes what it cannot do to the files of the front tab. The window
    /// is also drawn again whenever an edit changes.
    fn editor_dialog(
        edits: &Entity<Edits>,
        catalog: &Entity<Catalog>,
        saves: &Entity<Saves>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<EditorView> {
        cx.observe(edits, |_, _, cx| cx.notify()).detach();
        cx.subscribe_in(edits, window, |this, _, saved: &SavedHere, window, cx| {
            this.upload_from_editor(saved, window, cx);
        })
        .detach();
        let editor =
            cx.new(|cx| EditorView::new(edits.clone(), catalog.clone(), saves.clone(), cx));
        cx.subscribe_in(&editor, window, |this, _, event, window, cx| match event {
            EditorEvent::Download {
                server,
                remote,
                file,
            } => this.download_from_editor(server, remote, file, window, cx),
            EditorEvent::Differences(versions) => {
                this.show_differences(versions, Opener::Files, cx);
            }
        })
        .detach();
        editor
    }

    /// What `sudo` asks for, above the editor and the log that need it.
    fn sudo_dialog(
        catalog: &Entity<Catalog>,
        edits: &Entity<Edits>,
        logs: &Entity<Logs>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<SudoDialog> {
        let (catalog, edits, logs) = (catalog.clone(), edits.clone(), logs.clone());
        let sudo = cx.new(|cx| SudoDialog::new(catalog, edits, logs, window, cx));
        cx.observe(&sudo, |_, _, cx| cx.notify()).detach();
        cx.subscribe_in(
            &sudo,
            window,
            |this, _, wanted: &TerminalWanted, window, cx| {
                // The terminal belongs to the tab in front.
                let front = this.tabs.front().session.read(cx).chosen();
                if front == Some(&wanted.server) {
                    this.terminal_here(wanted.folder.clone(), window, cx);
                }
            },
        )
        .detach();
        sudo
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
        // Drawn above the views, below every question.
        let update = self.update_dialog(window, cx);
        let tab = self.tabs.front();
        let manager = self
            .managing
            .then(|| self.servers.clone().into_any_element());
        let settings = self.settings.read(cx).is_open();
        let settings = settings.then(|| self.settings.clone().into_any_element());
        let search = self.search.read(cx).is_open();
        let search = search.then(|| self.search.clone().into_any_element());
        let overview = self.overview.read(cx).is_open();
        let overview = overview.then(|| self.overview.clone().into_any_element());
        let changelog = self.changelog.read(cx).is_open();
        let changelog = changelog.then(|| self.changelog.clone().into_any_element());
        let comparison = tab
            .files
            .update(cx, |files, cx| files.comparison(window, cx));
        // Below the editor, which opens what it finds.
        let server_search = tab
            .files
            .update(cx, |files, cx| files.server_search(window, cx));
        let preview = tab.files.update(cx, |files, cx| files.preview(window, cx));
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
        // Always there, so that it can give the keyboard back.
        let sudo = Some(self.sudo.clone().into_any_element());
        // Below every question. Always there, so that it can give the keyboard back.
        let editor = Some(self.editor.clone().into_any_element());
        [
            manager,
            settings,
            search,
            overview,
            changelog,
            server_search,
            preview,
            editor,
            comparison,
            versions,
            diff,
            update,
            question,
            keys,
            prompt,
            login,
            edit,
            sudo,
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
