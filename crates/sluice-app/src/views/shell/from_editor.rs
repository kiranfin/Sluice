//! What the editor cannot do by itself, done with the files of a tab of its server.

use gpui_kit::{Context, Window};
use sluice_core::{Entry, Links, RemotePath, ServerId};

use super::Shell;
use crate::{model::Phase, model::SavedHere};

impl Shell {
    /// Puts a tab that is connected to `server` in front, the front one if it already is.
    fn turn_to_server(
        &mut self,
        server: &ServerId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<usize> {
        let connected = |index: &usize| {
            let session = self.tabs.list[*index].session.read(cx);
            session.chosen() == Some(server) && matches!(session.phase(), Phase::Connected(_))
        };
        let front = self.tabs.front;
        let mut order = std::iter::once(front).chain(0..self.tabs.list.len());
        let index = order.find(connected)?;
        if index != front {
            self.show_tab(index, window, cx);
        }
        Some(index)
    }

    /// Downloads a file the editor does not take.
    pub(super) fn download_from_editor(
        &mut self,
        server: &ServerId,
        remote: &RemotePath,
        file: &Entry,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(index) = self.turn_to_server(server, window, cx) {
            let files = self.tabs.list[index].files.clone();
            files.update(cx, |files, cx| files.download_file(remote, file, cx));
        }
    }

    /// Sends a file of this PC that was saved to where its linked folder says, as any other
    /// upload: a newer file there is asked about.
    pub(super) fn upload_from_editor(
        &mut self,
        saved: &SavedHere,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let profile = self.catalog.read(cx).server(&saved.server);
        let into = profile
            .and_then(|profile| Links::of(profile).remote_below(&saved.path))
            .and_then(|(remote, _)| remote.parent());
        let Some(into) = into else {
            return;
        };
        if let Some(index) = self.turn_to_server(&saved.server, window, cx) {
            let files = self.tabs.list[index].files.clone();
            let path = saved.path.clone();
            files.update(cx, |files, cx| files.upload_saved(path, into, cx));
        }
    }
}
