//! What each frame does before the editor is drawn: the tabs, the text areas and the keyboard
//! are brought in line with the edits.

use std::time::Duration;

use gpui_kit::{Context, Window, base::input::RopeExt as _, component::input::Position};

use super::{EditorView, code::Code};
use crate::model::{Edit, Page};

/// How often the progress of a download is drawn.
const TICK: Duration = Duration::from_millis(200);

impl EditorView {
    /// Keeps what is on screen, and the keyboard, in line with the edits.
    pub(super) fn follow(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.sync(cx);
        let loaded = self.load(window, cx);
        self.follow_wrap(window, cx);
        let turned = self.drawn != self.front;
        self.drawn = self.front;
        if turned && let Some(at) = self.position(self.front) {
            self.strip.scroll_to_item(at);
        }
        self.follow_line(window, cx);
        self.follow_keyboard(turned, loaded, window, cx);
    }

    fn follow_keyboard(
        &mut self,
        turned: bool,
        loaded: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.on_screen(cx) {
            if let Some(back) = self.back.take() {
                back.focus(window, cx);
            }
            return;
        }
        let opened = self.back.is_none();
        if opened {
            self.back = window.focused(cx).or_else(|| Some(self.focus.clone()));
        }
        // A question of the window lies above and keeps the keyboard.
        let turned = turned && self.edits.read(cx).question().is_none();
        if opened || turned || (loaded && self.focus.contains_focused(window, cx)) {
            self.take_keyboard(window, cx);
        }
    }

    /// Makes the text areas of the files whose text is there; true if the one in front got
    /// its own just now.
    fn load(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let ids: Vec<u64> = self.open.iter().map(|open| open.id).collect();
        let mut front = false;
        for id in ids {
            front |= self.load_file(id, window, cx) && self.front == Some(id);
        }
        front
    }

    fn load_file(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(edit) = self.edits.read(cx).item(id) else {
            return false;
        };
        let has_code = self.file(id).is_some_and(|open| open.code.is_some());
        // Taken out of the edit, which making the text area must not borrow.
        let (name, page) = (edit.name().to_owned(), edit.page().cloned());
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
                let code = Code::new(id, &file, &name, draft, wrap, window, cx);
                if let Some(open) = self.file_mut(id) {
                    open.code = Some(code);
                }
                true
            }
            Some(Page::Text(_)) => false,
            page => {
                if matches!(page, Some(Page::Loading)) {
                    self.tick(cx);
                }
                if let Some(open) = self.file_mut(id) {
                    open.code = None;
                }
                false
            }
        }
    }

    /// Goes to the line a search asked for, once there is a text.
    fn follow_line(&self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(open) = self.front() else {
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
        for code in self.open.iter_mut().filter_map(|open| open.code.as_mut()) {
            if code.wrap != wrap {
                code.wrap = wrap;
                code.state
                    .update(cx, |state, cx| state.set_soft_wrap(wrap, window, cx));
            }
        }
    }

    /// Moves the keyboard into the question, else into the text, else into the dialog.
    pub(crate) fn take_keyboard(&self, window: &mut Window, cx: &mut Context<Self>) {
        let asking = self.asking();
        let code = self.front().and_then(|open| open.code.as_ref());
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

    /// Draws the progress of downloads until there is none.
    fn tick(&mut self, cx: &mut Context<Self>) {
        if self.ticking.is_some() {
            return;
        }
        self.ticking = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(TICK).await;
                let loading = this.update(cx, |this, cx| {
                    let mut items = this.edits.read(cx).items().iter();
                    let loading = items
                        .any(|edit| edit.is_shown() && matches!(edit.page(), Some(Page::Loading)));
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
