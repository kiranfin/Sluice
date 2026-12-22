//! One side of the file view: heading, path, sort headings and the list.

use std::ops::Range;

use gpui_kit::{
    AnyElement, ClickEvent, Context, Entity, FocusHandle, InteractiveElement as _, IntoElement,
    KeyDownEvent, ParentElement as _, PathPromptOptions, Render, SharedString, Styled as _, Window,
    div, px,
};
use jiff::tz::TimeZone;
use sluice_core::{Entry, EntryKind, FileKind};

use crate::{
    components::{
        ActionButton, ButtonKind, ColumnHeader, FileEntry, FileRow, file_list, notice, panel,
        path_bar,
    },
    format,
    model::{Column, Listing, Phase, Place, Session, Source},
    strings,
};

/// Which of the two columns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Side {
    Local,
    Remote,
}

impl Side {
    fn list_id(self) -> &'static str {
        match self {
            Self::Local => "local-files",
            Self::Remote => "remote-files",
        }
    }
}

pub(super) struct ColumnView {
    side: Side,
    model: Entity<Column>,
    session: Entity<Session>,
    focus: FocusHandle,
}

impl ColumnView {
    pub(super) fn new(
        side: Side,
        model: Entity<Column>,
        session: Entity<Session>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&model, |_, _, cx| cx.notify()).detach();
        Self {
            side,
            model,
            session,
            focus: cx.focus_handle(),
        }
    }

    pub(super) fn model(&self) -> Entity<Column> {
        self.model.clone()
    }

    fn steps(&self, cx: &Context<Self>) -> Vec<SharedString> {
        match self.model.read(cx).place() {
            Some(Place::Local(folder)) => folder
                .components()
                .filter(|part| part.as_os_str() != r"\")
                .map(|part| part.as_os_str().to_string_lossy().into_owned().into())
                .collect(),
            Some(Place::Remote(folder)) => std::iter::once("/".into())
                .chain(
                    folder
                        .parts()
                        .into_iter()
                        .map(|part| part.to_owned().into()),
                )
                .collect(),
            None => Vec::new(),
        }
    }

    /// Opens the folder that step number `index` of the path bar stands for.
    fn jump(&mut self, index: usize, cx: &mut Context<Self>) {
        let place = match self.model.read(cx).place() {
            Some(Place::Local(folder)) => {
                let depth = self.steps(cx).len();
                let up = depth.saturating_sub(index + 1);
                folder
                    .ancestors()
                    .nth(up)
                    .map(|path| Place::Local(path.to_owned()))
            }
            Some(Place::Remote(folder)) => Some(Place::Remote(folder.ancestor(index))),
            None => None,
        };
        if let Some(place) = place {
            self.model.update(cx, |column, cx| column.open(place, cx));
        }
    }

    fn choose_folder(cx: &mut Context<Self>) {
        let picked = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: None,
        });
        cx.spawn(async move |this, cx| {
            // Cancelling the dialog is not an error.
            let Ok(Ok(Some(mut paths))) = picked.await else {
                return;
            };
            let Some(folder) = paths.pop() else { return };
            this.update(cx, |this, cx| {
                this.model.update(cx, |column, cx| {
                    column.show(Source::Local, Place::Local(folder), cx);
                });
            })
            .ok();
        })
        .detach();
    }

    fn click(
        &mut self,
        name: &str,
        event: &ClickEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let open = event.is_keyboard() || event.click_count() > 1;
        if open {
            // The clicked row goes away, so the column takes over the keyboard.
            self.focus.focus(window, cx);
        }
        self.model.update(cx, |column, cx| {
            column.select(name, cx);
            if open {
                column.enter(name, cx);
            }
        });
    }

    fn list(&self, cx: &mut Context<Self>) -> AnyElement {
        let column = self.model.read(cx);
        let shown = column.shown();
        let (side, count) = (self.side, shown.len());
        let (now, zone) = (crate::model::now(), TimeZone::system());
        let rows = cx.processor(
            move |this: &mut Self, range: Range<usize>, _, cx: &mut Context<Self>| {
                let selected = this.model.read(cx).selected().map(str::to_owned);
                range
                    .filter_map(|index| {
                        let entry = shown.get(index)?;
                        let chosen = selected.as_deref() == Some(entry.name.as_str());
                        let name = entry.name.clone();
                        let click = cx.listener(move |this: &mut Self, event, window, cx| {
                            this.click(&name, event, window, cx);
                        });
                        let row = row(entry, now, &zone);
                        Some(FileRow::new((side.list_id(), index), row, chosen, click))
                    })
                    .collect()
            },
        );
        file_list(side.list_id(), count, &column.scroll, rows)
    }

    fn body(&self, cx: &mut Context<Self>) -> AnyElement {
        match self.model.read(cx).listing().clone() {
            Listing::Idle => notice(strings::NOT_CONNECTED, false, None, cx),
            Listing::Loading => {
                let text = match self.session.read(cx).phase() {
                    Phase::Connecting if self.side == Side::Remote => strings::CONNECTING,
                    _ => strings::LOADING,
                };
                notice(text, false, None, cx)
            }
            Listing::Failed(message) => {
                let retry = self.retry(cx);
                notice(message, true, Some(retry), cx)
            }
            Listing::Ready if self.model.read(cx).shown().is_empty() => {
                notice(strings::EMPTY_FOLDER, false, None, cx)
            }
            Listing::Ready => self.list(cx),
        }
    }

    /// Reads the folder again, or connects again when the connection is gone.
    fn retry(&self, cx: &mut Context<Self>) -> AnyElement {
        let lost = self.side == Side::Remote && self.lost_connection(cx);
        let label = if lost {
            strings::RECONNECT
        } else {
            strings::RETRY
        };
        ActionButton::new((self.side.list_id(), 0_usize), label, ButtonKind::Subtle)
            .on_click(cx.listener(move |this, _, _, cx| {
                if !lost {
                    return this.model.update(cx, Column::reload);
                }
                this.session.update(cx, |session, cx| {
                    if let Some(id) = session.server(cx).map(|server| server.id.clone()) {
                        session.connect(id, cx);
                    }
                });
            }))
            .into_any_element()
    }

    fn lost_connection(&self, cx: &Context<Self>) -> bool {
        match self.session.read(cx).phase() {
            Phase::Failed(_) => true,
            Phase::Connected(_) => matches!(
                self.model.read(cx).listing(),
                Listing::Failed(message) if *message == strings::remote_error(
                    &sluice_remote::RemoteError::Disconnected
                )
            ),
            _ => false,
        }
    }

    fn key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        if event.keystroke.key == "backspace" {
            self.model.update(cx, Column::up);
        }
    }
}

fn row(entry: &Entry, now: i64, zone: &TimeZone) -> FileEntry {
    let is_folder = entry.kind == EntryKind::Folder;
    FileEntry {
        kind: FileKind::of(&entry.name, is_folder),
        name: entry.name.clone().into(),
        size: if is_folder {
            SharedString::default()
        } else {
            format::size(entry.size).into()
        },
        date: entry
            .modified
            .map_or_else(SharedString::default, |modified| {
                format::date(modified, now, zone).into()
            }),
        status: None,
    }
}

impl Render for ColumnView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (id, title) = match self.side {
            Side::Local => ("local", strings::THIS_PC),
            Side::Remote => ("remote", strings::SERVER),
        };
        let choose = (self.side == Side::Local).then(|| {
            ActionButton::new("choose-folder", strings::CHOOSE_FOLDER, ButtonKind::Quiet)
                .on_click(cx.listener(|_, _, _, cx| Self::choose_folder(cx)))
                .into_any_element()
        });
        let view = cx.entity();
        let pick_step = view.clone();
        let steps = self.steps(cx);
        let crumbs = path_bar(
            if self.side == Side::Local {
                "local-path"
            } else {
                "remote-path"
            },
            &steps,
            move |index, _, cx| pick_step.update(cx, |this, cx| this.jump(index, cx)),
            cx,
        );
        let order = self.model.read(cx).sort(cx);
        let header = ColumnHeader::new(
            if self.side == Side::Local {
                "local-sort"
            } else {
                "remote-sort"
            },
            order,
            move |key, _, cx| {
                view.update(cx, |this, cx| {
                    this.model.update(cx, |column, cx| column.sort_by(key, cx));
                });
            },
        );
        let body = div()
            .size_full()
            .flex()
            .flex_col()
            .child(header)
            .child(div().flex_1().min_h_0().child(self.body(cx)));
        div()
            .size_full()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, event, _, cx| this.key(event, cx)))
            .child(panel(
                id,
                title,
                choose,
                div().h(px(22.)).child(crumbs),
                body,
                cx,
            ))
    }
}
