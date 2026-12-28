//! The earlier versions of one server file: compare them and bring one back.

mod list;
mod restore;

use std::{path::PathBuf, sync::Arc};

use gpui_kit::{
    AnyElement, App, Context, Entity, EventEmitter, FocusHandle, IntoElement, ParentElement as _,
    Render, SharedString, Styled as _, Window, div,
};
use sluice_core::{KeptVersion, RemotePath, ServerId, Stamp};
use sluice_remote::RemoteFs;

use self::restore::Restore;
use crate::{
    components::{ActionButton, ButtonKind, Dialog, said},
    model::{Catalog, Origin, Transfers, Version, Versions},
    strings, theme,
};

const WIDTH: f32 = 640.;

/// The server file whose versions are asked for.
#[derive(Clone)]
pub(crate) struct Subject {
    pub(crate) server: ServerId,
    pub(crate) server_name: SharedString,
    pub(crate) files: Arc<dyn RemoteFs>,
    pub(crate) path: RemotePath,
    /// The file as the list showed it.
    pub(crate) current: Stamp,
}

/// What the view asks of the window.
pub(crate) enum VersionsEvent {
    /// Show a version beside the file on the server.
    Differences(Box<Versions>),
}

/// What is on screen.
struct Open {
    subject: Subject,
    /// `None` if the list cannot be read.
    list: Option<Vec<KeptVersion>>,
    /// What became of a restore, and whether that is good news.
    said: Option<(SharedString, bool)>,
    /// The version to restore once the user has said that the current file may go.
    asking: Option<String>,
    /// The version whose differences are on screen.
    compared: Option<String>,
}

/// The dialog of the earlier versions. The window keeps one, which also follows the
/// restores that are still under way when it is closed.
pub(crate) struct VersionsView {
    catalog: Entity<Catalog>,
    transfers: Entity<Transfers>,
    data: PathBuf,
    open: Option<Open>,
    restores: Vec<Restore>,
    focus: FocusHandle,
    /// Where the keyboard goes back to.
    back: Option<FocusHandle>,
    /// Takes the keyboard with the next frame.
    opening: bool,
}

impl EventEmitter<VersionsEvent> for VersionsView {}

impl VersionsView {
    /// `data` is the folder copies for restoring are made in.
    pub(crate) fn new(
        catalog: Entity<Catalog>,
        transfers: Entity<Transfers>,
        data: PathBuf,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&transfers, |this, _, cx| this.follow_restores(cx))
            .detach();
        Self {
            catalog,
            transfers,
            data,
            open: None,
            restores: Vec::new(),
            focus: cx.focus_handle(),
            back: None,
            opening: false,
        }
    }

    pub(crate) fn is_open(&self) -> bool {
        self.open.is_some()
    }

    pub(crate) fn show(&mut self, subject: Subject, cx: &mut Context<Self>) {
        let list = self.read(&subject, cx);
        self.open = Some(Open {
            subject,
            list,
            said: None,
            asking: None,
            compared: None,
        });
        self.opening = true;
        cx.notify();
    }

    /// The versions of the file, the newest first.
    fn read(&self, subject: &Subject, cx: &App) -> Option<Vec<KeptVersion>> {
        match self.catalog.read(cx).vault().list() {
            Ok(list) => {
                let of_file = list.of(&subject.server, subject.path.as_str());
                Some(of_file.cloned().collect())
            }
            Err(error) => {
                tracing::error!(%error, "the versions cannot be read");
                None
            }
        }
    }

    fn version(&self, file: &str) -> Option<(&Subject, &KeptVersion)> {
        let open = self.open.as_ref()?;
        let version = open.list.as_ref()?.iter().find(|one| one.file == file)?;
        Some((&open.subject, version))
    }

    /// Shows a version beside the file as it is on the server.
    fn compare(&mut self, file: &str, cx: &mut Context<Self>) {
        let Some((subject, version)) = self.version(file) else {
            return;
        };
        let Some(folder) = subject.path.parent() else {
            return;
        };
        let old = Version {
            title: strings::EARLIER_VERSION.into(),
            stamp: Some(Stamp {
                size: version.size,
                modified: version.modified,
            }),
            source: Origin::Local(self.catalog.read(cx).vault().content(version)),
        };
        let new = Version {
            title: strings::server_now(&subject.server_name).into(),
            stamp: Some(subject.current),
            source: Origin::Server(subject.files.clone(), subject.path.clone()),
        };
        let versions = Versions {
            name: subject.path.name().to_owned(),
            place: folder.as_str().to_owned().into(),
            old,
            new,
        };
        if let Some(open) = &mut self.open {
            open.compared = Some(file.to_owned());
        }
        cx.emit(VersionsEvent::Differences(Box::new(versions)));
    }

    /// Restores the version whose differences were just on screen.
    pub(crate) fn restore_compared(&mut self, cx: &mut Context<Self>) {
        if let Some(file) = self.open.as_mut().and_then(|open| open.compared.take()) {
            self.restore(&file, cx);
        }
    }

    /// Escape, the cross and the second button: first leave the question, then close.
    fn cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(open) = &mut self.open
            && open.asking.take().is_some()
        {
            // The button that had the keyboard goes away with the question.
            self.opening = true;
            return cx.notify();
        }
        self.open = None;
        if let Some(back) = self.back.take() {
            back.focus(window, cx);
        }
        cx.notify();
    }

    fn take_keyboard(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !std::mem::take(&mut self.opening) {
            return;
        }
        if self.back.is_none() {
            self.back = window.focused(cx);
        }
        let focus = self.focus.clone();
        // After this frame, so that a closing menu does not take the keyboard back.
        window.defer(cx, move |window, cx| focus.focus(window, cx));
    }

    fn dialog(&self, open: &Open, cx: &mut Context<Self>) -> AnyElement {
        let view = cx.entity();
        let title = strings::versions_title(open.subject.path.name());
        let dialog = Dialog::new(title, &self.focus, move |window, cx| {
            view.update(cx, |this, cx| this.cancel(window, cx));
        })
        .width(WIDTH);
        let cancel = |label| {
            ActionButton::new("versions-close", label, ButtonKind::Secondary)
                .on_click(cx.listener(|this, _, window, cx| this.cancel(window, cx)))
        };
        let Some(file) = open.asking.clone() else {
            let close = cancel(strings::CLOSE);
            return dialog
                .child(self.body(open, cx))
                .buttons([close])
                .into_any_element();
        };
        let body = div()
            .text_color(theme::current(cx).colors.muted)
            .child(said(strings::RESTORE_LOSES));
        let restore = ActionButton::new(
            "versions-confirm",
            strings::VERSION_RESTORE,
            ButtonKind::Danger,
        )
        .on_click(cx.listener(move |this, _, _, cx| this.send(&file, cx)));
        dialog
            .child(body)
            .buttons([restore, cancel(strings::CANCEL)])
            .into_any_element()
    }
}

impl Render for VersionsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.take_keyboard(window, cx);
        let dialog = self.open.as_ref().map(|open| self.dialog(open, cx));
        div().absolute().inset_0().children(dialog)
    }
}
