//! The files the editor has: what it holds about each, which one is in front, and whether
//! the editor is on screen at all.

use gpui_kit::{App, Context, Task};

use super::{EditorView, ask::Ask, code::Code, popup::Popup, search::Search};
use crate::model::Doc;

/// What the editor holds about one of its files.
pub(super) struct Open {
    pub(super) id: u64,
    pub(super) code: Option<Code>,
    /// Why the last save or draft was not written.
    pub(super) trouble: Option<&'static str>,
    /// Closes as soon as the server has the save.
    pub(super) closing: bool,
    /// Runs while a change still has to be kept on this PC.
    pub(super) drafting: Option<Task<()>>,
    pub(super) ask: Option<Ask>,
    pub(super) search: Option<Search>,
    pub(super) popup: Option<Popup>,
    /// The text the text area was made of, see `Doc::version`.
    pub(super) version: u32,
    /// Whether a save of a file of this PC is being written.
    pub(super) saving: bool,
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
            version: 0,
            saving: false,
        }
    }
}

impl EditorView {
    pub(super) fn file(&self, id: u64) -> Option<&Open> {
        self.open.iter().find(|open| open.id == id)
    }

    pub(super) fn file_mut(&mut self, id: u64) -> Option<&mut Open> {
        self.open.iter_mut().find(|open| open.id == id)
    }

    /// The file whose tab is chosen.
    pub(super) fn front(&self) -> Option<&Open> {
        self.file(self.front?)
    }

    pub(super) fn front_mut(&mut self) -> Option<&mut Open> {
        self.file_mut(self.front?)
    }

    /// Whether the editor or its refusal of a large file covers the window.
    pub(crate) fn on_screen(&self, cx: &App) -> bool {
        let edits = self.edits.read(cx);
        edits.too_large().is_some() || (!self.away && edits.editor_holds())
    }

    /// Whether a question of the editor waits for its answer.
    pub(super) fn asking(&self) -> bool {
        self.closing_all || self.front().is_some_and(|open| open.ask.is_some())
    }

    /// Brings the editor that was put away back.
    pub(crate) fn bring_back(&mut self, cx: &mut Context<Self>) {
        self.away = false;
        cx.notify();
    }

    /// Gives the window back to what lies under the editor. Nothing is closed.
    pub(super) fn put_away(&mut self, cx: &mut Context<Self>) {
        self.away = true;
        self.close_popup(cx);
    }

    /// Puts this file in front and the editor on screen.
    pub(crate) fn show_file(&mut self, id: u64, cx: &mut Context<Self>) {
        self.away = false;
        self.turn_to(id, cx);
    }

    pub(super) fn turn_to(&mut self, id: u64, cx: &mut Context<Self>) {
        // An open list or field belongs to the tab that is left.
        self.close_popup(cx);
        self.front = Some(id);
        cx.notify();
    }

    /// Goes to the next tab or, not `forward`, to the one before, around the ends.
    pub(super) fn step(&mut self, forward: bool, cx: &mut Context<Self>) {
        let count = self.open.len();
        let Some(at) = self.position(self.front) else {
            return;
        };
        let step = if forward { 1 } else { count - 1 };
        self.turn_to(self.open[(at + step) % count].id, cx);
    }

    /// Puts the tab in front one place to the right or, not `right`, to the left.
    pub(super) fn shift_tab(&mut self, right: bool, cx: &mut Context<Self>) {
        let Some(from) = self.position(self.front) else {
            return;
        };
        let to = if right {
            from + 1
        } else {
            from.saturating_sub(1)
        };
        self.move_tab(from, to, cx);
    }

    /// Puts the tab at `from` where the one at `to` is.
    pub(super) fn move_tab(&mut self, from: usize, to: usize, cx: &mut Context<Self>) {
        if from == to || from >= self.open.len() || to >= self.open.len() {
            return;
        }
        let open = self.open.remove(from);
        self.open.insert(to, open);
        if let Some(front) = self.position(self.front) {
            self.strip.scroll_to_item(front);
        }
        cx.notify();
    }

    /// The place of a file among the tabs.
    pub(super) fn position(&self, id: Option<u64>) -> Option<usize> {
        self.open.iter().position(|open| Some(open.id) == id)
    }

    /// Adds what came into the editor and drops what left it.
    pub(super) fn sync(&mut self, cx: &Context<Self>) {
        let edits = self.edits.read(cx);
        let shown: Vec<u64> = edits.shown().into_iter().map(Doc::id).collect();
        let at = self.position(self.front).unwrap_or(0);
        self.open.retain(|open| shown.contains(&open.id));
        for &id in &shown {
            if self.file(id).is_none() {
                self.open.push(Open::new(id));
            }
        }
        if let Some(open) = self.open.iter().find(|open| open.ask.is_some()) {
            // A question is about the file that is on screen.
            self.front = Some(open.id);
        } else if self.position(self.front).is_none() {
            // The tab that moved into the place of the closed one.
            let last = self.open.len().saturating_sub(1);
            self.front = self.open.get(at.min(last)).map(|open| open.id);
        }
        if self.open.is_empty() {
            self.away = false;
            self.closing_all = false;
        }
    }

    /// Whether this file holds text that is not saved.
    pub(super) fn is_dirty(&self, id: u64) -> bool {
        let code = self.file(id).and_then(|open| open.code.as_ref());
        code.is_some_and(|code| code.dirty)
    }

    /// How many of the files hold text that is not saved.
    pub(crate) fn unsaved(&self, cx: &App) -> usize {
        let unsaved = |doc: &Doc| {
            match self.file(doc.id()).and_then(|open| open.code.as_ref()) {
                Some(code) => code.dirty,
                // Not loaded here yet: a draft says so.
                None => doc.has_draft(),
            }
        };
        let shown = self.edits.read(cx).shown().into_iter();
        shown.filter(unsaved).count()
    }
}
