//! What the dialog shows: the text, or why there is none.

use gpui_kit::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement, ParentElement,
    SharedString, Styled as _, base::TestSupportExt as _, div, px, relative,
};
use sluice_core::{FileKind, Opening};

use super::EditorView;
use crate::{
    components::{
        ActionButton, ButtonKind, CodeEditor, Dialog, EditorFrame, file_icon, icon, progress_bar,
        strip,
    },
    format,
    model::{Edit, EditState, Edits, Page},
    strings, theme,
};

/// Wide enough for the three buttons about a file that is too large.
const REFUSAL_WIDTH: f32 = 500.;

impl EditorView {
    /// The editor of the edit on screen.
    pub(super) fn dialog(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let open = self.open.as_ref()?;
        let edit = self.edits.read(cx).item(open.id)?;
        let name = edit.name().to_owned();
        let folder = edit.remote.parent();
        let place = match folder {
            Some(folder) => format!("{}, {}", edit.server_name, folder.as_str()),
            None => edit.server_name.clone(),
        };
        let marked = open.code.as_ref().is_some_and(|code| code.dirty);
        let body = self.body(edit, cx);
        let footer = self.footer(open, edit, cx);
        let view = cx.entity();
        let kind = file_icon(FileKind::of(&name, false), cx);
        let frame = EditorFrame::new(&self.focus, kind, name, place, body, move |window, cx| {
            view.update(cx, |this, cx| this.close(window, cx));
        });
        let tools = self.tools(cx);
        let frame = frame.marked(marked).tools(tools).footer(footer);
        Some(frame.into_any_element())
    }

    fn body(&self, edit: &Edit, cx: &Context<Self>) -> AnyElement {
        match edit.page() {
            Some(Page::Loading) | None => Self::loading(edit, cx),
            Some(Page::Unloaded(reason)) => Self::unloaded(edit, reason.clone(), cx),
            Some(Page::Denied) => Self::denied(edit, cx),
            Some(Page::NotText) => Self::not_text(edit, cx),
            Some(Page::Text(file)) => {
                let large = Opening::of(file.text.len() as u64) != Opening::Colored;
                self.text(edit, large, cx)
            }
        }
    }

    /// The bar above the text after an upload that did not arrive.
    fn not_sent(edit: &Edit, cx: &Context<Self>) -> Option<AnyElement> {
        let id = edit.id;
        let (reason, button) = match &edit.state {
            EditState::Failed(reason) => {
                let again = ActionButton::new(
                    "editor-resend",
                    strings::EDITOR_RETRY,
                    ButtonKind::Secondary,
                );
                let again = again.on_click(cx.listener(move |this, _, window, cx| {
                    this.edits.update(cx, |edits, cx| edits.upload(id, cx));
                    this.take_keyboard(window, cx);
                }));
                (reason.to_string(), again)
            }
            EditState::AwaitsRoot => {
                let look = (
                    "editor-save-root",
                    strings::SAVE_AS_ROOT,
                    ButtonKind::Secondary,
                );
                let root = Self::root_button(look, id, cx);
                (strings::DENIED.to_owned(), root)
            }
            _ => return None,
        };
        let bar = strip(
            strings::not_sent(&reason),
            Some(button.into_any_element()),
            cx,
        );
        Some(div().p(px(6.)).child(bar).into_any_element())
    }

    /// The button that goes on with `sudo`.
    fn root_button(
        (button, label, kind): (&'static str, &'static str, ButtonKind),
        id: u64,
        cx: &Context<Self>,
    ) -> ActionButton {
        ActionButton::new(button, label, kind)
            .icon("lock")
            .on_click(cx.listener(move |this, _, window, cx| {
                this.edits.update(cx, |edits, cx| edits.use_root(id, cx));
                this.take_keyboard(window, cx);
            }))
    }

    /// The page of a file that only `sudo` may read.
    fn denied(edit: &Edit, cx: &Context<Self>) -> AnyElement {
        let id = edit.id;
        let again = ActionButton::new("editor-retry", strings::EDITOR_RETRY, ButtonKind::Secondary)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.edits.update(cx, |edits, cx| edits.reload(id, cx));
            }));
        let look = (
            "editor-open-root",
            strings::OPEN_AS_ROOT,
            ButtonKind::Primary,
        );
        let root = Self::root_button(look, id, cx);
        let color = theme::current(cx).colors.muted;
        middle("editor-denied", cx)
            .child(icon("lock", color).size(px(28.)))
            .child(heading(strings::not_loaded_title(edit.name()), cx))
            .child(sentence(strings::DENIED.into()))
            .child(buttons([again, root]))
            .into_any_element()
    }

    fn text(&self, edit: &Edit, large: bool, cx: &Context<Self>) -> AnyElement {
        let code = self.open.as_ref().and_then(|open| open.code.as_ref());
        let c = &theme::current(cx).colors;
        let note = large.then(|| {
            div()
                .flex_shrink_0()
                .flex()
                .items_center()
                .gap(px(10.))
                .px(px(14.))
                .py(px(8.))
                .bg(c.control)
                .child(icon("warn", c.status_changed))
                .child(strings::NO_COLORS_NOTE)
        });
        let size = self.catalog.read(cx).settings().editor_font_size;
        let size = px(f32::from(size.pixels()));
        let editor = code.map(|code| CodeEditor::new(&code.state).text_size(size));
        div()
            .size_full()
            .flex()
            .flex_col()
            .children(Self::not_sent(edit, cx))
            .children(note)
            .children(self.search_bar(cx))
            .child(div().flex_1().min_h_0().py(px(6.)).children(editor))
            .into_any_element()
    }

    fn loading(edit: &Edit, cx: &Context<Self>) -> AnyElement {
        let (done, total) = edit.control.progress();
        // Precision is irrelevant for the width of a bar.
        #[allow(clippy::cast_precision_loss)]
        let share = done as f32 / total.max(1) as f32;
        let id = edit.id;
        let cancel = ActionButton::new("editor-cancel", strings::CANCEL, ButtonKind::Secondary)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.edits.update(cx, |edits, cx| edits.finish(id, cx));
            }));
        middle("editor-loading", cx)
            .child(strings::loading(edit.name()))
            .child(progress_bar(share, cx))
            .child(cancel)
            .into_any_element()
    }

    fn unloaded(edit: &Edit, reason: SharedString, cx: &Context<Self>) -> AnyElement {
        let id = edit.id;
        let again = ActionButton::new("editor-retry", strings::EDITOR_RETRY, ButtonKind::Primary)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.edits.update(cx, |edits, cx| edits.reload(id, cx));
            }));
        let close = ActionButton::new("editor-cancel", strings::CLOSE, ButtonKind::Secondary)
            .on_click(cx.listener(|this, _, window, cx| this.close(window, cx)));
        let color = theme::current(cx).colors.bad;
        middle("editor-unloaded", cx)
            .child(icon("warn", color).size(px(28.)))
            .child(heading(strings::not_loaded_title(edit.name()), cx))
            .child(sentence(reason))
            .child(buttons([again, close]))
            .into_any_element()
    }

    fn not_text(edit: &Edit, cx: &Context<Self>) -> AnyElement {
        let id = edit.id;
        let download = ActionButton::new(
            "editor-download",
            strings::EDITOR_DOWNLOAD,
            ButtonKind::Primary,
        )
        .on_click(cx.listener(|this, _, _, cx| this.download(cx)));
        let outside = ActionButton::new(
            "editor-outside",
            strings::EDITOR_OUTSIDE,
            ButtonKind::Secondary,
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            this.edits.update(cx, |edits, cx| edits.hand_over(id, cx));
        }));
        let color = theme::current(cx).colors.muted;
        middle("editor-not-text", cx)
            .child(icon("text", color).size(px(28.)))
            .child(heading(strings::not_text_title(edit.name()), cx))
            .child(sentence(strings::NOT_TEXT_BODY.into()))
            .child(buttons([download, outside]))
            .into_any_element()
    }

    /// The question about a file above the size limit.
    pub(super) fn too_large(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let file = self.edits.read(cx).too_large()?;
        let title = strings::too_large_title(file.remote.name());
        let body = strings::too_large_body(&format::size(file.size));
        let download = ActionButton::new(
            "dialog-confirm",
            strings::EDITOR_DOWNLOAD,
            ButtonKind::Primary,
        )
        .on_click(cx.listener(|this, _, _, cx| this.download(cx)));
        let outside = ActionButton::new(
            "editor-outside",
            strings::EDITOR_OUTSIDE,
            ButtonKind::Secondary,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.edits.update(cx, Edits::open_too_large_outside);
        }));
        let cancel = ActionButton::new("dialog-cancel", strings::CANCEL, ButtonKind::Secondary)
            .on_click(cx.listener(|this, _, window, cx| this.close(window, cx)));
        let muted = theme::current(cx).colors.muted;
        let view = cx.entity();
        let dialog = Dialog::new(title, &self.focus, move |window, cx| {
            view.update(cx, |this, cx| this.close(window, cx));
        });
        let dialog = dialog
            .width(REFUSAL_WIDTH)
            .child(div().text_color(muted).child(body))
            .buttons([download, outside, cancel]);
        Some(dialog.into_any_element())
    }
}

/// A page without text, everything in the middle.
fn middle(id: &'static str, cx: &Context<EditorView>) -> impl ParentElement + IntoElement {
    let muted = theme::current(cx).colors.muted;
    div()
        .id(id)
        .test_support()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(12.))
        .p(px(20.))
        .text_color(muted)
}

fn heading(text: String, cx: &Context<EditorView>) -> AnyElement {
    div()
        .text_color(theme::current(cx).colors.text)
        .text_size(px(15.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(text)
        .into_any_element()
}

fn sentence(text: SharedString) -> AnyElement {
    div()
        .max_w(relative(0.6))
        .text_center()
        .child(text)
        .into_any_element()
}

fn buttons(buttons: [ActionButton; 2]) -> AnyElement {
    div()
        .flex()
        .flex_wrap()
        .justify_center()
        .gap(px(8.))
        .mt(px(4.))
        .children(buttons)
        .into_any_element()
}
