//! What a live server adds: a question before many files go there, and the mark on the
//! questions before something is deleted there.

use gpui_kit::Context;
use sluice_remote::{Folder, Plan};

use super::{Files, wording::Wording, wording::shortened};
use crate::{components::ButtonKind, strings};

impl Files {
    /// Whether sending all of this to the server needs a yes first.
    pub(in crate::views::files) fn asks_live(&self, plan: &Plan, cx: &Context<Self>) -> bool {
        let server = self.session.read(cx).server(cx);
        let changes = !(plan.files.is_empty() && plan.folders.is_empty());
        changes && server.is_some_and(|server| server.production)
    }
}

/// The question before an upload to a live server, which also covers the files that are newer
/// there. Those come first, so that none of them is only counted.
pub(super) fn upload_wording(plan: &Plan, server: &str, compared: bool, kept: bool) -> Wording {
    let mut files: Vec<_> = plan.files.iter().collect();
    files.sort_by_key(|file| file.replaces_newer.is_none());
    let mut names: Vec<String> = files.iter().map(|file| file.name.clone()).collect();
    let only_folders = names.is_empty();
    if only_folders {
        let folders = plan.folders.iter().filter_map(|folder| match folder {
            Folder::Server(path) => Some(path.name().to_owned()),
            Folder::Local(_) => None,
        });
        names = folders.collect();
    }
    let title = strings::live_upload_title(&names, only_folders);
    let newer = plan.newer_sizes().count();
    // The newer ones stand at the front.
    for name in names.iter_mut().take(newer) {
        *name = strings::newer_there(name);
    }
    let confirm = if newer > 0 {
        strings::OVERWRITE_AND_UPLOAD
    } else {
        strings::UPLOAD
    };
    Wording {
        direct: Vec::new(),
        title: title.into(),
        body: strings::live_upload_body(server, compared, newer, kept).into(),
        names: shortened(&names),
        field: None,
        confirm: (confirm.get(), ButtonKind::Danger),
        cancel: true,
        live: true,
    }
}

/// Gives the question before deleting on a live server its mark.
pub(super) fn mark_deleting(wording: &mut Wording, server: &str) {
    wording.live = true;
    wording.body = format!("{} {}", strings::live_body(server), wording.body).into();
}
