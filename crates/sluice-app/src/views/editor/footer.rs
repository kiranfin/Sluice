//! The line below the text: where the cursor is, what the file is and what became of the
//! last save.

use gpui_kit::{
    AnyElement, Context, InteractiveElement as _, IntoElement as _, ParentElement as _,
    SharedString, Styled as _, base::TestSupportExt as _, div, px,
};
use jiff::tz::TimeZone;
use sluice_core::{Encoding, Language, LineEnding, Opening, TextFile};

use super::{EditorView, Open};
use crate::{
    components::{ActionButton, ButtonKind},
    format,
    model::{Edit, EditState, Page},
    strings, theme,
};

/// The second button keeps this width, so that it does not jump when its words change.
const CLOSE_WIDTH: f32 = 190.;

impl EditorView {
    /// The parts of the footer; a page without text has none.
    pub(super) fn footer(open: &Open, edit: &Edit, cx: &Context<Self>) -> Vec<AnyElement> {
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
        let mut parts = vec![
            part("editor-position", position.into()),
            part("editor-type", type_of(edit.name(), file).into()),
            part("editor-encoding", encoding(file.format.encoding).into()),
            part("editor-line-end", line_end(file.format.line_ending).into()),
            part("editor-size", format::size(bytes).into()),
        ];
        parts.push(Self::save_state(open, edit, cx));
        parts.extend(Self::buttons(open, edit, cx));
        parts
    }

    fn save_state(open: &Open, edit: &Edit, cx: &Context<Self>) -> AnyElement {
        let dirty = open.code.as_ref().is_some_and(|code| code.dirty);
        let c = &theme::current(cx).colors;
        let (text, color): (String, _) = match &edit.state {
            EditState::Uploading => (strings::SENDING.into(), c.muted),
            _ if open.trouble.is_some() => {
                let trouble = open.trouble.clone().unwrap_or_default();
                (trouble.to_string(), c.bad)
            }
            EditState::Failed(reason) => (strings::not_sent(reason), c.bad),
            EditState::Held => (strings::NOT_SENT.into(), c.bad),
            _ if dirty => (strings::UNSAVED.into(), c.muted),
            _ => match edit.uploaded_at {
                Some(at) => {
                    let when = format::clock(at, &TimeZone::system());
                    (strings::sent_at(&when), c.muted)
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
        let dirty = open.code.as_ref().is_some_and(|code| code.dirty);
        let stuck = matches!(edit.state, EditState::Failed(_) | EditState::Held);
        let can_save = (dirty || stuck) && edit.state != EditState::Uploading;
        let save = ActionButton::new("editor-save", strings::SAVE, ButtonKind::Primary)
            .enabled(can_save)
            .on_click(cx.listener(|this, _, window, cx| this.save(window, cx)));
        let label = if dirty {
            strings::SAVE_AND_CLOSE
        } else {
            strings::CLOSE
        };
        let end = ActionButton::new("editor-end", label, ButtonKind::Secondary).on_click(
            cx.listener(move |this, _, window, cx| {
                if dirty {
                    this.save_and_close(window, cx);
                } else {
                    this.close(cx);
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

/// The name of the file type, or that a long text has no colors.
fn type_of(name: &str, file: &TextFile) -> &'static str {
    if Opening::of(file.text.len() as u64) != Opening::Colored {
        return strings::NO_COLORS;
    }
    let first = file.text.lines().next().unwrap_or_default();
    Language::of(name, first).name
}

fn encoding(encoding: Encoding) -> &'static str {
    match encoding {
        Encoding::Utf8 => "UTF-8",
        Encoding::Utf8Bom => "UTF-8 mit BOM",
        Encoding::Utf16Le => "UTF-16 LE",
        Encoding::Utf16Be => "UTF-16 BE",
        Encoding::Windows1252 => "Windows-1252",
    }
}

fn line_end(ending: LineEnding) -> &'static str {
    match ending {
        LineEnding::Lf => "LF",
        LineEnding::Crlf => "CRLF",
        LineEnding::Mixed => "LF und CRLF",
    }
}
