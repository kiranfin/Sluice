//! The editor inside Sluice: the dialog for the files `Edits` has in it, one tab each.

mod actions;
mod ask;
mod blank;
mod closing;
mod code;
mod draft;
mod files;
mod follow;
mod footer;
mod keys;
mod local;
mod pages;
mod popup;
mod search;
mod tabs;
mod tools;

pub(crate) use keys::{FIND, GO_TO, REPLACE, SAVE};

use crate::{
    components::toast,
    model::{Catalog, EditorWish, Edits, MOST_AT_ONCE, Saves, Versions},
    strings,
};
use files::Open;
use gpui_kit::{
    AnyElement, Context, Entity, EventEmitter, FocusHandle, InteractiveElement, IntoElement,
    ParentElement as _, Render, ScrollHandle, Styled as _, Task, Window, div,
};
use sluice_core::{Entry, RemotePath, ServerId};
use std::time::Duration;

/// How long the word about files that stayed closed stays.
const SAID: Duration = Duration::from_secs(5);

/// Something the editor cannot do by itself.
pub(crate) enum EditorEvent {
    /// Download a file which the editor does not take.
    Download {
        /// The server it is on.
        server: ServerId,
        /// The file there.
        remote: RemotePath,
        /// What is known about it.
        file: Entry,
    },
    /// Show a file of this PC against the text in the editor.
    Differences(Versions),
}

/// The editor dialog of the window.
pub(crate) struct EditorView {
    edits: Entity<Edits>,
    catalog: Entity<Catalog>,
    /// Knows which connected server a file of this PC belongs to.
    saves: Entity<Saves>,
    /// One for each file in the editor, in the order of the tabs.
    open: Vec<Open>,
    /// The file whose tab is chosen.
    front: Option<u64>,
    /// The one that was drawn last, to notice another tab.
    drawn: Option<u64>,
    /// Whether the editor is put away, with its files left open.
    away: bool,
    /// Whether the question about closing all files is open.
    closing_all: bool,
    /// How many chosen files stayed closed, until the word about it leaves.
    left_closed: Option<(usize, Task<()>)>,
    strip: ScrollHandle,
    focus: FocusHandle,
    ask_focus: FocusHandle,
    /// Where the keyboard goes back to; set while anything is on screen.
    back: Option<FocusHandle>,
    ticking: Option<Task<()>>,
    /// A question came up that the keyboard has not reached yet.
    ask_waiting: bool,
}

impl EventEmitter<EditorEvent> for EditorView {}

impl EditorView {
    pub(crate) fn new(
        edits: Entity<Edits>,
        catalog: Entity<Catalog>,
        saves: Entity<Saves>,
        cx: &mut Context<Self>,
    ) -> Self {
        // The settings say how the text looks.
        cx.observe(&catalog, |_, _, cx| cx.notify()).detach();
        cx.observe(&saves, |_, _, cx| cx.notify()).detach();
        cx.observe(&edits, |this, _, cx| {
            this.settle_local(cx);
            this.reload_untouched(cx);
            this.close_when_sent(cx);
            cx.notify();
        })
        .detach();
        cx.subscribe(&edits, |this, _, wish: &EditorWish, cx| {
            this.wished(*wish, cx);
        })
        .detach();
        Self {
            edits,
            catalog,
            saves,
            open: Vec::new(),
            front: None,
            drawn: None,
            away: false,
            closing_all: false,
            left_closed: None,
            strip: ScrollHandle::new(),
            focus: cx.focus_handle(),
            ask_focus: cx.focus_handle(),
            back: None,
            ticking: None,
            ask_waiting: false,
        }
    }

    /// Does what the user asked the editor for.
    fn wished(&mut self, wish: EditorWish, cx: &mut Context<Self>) {
        match wish {
            EditorWish::Show(id) => self.show_file(id, cx),
            EditorWish::Changed(id) => self.ask_changed(id, None, cx),
            EditorWish::LeftClosed(left) => {
                let leave = cx.spawn(async move |this, cx| {
                    cx.background_executor().timer(SAID).await;
                    // The editor is gone when the window closes; then nobody reads this.
                    this.update(cx, |this, cx| {
                        this.left_closed = None;
                        cx.notify();
                    })
                    .ok();
                });
                self.left_closed = Some((left, leave));
                cx.notify();
            }
        }
    }

    fn said(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let (left, _) = self.left_closed.as_ref()?;
        let text = strings::opened_only(MOST_AT_ONCE, *left);
        Some(toast("editor-said", text, (None, None), cx))
    }
}

impl Render for EditorView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.follow(window, cx);
        let content: Option<AnyElement> = if !self.on_screen(cx) {
            None
        } else if self.edits.read(cx).too_large().is_some() {
            self.too_large(cx)
        } else {
            self.dialog(cx)
        };
        match content {
            Some(content) => div()
                .id("editor")
                .absolute()
                .inset_0()
                .capture_key_down(cx.listener(Self::key))
                .child(content)
                .children(self.type_menu())
                .children(self.question(cx))
                .children(self.said(cx)),
            None => div().id("editor"),
        }
    }
}
