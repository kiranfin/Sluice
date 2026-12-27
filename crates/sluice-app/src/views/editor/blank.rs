//! The pages without a text: on its way, not there, not text, or too large to be fetched.

use gpui_kit::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement, ParentElement,
    SharedString, Styled as _, base::TestSupportExt as _, div, px, relative,
};

use super::EditorView;
use crate::{
    components::{ActionButton, ButtonKind, Dialog, icon, progress_bar},
    format,
    model::{Doc, Edits, TooLargeFile},
    strings, theme,
};

/// Wide enough for the three buttons about a file that is too large.
const REFUSAL_WIDTH: f32 = 500.;

impl EditorView {
    /// The page of a file that only `sudo` may read.
    pub(super) fn denied(doc: Doc, cx: &Context<Self>) -> AnyElement {
        let id = doc.id();
        let again = ActionButton::new("editor-retry", strings::EDITOR_RETRY, ButtonKind::Secondary)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.edits.update(cx, |edits, cx| edits.reload(id, cx));
            }));
        let look = (
            "editor-open-root",
            strings::OPEN_AS_ROOT.get(),
            ButtonKind::Primary,
        );
        let root = Self::root_button(look, id, cx);
        let color = theme::current(cx).colors.muted;
        middle("editor-denied", cx)
            .child(icon("lock", color).size(px(28.)))
            .child(heading(strings::not_loaded_title(doc.name()), cx))
            .child(sentence(strings::DENIED.into()))
            .child(buttons([again, root]))
            .into_any_element()
    }

    pub(super) fn loading(doc: Doc, cx: &Context<Self>) -> AnyElement {
        // A file of this PC is read in one go.
        let (done, total) = match doc {
            Doc::Server(edit) => edit.control.progress(),
            Doc::Local(_) => (0, 0),
        };
        // Precision is irrelevant for the width of a bar.
        #[allow(clippy::cast_precision_loss)]
        let share = done as f32 / total.max(1) as f32;
        let id = doc.id();
        let cancel = ActionButton::new("editor-cancel", strings::CANCEL, ButtonKind::Secondary)
            .on_click(cx.listener(move |this, _, _, cx| this.end(id, cx)));
        middle("editor-loading", cx)
            .child(strings::loading(doc.name()))
            .child(progress_bar(share, cx))
            .child(cancel)
            .into_any_element()
    }

    pub(super) fn unloaded(doc: Doc, reason: SharedString, cx: &Context<Self>) -> AnyElement {
        let id = doc.id();
        let again = ActionButton::new("editor-retry", strings::EDITOR_RETRY, ButtonKind::Primary)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.edits.update(cx, |edits, cx| edits.reload(id, cx));
            }));
        let close = ActionButton::new("editor-cancel", strings::CLOSE, ButtonKind::Secondary)
            .on_click(cx.listener(move |this, _, window, cx| this.close(id, window, cx)));
        let color = theme::current(cx).colors.bad;
        middle("editor-unloaded", cx)
            .child(icon("warn", color).size(px(28.)))
            .child(heading(strings::not_loaded_title(doc.name()), cx))
            .child(sentence(reason))
            .child(buttons([again, close]))
            .into_any_element()
    }

    pub(super) fn not_text(doc: Doc, cx: &Context<Self>) -> AnyElement {
        let id = doc.id();
        // A file of this PC is already where a download would put it.
        let local = matches!(doc, Doc::Local(_));
        let download = (!local).then(|| {
            ActionButton::new(
                "editor-download",
                strings::EDITOR_DOWNLOAD,
                ButtonKind::Primary,
            )
            .on_click(cx.listener(|this, _, _, cx| this.download(cx)))
        });
        let kind = if local {
            ButtonKind::Primary
        } else {
            ButtonKind::Secondary
        };
        let outside = ActionButton::new("editor-outside", strings::EDITOR_OUTSIDE, kind).on_click(
            cx.listener(move |this, _, _, cx| {
                this.edits.update(cx, |edits, cx| edits.hand_over(id, cx));
            }),
        );
        let body = if local {
            strings::NOT_TEXT_HERE_BODY
        } else {
            strings::NOT_TEXT_BODY
        };
        let color = theme::current(cx).colors.muted;
        middle("editor-not-text", cx)
            .child(icon("text", color).size(px(28.)))
            .child(heading(strings::not_text_title(doc.name()), cx))
            .child(sentence(body.into()))
            .child(buttons(download.into_iter().chain([outside])))
            .into_any_element()
    }

    /// The question about a file above the size limit.
    pub(super) fn too_large(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let file = self.edits.read(cx).too_large()?;
        let title = strings::too_large_title(file.name());
        let body = strings::too_large_body(&format::size(file.size));
        let local = matches!(file.file, TooLargeFile::Local(_));
        let download = (!local).then(|| {
            ActionButton::new(
                "dialog-confirm",
                strings::EDITOR_DOWNLOAD,
                ButtonKind::Primary,
            )
            .on_click(cx.listener(|this, _, _, cx| this.download(cx)))
        });
        let kind = if local {
            ButtonKind::Primary
        } else {
            ButtonKind::Secondary
        };
        let outside = ActionButton::new("editor-outside", strings::EDITOR_OUTSIDE, kind).on_click(
            cx.listener(|this, _, _, cx| {
                this.edits.update(cx, Edits::open_too_large_outside);
            }),
        );
        let cancel = ActionButton::new("dialog-cancel", strings::CANCEL, ButtonKind::Secondary)
            .on_click(cx.listener(|this, _, _, cx| this.dismiss(cx)));
        let muted = theme::current(cx).colors.muted;
        let view = cx.entity();
        let dialog = Dialog::new(title, &self.focus, move |_, cx| {
            view.update(cx, EditorView::dismiss);
        });
        let dialog = dialog
            .width(REFUSAL_WIDTH)
            .child(div().text_color(muted).child(body))
            .buttons(download.into_iter().chain([outside, cancel]));
        Some(dialog.into_any_element())
    }

    fn dismiss(&mut self, cx: &mut Context<Self>) {
        self.edits.update(cx, Edits::dismiss_too_large);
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

fn buttons(buttons: impl IntoIterator<Item = ActionButton>) -> AnyElement {
    div()
        .flex()
        .flex_wrap()
        .justify_center()
        .gap(px(8.))
        .mt(px(4.))
        .children(buttons)
        .into_any_element()
}
