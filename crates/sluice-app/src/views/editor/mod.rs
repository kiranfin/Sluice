//! The editor inside Sluice: the dialog for the file that `Edits` wants shown.

mod actions;
mod ask;
mod code;
mod draft;
mod footer;
mod keys;
mod pages;
mod popup;
mod search;
mod tools;

use std::time::Duration;

use crate::model::{Catalog, Edit, Edits, Page};
use ask::Ask;
use code::Code;
use gpui_kit::{
    AnyElement, Context, Entity, EventEmitter, FocusHandle, InteractiveElement, IntoElement,
    ParentElement as _, Render, Styled as _, Task, Window, base::input::RopeExt as _,
    component::input::Position, div,
};
use popup::Popup;
use search::Search;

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
    /// Why the last save or draft was not written.
    trouble: Option<&'static str>,
    /// Closes as soon as the server has the save.
    closing: bool,
    /// Runs while a change still has to be kept on this PC.
    drafting: Option<Task<()>>,
    ask: Option<Ask>,
    search: Option<Search>,
    popup: Option<Popup>,
}

impl Open {
    fn new(id: u64) -> Self {
        Self {
            id,
            code: None,
            trouble: None,
            closing: false,
            drafting: None,
            ask: None,
            search: None,
            popup: None,
        }
    }
}

/// The editor dialog of the window.
pub(crate) struct EditorView {
    edits: Entity<Edits>,
    catalog: Entity<Catalog>,
    open: Option<Open>,
    focus: FocusHandle,
    ask_focus: FocusHandle,
    /// Where the keyboard goes back to; set while anything is on screen.
    back: Option<FocusHandle>,
    ticking: Option<Task<()>>,
}

impl EventEmitter<EditorEvent> for EditorView {}

impl EditorView {
    pub(crate) fn new(
        edits: Entity<Edits>,
        catalog: Entity<Catalog>,
        cx: &mut Context<Self>,
    ) -> Self {
        // The settings say how the text looks.
        cx.observe(&catalog, |_, _, cx| cx.notify()).detach();
        cx.observe(&edits, |this, _, cx| {
            this.close_when_sent(cx);
            cx.notify();
        })
        .detach();
        Self {
            edits,
            catalog,
            open: None,
            focus: cx.focus_handle(),
            ask_focus: cx.focus_handle(),
            back: None,
            ticking: None,
        }
    }

    /// Keeps what is on screen, and the keyboard, in line with the edits.
    fn follow(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let edits = self.edits.read(cx);
        // What is on screen stays there, also when an older edit turns up meanwhile.
        let current = self.open.as_ref().map(|open| open.id);
        let still = current.filter(|id| edits.item(*id).is_some_and(Edit::is_shown));
        let shown = still.or_else(|| edits.in_editor().map(|edit| edit.id));
        let wanted = shown.is_some() || edits.too_large().is_some();
        let opened = wanted && self.back.is_none();
        if opened {
            self.back = window.focused(cx).or_else(|| Some(self.focus.clone()));
        }
        if self.open.as_ref().map(|open| open.id) != shown {
            self.open = shown.map(Open::new);
        }
        let loaded = self.load(window, cx);
        self.follow_wrap(window, cx);
        self.follow_line(window, cx);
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
        let id = edit.id;
        match page {
            Some(Page::Text(file)) if !has_code => {
                // Read once, when the text area is made. A draft that says what the file
                // says is none.
                let draft = self.edits.read(cx).item(id).and_then(Edit::draft);
                let same = draft.as_ref() == Some(&file.text);
                if same {
                    self.edits.read(cx).drop_draft(id);
                }
                let draft = draft.filter(|_| !same);
                let wrap = self.catalog.read(cx).settings().editor_wrap;
                let code = Code::new(&file, &name, draft, wrap, window, cx);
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

    /// Goes to the line a search asked for, once there is a text.
    fn follow_line(&self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(open) = &self.open else {
            return;
        };
        let Some(state) = open.code.as_ref().map(|code| code.state.clone()) else {
            return;
        };
        let line = self.edits.update(cx, |edits, _| edits.take_line(open.id));
        let Some(line) = line else {
            return;
        };
        // It can only scroll to the line once the text has been drawn, which it is by the
        // time this runs.
        window.defer(cx, move |window, cx| {
            state.update(cx, |state, cx| {
                let last = state.text().lines_len().saturating_sub(1);
                let line = usize::try_from(line.saturating_sub(1)).unwrap_or(last);
                let line = u32::try_from(line.min(last)).unwrap_or(u32::MAX);
                state.set_cursor_position(Position::new(line, 0), window, cx);
            });
        });
    }

    /// Breaks long lines, or stops to, when the setting changed.
    fn follow_wrap(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let wrap = self.catalog.read(cx).settings().editor_wrap;
        let Some(code) = self.open.as_mut().and_then(|open| open.code.as_mut()) else {
            return;
        };
        if code.wrap != wrap {
            code.wrap = wrap;
            code.state
                .update(cx, |state, cx| state.set_soft_wrap(wrap, window, cx));
        }
    }

    /// Moves the keyboard into the question, else into the text, else into the dialog.
    pub(crate) fn take_keyboard(&self, window: &mut Window, cx: &mut Context<Self>) {
        let asking = self.open.as_ref().is_some_and(|open| open.ask.is_some());
        let code = self.open.as_ref().and_then(|open| open.code.as_ref());
        let state = code.filter(|_| !asking).map(|code| code.state.clone());
        let frame = if asking {
            self.ask_focus.clone()
        } else {
            self.focus.clone()
        };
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
                    let shown = this.open.as_ref().and_then(|open| edits.item(open.id));
                    let loading =
                        shown.is_some_and(|edit| matches!(edit.page(), Some(Page::Loading)));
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
            Some(content) => div()
                .id("editor")
                .absolute()
                .inset_0()
                .capture_key_down(cx.listener(Self::key))
                .child(content)
                .children(self.type_menu())
                .children(self.question(cx)),
            None => div().id("editor"),
        }
    }
}
