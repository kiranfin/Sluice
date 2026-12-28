//! The differences of two versions of a file, in a card over whatever opened it.

mod bars;
mod screens;

use std::{path::PathBuf, sync::Arc};

use gpui_kit::{
    AnyElement, App, Context, Entity, EventEmitter, FocusHandle, InteractiveElement as _,
    IntoElement, KeyDownEvent, ParentElement as _, Render, SharedString, Styled as _, Task, Window,
    div,
};
use sluice_remote::Control;

use crate::{
    components::{
        DiffLines, EditorFrame, IconButton, diff_focus, diff_lines, icon, set_patch, set_split,
        step_change,
    },
    model::{Difference, Patches, Unread, Versions},
    strings, theme,
};

/// Lines on screen, and what is needed to show them differently.
struct Lines {
    text: Entity<DiffLines>,
    patches: Box<Patches>,
    syntax: Option<&'static str>,
    notes: Vec<sluice_core::Note>,
    /// Whether unchanged lines are shown, too.
    whole: bool,
}

enum Stage {
    Loading,
    Failed(SharedString),
    /// Nothing to show line by line.
    Note(screens::Note),
    Lines(Box<Lines>),
}

/// What the view was opened from, which says where closing leads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Opener {
    /// A file list or a question.
    Files,
    /// The comparison of the folders.
    Comparison,
    /// The list of earlier versions, whose version can be restored from here.
    Versions,
}

/// The user wants the earlier version on screen back.
pub(crate) struct RestoreShown;

impl EventEmitter<RestoreShown> for DiffView {}

struct Open {
    versions: Versions,
    opener: Opener,
    stage: Stage,
    /// Stops a download when the view is closed.
    control: Arc<Control>,
    /// Reads and compares; dropping it gives that up.
    _work: Task<()>,
}

/// The view of the differences. The window keeps one, so that it keeps how it was set.
pub(crate) struct DiffView {
    data: PathBuf,
    open: Option<Open>,
    /// Side by side, or below each other.
    split: bool,
    focus: FocusHandle,
    /// Where the keyboard goes back to.
    back: Option<FocusHandle>,
    /// Takes the keyboard with the next frame.
    opening: bool,
}

impl DiffView {
    /// `data` is the folder server files are fetched into.
    pub(crate) fn new(data: PathBuf, cx: &mut Context<Self>) -> Self {
        Self {
            data,
            open: None,
            split: true,
            focus: cx.focus_handle(),
            back: None,
            opening: false,
        }
    }

    pub(crate) fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// Reads both versions and shows them.
    pub(crate) fn show(&mut self, versions: Versions, opener: Opener, cx: &mut Context<Self>) {
        let control = Arc::new(Control::default());
        let work = self.read(versions.clone(), Arc::clone(&control), cx);
        self.open = Some(Open {
            versions,
            opener,
            stage: Stage::Loading,
            control,
            _work: work,
        });
        self.opening = true;
        cx.notify();
    }

    fn read(&self, versions: Versions, control: Arc<Control>, cx: &mut Context<Self>) -> Task<()> {
        let data = self.data.clone();
        cx.spawn(async move |this, cx| {
            let found = versions.compare(data, control, cx).await;
            // The view is gone when the window closes; then nobody waits for this.
            this.update(cx, |this, cx| this.finished(found, cx)).ok();
        })
    }

    fn finished(&mut self, found: Result<Difference, Unread>, cx: &mut Context<Self>) {
        let split = self.split;
        let Some(open) = &mut self.open else {
            return;
        };
        open.stage = match found {
            Ok(Difference::Lines {
                patches,
                notes,
                syntax,
            }) => Stage::Lines(Box::new(Lines {
                text: diff_lines(&patches.near, syntax, split, cx),
                patches,
                syntax,
                notes,
                whole: false,
            })),
            Ok(other) => screens::note(&other, &open.versions),
            Err(error) => {
                tracing::warn!(%error, "the versions cannot be compared");
                Stage::Failed(screens::unread(&error))
            }
        };
        // The keyboard scrolls the lines once they are there.
        self.opening |= matches!(open.stage, Stage::Lines(_));
        cx.notify();
    }

    fn retry(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(open) = self.open.take() else {
            return;
        };
        self.show(open.versions, open.opener, cx);
        // The button that was pressed is gone.
        self.focus.focus(window, cx);
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(open) = self.open.take() {
            open.control.cancel();
        }
        self.opening = false;
        if let Some(back) = self.back.take() {
            back.focus(window, cx);
        }
        cx.notify();
    }

    /// Moves the keyboard into the view, and into the lines where there are some.
    fn take_keyboard(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !std::mem::take(&mut self.opening) {
            return;
        }
        if self.back.is_none() {
            self.back = window.focused(cx);
        }
        let focus = match self.open.as_ref().map(|open| &open.stage) {
            Some(Stage::Lines(lines)) => diff_focus(&lines.text, cx),
            _ => self.focus.clone(),
        };
        // After this frame, so that there is something to take it.
        window.defer(cx, move |window, cx| focus.focus(window, cx));
    }

    /// Closes and asks for the version on screen to be restored.
    fn restore(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.close(window, cx);
        cx.emit(RestoreShown);
    }

    fn lines(&mut self) -> Option<&mut Lines> {
        match &mut self.open.as_mut()?.stage {
            Stage::Lines(lines) => Some(lines),
            _ => None,
        }
    }

    fn step(&mut self, forward: bool, cx: &mut Context<Self>) {
        if let Some(lines) = self.lines() {
            step_change(&lines.text, forward, cx);
        }
    }

    fn put_side_by_side(&mut self, split: bool, cx: &mut Context<Self>) {
        self.split = split;
        if let Some(lines) = self.lines() {
            set_split(&lines.text, split, cx);
        }
        cx.notify();
    }

    fn toggle_whole(&mut self, cx: &mut Context<Self>) {
        if let Some(lines) = self.lines() {
            lines.whole = !lines.whole;
            let patch = if lines.whole {
                &lines.patches.whole
            } else {
                &lines.patches.near
            };
            set_patch(&lines.text, patch, lines.syntax, cx);
        }
        cx.notify();
    }

    fn key(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        if event.keystroke.key == "f3" {
            cx.stop_propagation();
            self.step(!event.keystroke.modifiers.shift, cx);
        }
    }

    /// The icon of the title line, or the way back to the comparison.
    fn leading(open: &Open, cx: &mut Context<Self>) -> AnyElement {
        if open.opener != Opener::Comparison {
            let muted = theme::current(cx).colors.muted;
            return icon("diff", muted).into_any_element();
        }
        let back = cx.listener(|this, _, window, cx| this.close(window, cx));
        IconButton::new("diff-back", "back", strings::BACK_TO_COMPARISON, back).into_any_element()
    }
}

impl Render for DiffView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.take_keyboard(window, cx);
        let Some(open) = &self.open else {
            return div();
        };
        let view = cx.entity();
        let close = move |window: &mut Window, cx: &mut App| {
            view.update(cx, |this, cx| this.close(window, cx));
        };
        let (leading, body) = (Self::leading(open, cx), Self::body(open, cx));
        let frame = EditorFrame::new(
            &self.focus,
            leading,
            open.versions.name.clone(),
            open.versions.place.clone(),
            body,
            close,
        )
        .tools(self.tools(open, cx))
        .footer(Self::footer(open, cx));
        div()
            .absolute()
            .inset_0()
            .on_key_down(cx.listener(Self::key))
            .child(frame)
    }
}
