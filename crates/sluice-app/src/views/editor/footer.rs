//! The line below the text: where the cursor is, what the file is and what became of the
//! last save.

use gpui_kit::{
    AnyElement, ClickEvent, Context, InteractiveElement as _, IntoElement, ParentElement as _,
    Rgba, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    base::TestSupportExt as _, div, px,
};
use jiff::tz::TimeZone;

use super::{EditorView, files::Open};
use crate::{
    components::{ActionButton, ButtonKind, TextButton, root_mark},
    format,
    model::{Doc, Edit, EditState, Page},
    strings, theme,
};

/// The second button keeps this width, so that it does not jump when its words change.
const CLOSE_WIDTH: f32 = 190.;

impl EditorView {
    /// The parts of the footer; a page without text has none.
    pub(super) fn footer(&self, open: &Open, doc: Doc, cx: &Context<Self>) -> Vec<AnyElement> {
        let (Some(code), Some(Page::Text(file))) = (&open.code, doc.page()) else {
            return Vec::new();
        };
        let state = code.state.read(cx);
        let cursor = state.cursor_position();
        let bytes = state.text().len() as u64;
        let muted = theme::current(cx).colors.muted;
        let part = |id: &'static str, text: SharedString| {
            div()
                .id(id)
                .test_support()
                .flex_shrink_0()
                .px(px(8.))
                .text_size(px(12.))
                .text_color(muted)
                .child(text)
                .into_any_element()
        };
        let position = strings::cursor_at(cursor.line + 1, cursor.character + 1);
        let jump = cx.listener(|this, _, window, cx| this.open_jump(window, cx));
        let position = TextButton::new("editor-position", position, strings::GO_TO_TIP, jump);
        let kind = match code.language {
            Some(language) => {
                let types = cx.listener(|this, event: &ClickEvent, window, cx| {
                    this.open_types(event.position(), window, cx);
                });
                TextButton::new("editor-type", language.name, strings::FILE_TYPE_TIP, types)
                    .into_any_element()
            }
            None => part("editor-type", strings::NO_COLORS.into()),
        };
        let mut parts = vec![
            div()
                .relative()
                .flex_shrink_0()
                .child(position)
                .children(self.jump_field(cx))
                .into_any_element(),
            kind,
            part(
                "editor-encoding",
                strings::encoding_name(file.format.encoding).into(),
            ),
            part(
                "editor-line-end",
                strings::line_end_name(file.format.line_ending).into(),
            ),
            part("editor-size", format::size(bytes).into()),
        ];
        let root = matches!(doc, Doc::Server(edit) if edit.uses_root());
        parts.extend(root.then(|| root_mark("editor-root", cx)));
        parts.push(Self::save_state(open, doc, cx));
        parts.extend(self.buttons(open, doc, cx));
        parts
    }

    fn save_state(open: &Open, doc: Doc, cx: &Context<Self>) -> AnyElement {
        let dirty = open.code.as_ref().is_some_and(|code| code.dirty);
        let c = &theme::current(cx).colors;
        let (text, color) = match doc {
            _ if open.trouble.is_some() => (open.trouble.unwrap_or_default().into(), c.bad),
            Doc::Server(edit) => Self::sent_state(edit, dirty, cx),
            Doc::Local(edit) if edit.is_writing() => (strings::SAVING.into(), c.muted),
            Doc::Local(edit) => match edit.failed() {
                Some(reason) => (reason.clone(), c.bad),
                None if dirty => (strings::UNSAVED.into(), c.muted),
                None => (edit.said().cloned().unwrap_or_default(), c.muted),
            },
        };
        // Why a file of this PC was not written is said in full, on two lines if it must.
        let in_full = matches!(doc, Doc::Local(edit) if edit.failed().is_some());
        let words = div().min_w_0().child(text.clone());
        let words = if in_full {
            words.text_right()
        } else {
            words.truncate()
        };
        div()
            .id("editor-state")
            .test_support()
            .role(Role::Status)
            .aria_label(text.clone())
            .flex_1()
            .min_w_0()
            .flex()
            .justify_end()
            .px(px(10.))
            .text_color(color)
            .child(words)
            .into_any_element()
    }

    /// What became of the last save of a server file.
    fn sent_state(edit: &Edit, dirty: bool, cx: &Context<Self>) -> (SharedString, Rgba) {
        let c = &theme::current(cx).colors;
        match &edit.state {
            EditState::Uploading => (strings::SENDING.into(), c.muted),
            _ if dirty => (strings::UNSAVED.into(), c.muted),
            // Why is said above the text.
            EditState::Failed(_) | EditState::Held | EditState::AwaitsRoot => {
                (strings::NOT_SENT.into(), c.bad)
            }
            _ => {
                let Some(at) = edit.uploaded_at else {
                    return (SharedString::default(), c.muted);
                };
                let sent = strings::sent_at(&format::clock(at, &TimeZone::system()));
                let said = match edit.unkept {
                    Some(why) => format!("{sent}, {}", strings::without_version(why)),
                    None => sent,
                };
                (said.into(), c.muted)
            }
        }
    }

    fn buttons(&self, open: &Open, doc: Doc, cx: &Context<Self>) -> Vec<AnyElement> {
        let id = open.id;
        let dirty = open.code.as_ref().is_some_and(|code| code.dirty);
        let can_save = dirty || doc.is_stuck();
        let mut save = ActionButton::new("editor-save", strings::SAVE, ButtonKind::Primary)
            .enabled(can_save)
            .on_click(cx.listener(move |this, _, window, cx| this.save(id, window, cx)));
        if matches!(doc, Doc::Local(_)) {
            save = save.tooltip(strings::SAVE_HERE_TIP);
        }
        let upload = self.upload_target(id, cx).map(|target| {
            let tip = strings::save_and_upload_tip(&target.name, target.live);
            ActionButton::new(
                "editor-upload",
                strings::SAVE_AND_UPLOAD,
                ButtonKind::Secondary,
            )
            .live(target.live)
            .tooltip(tip)
            .on_click(cx.listener(move |this, _, window, cx| this.save_and_upload(id, window, cx)))
        });
        let label = if dirty {
            strings::SAVE_AND_CLOSE
        } else {
            strings::CLOSE
        };
        let end = ActionButton::new("editor-end", label, ButtonKind::Secondary).on_click(
            cx.listener(move |this, _, window, cx| {
                if dirty {
                    this.save_and_close(id, window, cx);
                } else {
                    this.close(id, window, cx);
                }
            }),
        );
        let end = div()
            .w(px(CLOSE_WIDTH))
            .flex()
            .flex_col()
            .flex_shrink_0()
            .child(end);
        let mut buttons = vec![save.into_any_element()];
        buttons.extend(upload.map(IntoElement::into_any_element));
        buttons.push(end.into_any_element());
        buttons
    }
}
