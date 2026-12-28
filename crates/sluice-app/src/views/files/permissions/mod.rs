//! The dialog for the rights of what is picked on the server.

mod draw;

use std::{sync::Arc, time::Duration};

use gpui_kit::{Context, Entity, EventEmitter, FocusHandle, Subscription, Task, Window};
use sluice_core::{CommonMode, Entry, EntryKind, ModeChange, RemotePath, octal};
use sluice_remote::{Inside, ModeJob, ModeRun};

use crate::{
    components::{FieldEvent, FieldState, Tick, field_state},
    strings,
};

/// What folders and files inside get unless the user says otherwise.
const INSIDE: [&str; 2] = ["755", "644"];
/// How often the progress of a running change is drawn.
const TICK: Duration = Duration::from_millis(100);

/// What the dialog asks of the file view.
pub(super) enum PermissionsEvent {
    /// Make this change and keep the dialog until it is done.
    Apply(ModeJob, Arc<ModeRun>),
    /// Nothing was started; close the dialog.
    Close,
}

/// What is ticked and typed, until it is applied.
pub(super) struct PermissionsView {
    folder: RemotePath,
    entries: Vec<Entry>,
    /// The rights the picked entries have, links left aside.
    common: CommonMode,
    change: ModeChange,
    /// Whether the content of the picked folders changes too.
    inner: bool,
    number: Entity<FieldState>,
    inside: [Entity<FieldState>; 2],
    run: Option<Arc<ModeRun>>,
    focus: FocusHandle,
    _fields: [Subscription; 3],
    ticking: Option<Task<()>>,
}

impl EventEmitter<PermissionsEvent> for PermissionsView {}

impl PermissionsView {
    pub(super) fn new(
        folder: RemotePath,
        entries: Vec<Entry>,
        focus: FocusHandle,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let kept = entries.iter().filter(|entry| !entry.link);
        let common = CommonMode::of(kept.map(|entry| entry.permissions));
        let number = field_state(strings::MIXED, false, window, cx);
        let inside = INSIDE.map(|value| {
            let field = field_state("", false, window, cx);
            field.update(cx, |field, cx| field.set_value(value, window, cx));
            field
        });
        let fields = Self::listen([&number, &inside[0], &inside[1]], window, cx);
        let this = Self {
            folder,
            entries,
            common,
            change: ModeChange::default(),
            inner: false,
            number,
            inside,
            run: None,
            focus,
            _fields: fields,
            ticking: None,
        };
        this.show_number(window, cx);
        this
    }

    /// Enter applies from every field; what is typed counts at once.
    fn listen(
        fields: [&Entity<FieldState>; 3],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> [Subscription; 3] {
        fields.map(|field| {
            cx.subscribe_in(field, window, |this, field, event, _, cx| match event {
                FieldEvent::Change if *field == this.number => this.typed(cx),
                FieldEvent::Change => cx.notify(),
                FieldEvent::PressEnter { .. } => this.apply(cx),
                _ => {}
            })
        })
    }

    fn folders(&self) -> usize {
        let folders = self.entries.iter();
        folders
            .filter(|entry| entry.kind == EntryKind::Folder && !entry.link)
            .count()
    }

    /// The boxes, row by row.
    fn ticks(&self) -> [Tick; 9] {
        let stands = self.common.changed(self.change);
        std::array::from_fn(|index| {
            let bit = 0o400 >> index;
            if stands.mixed & bit != 0 {
                Tick::Partly
            } else {
                Tick::of(stands.on & bit != 0)
            }
        })
    }

    /// A click on a box: a line or an empty box becomes ticked, a tick is taken away.
    fn tick(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.run.is_some() {
            return;
        }
        let on = self.ticks()[index] != Tick::On;
        self.change.switch(0o400 >> index, on);
        self.show_number(window, cx);
        cx.notify();
    }

    fn show_number(&self, window: &mut Window, cx: &mut Context<Self>) {
        let mode = self.common.changed(self.change).mode();
        let text = mode.map_or_else(String::new, octal);
        self.number
            .update(cx, |field, cx| field.set_value(text, window, cx));
    }

    /// Takes over a typed number once it is one.
    fn typed(&mut self, cx: &mut Context<Self>) {
        let text = self.number.read(cx).value();
        if text.is_empty() {
            self.change = ModeChange::default();
        } else if let Some(change) = ModeChange::from_octal(&text) {
            self.change = change;
        }
        cx.notify();
    }

    fn number_is_wrong(&self, cx: &gpui_kit::App) -> bool {
        let text = self.number.read(cx).value();
        !text.is_empty() && ModeChange::from_octal(&text).is_none()
    }

    /// What the content shall get, if the two fields say it.
    fn inside_change(&self, cx: &gpui_kit::App) -> Option<Inside> {
        let [folders, files] = self
            .inside
            .each_ref()
            .map(|field| ModeChange::from_octal(&field.read(cx).value()));
        Some(Inside {
            folders: folders?,
            files: files?,
        })
    }

    /// The change to make, if there is one and everything typed can be used.
    fn job(&self, cx: &gpui_kit::App) -> Option<ModeJob> {
        if self.run.is_some() || self.number_is_wrong(cx) {
            return None;
        }
        let inside = if self.inner {
            Some(self.inside_change(cx)?)
        } else {
            None
        };
        if inside.is_none() && self.change == ModeChange::default() {
            return None;
        }
        let names = self.entries.iter().map(|entry| entry.name.clone());
        Some(ModeJob {
            folder: self.folder.clone(),
            names: names.collect(),
            picked: self.change,
            inside,
        })
    }

    fn apply(&mut self, cx: &mut Context<Self>) {
        let Some(job) = self.job(cx) else {
            return;
        };
        let run = Arc::new(ModeRun::default());
        self.run = Some(run.clone());
        self.ticking = Some(cx.spawn(async move |this, cx| {
            // The view is gone once the change is done.
            while this.update(cx, |_, cx| cx.notify()).is_ok() {
                cx.background_executor().timer(TICK).await;
            }
        }));
        cx.emit(PermissionsEvent::Apply(job, run));
        cx.notify();
    }

    /// Stops a running change, or closes the dialog.
    pub(super) fn cancel(&mut self, cx: &mut Context<Self>) {
        match &self.run {
            Some(run) => run.cancel(),
            None => cx.emit(PermissionsEvent::Close),
        }
    }
}
