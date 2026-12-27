//! The line below the text: where the cursor is, what the file is and what became of the
//! last save.

use gpui_kit::{
    AnyElement, ClickEvent, Context, InteractiveElement as _, IntoElement as _, ParentElement as _,
    SharedString, Styled as _, base::TestSupportExt as _, div, px,
};
use jiff::tz::TimeZone;

use super::{EditorView, files::Open};
use crate::{
    components::{ActionButton, ButtonKind, TextButton, root_mark},
    format,
    model::{Edit, EditState, Page},
    strings, theme,
};

/// The second button keeps this width, so that it does not jump when its words change.
const CLOSE_WIDTH: f32 = 190.;

impl EditorView {
    /// The parts of the footer; a page without text has none.
    pub(super) fn footer(&self, open: &Open, edit: &Edit, cx: &Context<Self>) -> Vec<AnyElement> {
        let (Some(code), Some(Page::Text(file))) = (&open.code, edit.page()) else {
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
        parts.extend(edit.uses_root().then(|| root_mark("editor-root", cx)));
        parts.push(Self::save_state(open, edit, cx));
        parts.extend(Self::buttons(open, edit, cx));
        parts
    }

    fn save_state(open: &Open, edit: &Edit, cx: &Context<Self>) -> AnyElement {
        let dirty = open.code.as_ref().is_some_and(|code| code.dirty);
        let c = &theme::current(cx).colors;
        let (text, color): (String, _) = match &edit.state {
            EditState::Uploading => (strings::SENDING.into(), c.muted),
            _ if open.trouble.is_some() => (open.trouble.unwrap_or_default().into(), c.bad),
            _ if dirty => (strings::UNSAVED.into(), c.muted),
            // Why is said above the text.
            EditState::Failed(_) | EditState::Held | EditState::AwaitsRoot => {
                (strings::NOT_SENT.into(), c.bad)
            }
            _ => match edit.uploaded_at {
                Some(at) => {
                    let when = format::clock(at, &TimeZone::system());
                    let sent = strings::sent_at(&when);
                    let said = match edit.unkept {
                        Some(why) => format!("{sent}, {}", strings::without_version(why)),
                        None => sent,
                    };
                    (said, c.muted)
                }
                None => (String::new(), c.muted),
            },
        };
        div()
            .id("editor-state")
            .test_support()
            .flex_1()
            .min_w_0()
            .flex()
            .justify_end()
            .px(px(10.))
            .text_color(color)
            .child(div().min_w_0().truncate().child(text))
            .into_any_element()
    }

    fn buttons(open: &Open, edit: &Edit, cx: &Context<Self>) -> [AnyElement; 2] {
        let id = open.id;
        let dirty = open.code.as_ref().is_some_and(|code| code.dirty);
        let stuck = matches!(edit.state, EditState::Failed(_) | EditState::Held);
        let can_save = dirty || stuck;
        let save = ActionButton::new("editor-save", strings::SAVE, ButtonKind::Primary)
            .enabled(can_save)
            .on_click(cx.listener(move |this, _, window, cx| this.save(id, window, cx)));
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
        [save.into_any_element(), end.into_any_element()]
    }
}
