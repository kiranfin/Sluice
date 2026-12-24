//! The editor inside Sluice: the dialog for the file that `Edits` wants shown.

mod code;
mod footer;
mod pages;

use std::time::Duration;

use gpui_kit::{
    AnyElement, Context, Entity, EventEmitter, FocusHandle, InteractiveElement, IntoElement,
    ParentElement as _, Render, SharedString, Styled as _, Task, Window, div,
};
use sluice_core::{Language, Opening};

use crate::model::{EditState, Edits, Page};
use code::Code;

/// How often the progress of a download is drawn.
const TICK: Duration = Duration::from_millis(200);

/// Something the editor cannot do by itself.
pub(crate) enum EditorEvent {
    /// Download the selected file, which the editor does not take.
    Download,
}

/// What the dialog holds about the edit it shows.
struct Open {
    id: u64,
    code: Option<Code>,
    /// Why the last save was not sent.
    trouble: Option<SharedString>,
    /// Closes as soon as the server has the save.
    closing: bool,
}

/// The editor dialog of the window.
pub(crate) struct EditorView {
    edits: Entity<Edits>,
    open: Option<Open>,
    focus: FocusHandle,
    /// Where the keyboard goes back to; set while anything is on screen.
    back: Option<FocusHandle>,
    ticking: Option<Task<()>>,
}

impl EventEmitter<EditorEvent> for EditorView {}

impl EditorView {
    pub(crate) fn new(edits: Entity<Edits>, cx: &mut Context<Self>) -> Self {
        cx.observe(&edits, |this, _, cx| {
            this.close_when_sent(cx);
            cx.notify();
        })
        .detach();
        Self {
            edits,
            open: None,
            focus: cx.focus_handle(),
            back: None,
            ticking: None,
        }
    }

    /// Keeps what is on screen, and the keyboard, in line with the edits.
    fn follow(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let edits = self.edits.read(cx);
        let shown = edits.in_editor().map(|edit| edit.id);
        let wanted = shown.is_some() || edits.too_large().is_some();
        let opened = wanted && self.back.is_none();
        if opened {
            self.back = window.focused(cx).or_else(|| Some(self.focus.clone()));
        }
        if self.open.as_ref().map(|open| open.id) != shown {
            self.open = shown.map(|id| Open {
                id,
                code: None,
                trouble: None,
                closing: false,
            });
        }
        let loaded = self.load(window, cx);
        if !wanted {
            if let Some(back) = self.back.take() {
                back.focus(window, cx);
            }
        } else if opened || (loaded && self.focus.contains_focused(window, cx)) {
            self.take_keyboard(window, cx);
        }
    }

    /// Makes the text area once the text is there; true if it did just now.
    fn load(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(open) = &self.open else {
            return false;
        };
        let Some(edit) = self.edits.read(cx).item(open.id) else {
            return false;
        };
        let has_code = open.code.is_some();
        // Taken out of the edit, which making the text area must not borrow.
        let (name, page) = (edit.name().to_owned(), edit.page().cloned());
        match page {
            Some(Page::Text(file)) if !has_code => {
                let first = file.text.lines().next().unwrap_or_default();
                let colored = Opening::of(file.text.len() as u64) == Opening::Colored;
                let syntax = Language::of(&name, first).syntax.filter(|_| colored);
                let code = Code::new(&file, syntax, window, cx);
                if let Some(open) = &mut self.open {
                    open.code = Some(code);
                }
                true
            }
            Some(Page::Text(_)) => false,
            page => {
                if matches!(page, Some(Page::Loading)) {
                    self.tick(cx);
                }
                if let Some(open) = &mut self.open {
                    open.code = None;
                }
                false
            }
        }
    }

    /// Moves the keyboard into the text, or else into the dialog.
    fn take_keyboard(&self, window: &mut Window, cx: &mut Context<Self>) {
        let code = self.open.as_ref().and_then(|open| open.code.as_ref());
        let state = code.map(|code| code.state.clone());
        let frame = self.focus.clone();
        // After this frame, so that there is something to take it.
        window.defer(cx, move |window, cx| match state {
            Some(state) => state.update(cx, |state, cx| state.focus(window, cx)),
            None => frame.focus(window, cx),
        });
    }

    /// Draws the progress of a download until there is none.
    fn tick(&mut self, cx: &mut Context<Self>) {
        if self.ticking.is_some() {
            return;
        }
        self.ticking = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(TICK).await;
                let loading = this.update(cx, |this, cx| {
                    let edits = this.edits.read(cx);
                    let loading = edits
                        .in_editor()
                        .is_some_and(|edit| matches!(edit.page(), Some(Page::Loading)));
                    if !loading {
                        this.ticking = None;
                    }
                    cx.notify();
                    loading
                });
                if !matches!(loading, Ok(true)) {
                    break;
                }
            }
        }));
    }

    /// Sends the text, if there is something to send.
    pub(crate) fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(open) = &self.open else {
            return;
        };
        let id = open.id;
        let Some(code) = &open.code else {
            return;
        };
        let stuck = self
            .edits
            .read(cx)
            .item(id)
            .is_some_and(|edit| matches!(edit.state, EditState::Failed(_) | EditState::Held));
        let busy = self.is_sending(id, cx);
        if busy || !(code.dirty || stuck) {
            return;
        }
        let text = code.state.read(cx).value();
        let rope = code.state.read(cx).text().clone();
        let result = self
            .edits
            .update(cx, |edits, cx| edits.save_text(id, &text, cx));
        if let Some(open) = &mut self.open {
            match result {
                Ok(()) => {
                    open.trouble = None;
                    if let Some(code) = &mut open.code {
                        code.saved = rope;
                        code.dirty = false;
                    }
                }
                Err(trouble) => open.trouble = Some(trouble),
            }
        }
        self.take_keyboard(window, cx);
        cx.notify();
    }

    fn is_sending(&self, id: u64, cx: &Context<Self>) -> bool {
        let edit = self.edits.read(cx).item(id);
        edit.is_some_and(|edit| edit.state == EditState::Uploading)
    }

    fn save_and_close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.save(window, cx);
        if let Some(open) = &mut self.open
            && open.trouble.is_none()
        {
            open.closing = true;
        }
        self.close_when_sent(cx);
    }

    /// Ends the edit that waits for the server to have its last save.
    fn close_when_sent(&mut self, cx: &mut Context<Self>) {
        let Some(open) = &mut self.open else {
            return;
        };
        if !open.closing {
            return;
        }
        let id = open.id;
        let Some(edit) = self.edits.read(cx).item(id) else {
            return;
        };
        match edit.state {
            EditState::Open if !edit.has_unsent() => {
                open.closing = false;
                self.close(cx);
            }
            // It stays open and says why.
            EditState::Failed(_) | EditState::Held => open.closing = false,
            _ => {}
        }
    }

    /// Ends what is shown; `Edits` asks first if that would leave a save behind.
    fn close(&mut self, cx: &mut Context<Self>) {
        let shown = self.open.as_ref().map(|open| open.id);
        self.edits.update(cx, |edits, cx| match shown {
            Some(id) => edits.finish(id, cx),
            None => edits.dismiss_too_large(cx),
        });
    }

    fn download(&mut self, cx: &mut Context<Self>) {
        self.close(cx);
        cx.emit(EditorEvent::Download);
    }
}

impl Render for EditorView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.follow(window, cx);
        let content: Option<AnyElement> = if self.edits.read(cx).too_large().is_some() {
            self.too_large(cx)
        } else {
            self.dialog(cx)
        };
        match content {
            Some(content) => div().id("editor").absolute().inset_0().child(content),
            None => div().id("editor"),
        }
    }
}
