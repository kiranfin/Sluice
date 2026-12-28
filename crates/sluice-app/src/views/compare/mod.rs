//! The comparison of two folders: reading them, showing what differs and saying what the
//! user wants done about it. The file view does the transfers and the deleting.

mod actions;
mod footer;
mod keys;
mod marking;
mod queue;
mod results;
mod states;

use std::{collections::HashSet, path::PathBuf, sync::Arc, time::Duration};

use gpui_kit::{
    Context, Entity, EventEmitter, FocusHandle, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, SharedString, Styled as _, Task, UniformListScrollHandle, Window,
    div,
};
use sluice_core::{CompareRules, EntryKind, RemotePath, ServerId};
use sluice_remote::{Comparison, Plan, RemoteError, RemoteFs, Scan, Skip, compare_tree};

use crate::{
    components::{EditorFrame, IconButton, icon},
    format,
    model::{Review, Transfers, Versions},
    strings, theme,
};
use queue::Uploads;

/// How often the progress of a comparison is drawn.
const TICK: Duration = Duration::from_millis(200);

/// The two folders and the server they are compared on.
pub(crate) struct Compared {
    pub(crate) local: PathBuf,
    pub(crate) remote: RemotePath,
    pub(crate) id: ServerId,
    /// The name of the server, as the user knows it.
    pub(crate) server: SharedString,
}

/// Something on the server that is to be deleted.
#[derive(Clone)]
pub(crate) struct Deletion {
    /// The line it stands on.
    pub(crate) line: String,
    pub(crate) target: RemotePath,
    pub(crate) kind: EntryKind,
    /// How many files a folder takes with it.
    pub(crate) contains: Option<usize>,
}

/// What the view cannot do by itself.
pub(crate) enum CompareEvent {
    Close,
    Upload(Box<Plan>),
    Delete(Vec<Deletion>),
    Differences(Box<Versions>),
    /// Log in to the server again; the view goes on afterwards.
    Reconnect,
}

enum Stage {
    Running(Arc<Scan>),
    Failed(SharedString),
    /// Boxed because a whole result is far bigger than the other stages.
    Done(Box<Done>),
}

struct Done {
    review: Review,
    left_out: Vec<(String, Skip)>,
    /// Folders and files that were looked at.
    seen: (usize, usize),
}

/// The view of one comparison, from the start to whatever is done with its result.
pub(crate) struct CompareView {
    compared: Compared,
    files: Arc<dyn RemoteFs>,
    rules: CompareRules,
    stage: Stage,
    focus: FocusHandle,
    list_focus: FocusHandle,
    scroll: UniformListScrollHandle,
    /// The shown line the keys apply to.
    current: usize,
    /// The ticks from before the pointer began to pull down their column.
    marking: Option<HashSet<String>>,
    /// Whether ticked lines are being deleted, which the buttons wait for.
    deleting: bool,
    /// Whether the server is asked whether it is there before an upload.
    checking: bool,
    /// What went wrong with deleting or uploading.
    trouble: Option<SharedString>,
    uploads: Uploads,
    /// The running comparison and the drawing of its progress; dropping them stops both.
    work: Option<(Task<()>, Task<()>)>,
}

impl EventEmitter<CompareEvent> for CompareView {}

impl CompareView {
    /// Starts comparing right away.
    pub(crate) fn new(
        compared: Compared,
        files: Arc<dyn RemoteFs>,
        rules: CompareRules,
        transfers: Entity<Transfers>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let uploads = Uploads::new(transfers, compared.id.clone(), cx);
        let mut this = Self {
            uploads,
            compared,
            files,
            rules,
            stage: Stage::Running(Arc::default()),
            focus: cx.focus_handle(),
            list_focus: cx.focus_handle(),
            scroll: UniformListScrollHandle::new(),
            current: 0,
            marking: None,
            deleting: false,
            checking: false,
            trouble: None,
            work: None,
        };
        // A line or button that had the keyboard can go away, such as when an upload arrives.
        cx.on_focus_lost(window, Self::take_keyboard_back).detach();
        this.start(window, cx);
        this
    }

    /// Reads both folders, again if they have been read before.
    fn start(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let scan = Arc::new(Scan::default());
        self.stage = Stage::Running(scan.clone());
        self.current = 0;
        self.trouble = None;
        self.uploads.start_over();
        let (files, rules) = (self.files.clone(), self.rules.clone());
        let (local, remote) = (self.compared.local.clone(), self.compared.remote.clone());
        let found = cx
            .background_executor()
            .spawn(async move { compare_tree(&*files, local, remote, &rules, &scan).await });
        let compare = cx.spawn_in(window, async move |this, cx| {
            let found = found.await;
            // The view is gone when it was closed; then nobody waits for this.
            this.update_in(cx, |this, window, cx| this.finished(found, window, cx))
                .ok();
        });
        let ticking = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(TICK).await;
                let running = this.update(cx, |this, cx| {
                    cx.notify();
                    matches!(this.stage, Stage::Running(_))
                });
                if !matches!(running, Ok(true)) {
                    break;
                }
            }
        });
        self.work = Some((compare, ticking));
        // After this frame, so that the view is there to take the keyboard.
        let focus = self.focus.clone();
        window.defer(cx, move |window, cx| focus.focus(window, cx));
        cx.notify();
    }

    fn finished(
        &mut self,
        found: Result<Comparison, RemoteError>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Stage::Running(scan) = &self.stage else {
            return;
        };
        let seen = scan.seen();
        self.stage = match found {
            Ok(found) => {
                // A question that lies above the view keeps the keyboard.
                if self.focus.contains_focused(window, cx) {
                    self.list_focus.focus(window, cx);
                }
                let Compared { local, remote, .. } = &self.compared;
                Stage::Done(Box::new(Done {
                    review: Review::new(local.clone(), remote.clone(), found.differences),
                    left_out: found.left_out,
                    seen,
                }))
            }
            Err(error) => {
                tracing::warn!(%error, "comparing the folders failed");
                let reason = strings::remote_error(&error);
                Stage::Failed(strings::compare_failed(&reason).into())
            }
        };
        self.follow_uploads(cx);
        cx.notify();
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        if let Stage::Running(scan) = &self.stage {
            scan.cancel();
        }
        cx.emit(CompareEvent::Close);
    }

    fn review(&self) -> Option<&Review> {
        match &self.stage {
            Stage::Done(done) => Some(&done.review),
            _ => None,
        }
    }

    fn change_review(&mut self, change: impl FnOnce(&mut Review), cx: &mut Context<Self>) {
        if let Stage::Done(done) = &mut self.stage {
            change(&mut done.review);
            self.current = self.current.min(done.review.len().saturating_sub(1));
            cx.notify();
        }
    }

    /// Ticks or clears the shown line at `index`.
    fn toggle(&mut self, index: usize, cx: &mut Context<Self>) {
        self.current = index;
        self.change_review(
            |review| {
                if let Some(path) = review.line(index).map(|line| line.path.clone()) {
                    review.toggle(&path);
                }
            },
            cx,
        );
    }

    fn place(&self) -> String {
        let local = format::local_path(&self.compared.local);
        strings::compare_place(&local, &self.compared.server, self.compared.remote.as_str())
    }
}

impl Render for CompareView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let muted = theme::current(cx).colors.muted;
        let view = cx.entity();
        let again = matches!(self.stage, Stage::Done(_)).then(|| {
            let start = cx.listener(|this, _, window, cx| this.start(window, cx));
            IconButton::new("compare-again", "retry", strings::COMPARE_AGAIN, start)
                .into_any_element()
        });
        let body = self.body(cx);
        let footer = self.footer(cx);
        let frame = EditorFrame::new(
            &self.focus,
            icon("compare", muted),
            strings::COMPARE,
            self.place(),
            body,
            move |_, cx| view.update(cx, Self::close),
        )
        .tools(again)
        .footer(footer);
        div()
            .absolute()
            .inset_0()
            .on_key_down(cx.listener(Self::key))
            .child(frame)
    }
}
