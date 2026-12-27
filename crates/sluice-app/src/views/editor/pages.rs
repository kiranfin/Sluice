//! The editor with the file in front: its frame and its text.

use gpui_kit::{
    AnyElement, Context, InteractiveElement as _, IntoElement as _, ParentElement as _,
    Styled as _, base::TestSupportExt as _, div, px,
};
use sluice_core::Opening;

use super::{EditorView, files::Open};
use crate::{
    components::{
        ActionButton, ButtonKind, CodeEditor, EditorFrame, icon, said, strip, warning_strip,
    },
    model::{Doc, Edit, EditState, Outside, Page},
    strings, theme,
};

impl EditorView {
    /// The editor of the file in front.
    pub(super) fn dialog(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let open = self.front()?;
        let doc = self.edits.read(cx).doc(open.id)?;
        let body = self.body(open, doc, cx);
        let footer = self.footer(open, doc, cx);
        let (close, away) = (cx.entity(), cx.entity());
        let frame = EditorFrame::tabbed(
            &self.focus,
            self.tabs(cx),
            doc.place(),
            body,
            move |window, cx| close.update(cx, |this, cx| this.close_all(window, cx)),
        );
        let frame = frame.away(move |_, cx| away.update(cx, EditorView::put_away));
        Some(
            frame
                .tools(self.tools(cx))
                .footer(footer)
                .into_any_element(),
        )
    }

    fn body(&self, open: &Open, doc: Doc, cx: &Context<Self>) -> AnyElement {
        match doc.page() {
            Some(Page::Loading) | None => Self::loading(doc, cx),
            Some(Page::Unloaded(reason)) => Self::unloaded(doc, reason.clone(), cx),
            Some(Page::Denied) => Self::denied(doc, cx),
            Some(Page::NotText) => Self::not_text(doc, cx),
            Some(Page::Text(file)) => {
                let large = Opening::of(file.text.len() as u64) != Opening::Colored;
                self.text(open, doc, large, cx)
            }
        }
    }

    /// The bar above the text of a file of this PC that is no longer what it was.
    fn outside(doc: Doc, cx: &Context<Self>) -> Option<AnyElement> {
        let Doc::Local(edit) = doc else {
            return None;
        };
        let (id, outside) = (edit.id, edit.outside()?);
        let buttons = matches!(outside, Outside::Changed(..)).then(|| {
            let compare = ActionButton::new(
                "editor-compare",
                strings::COMPARE_OUTSIDE,
                ButtonKind::Secondary,
            )
            .small()
            .on_click(cx.listener(move |this, _, _, cx| this.compare(id, cx)));
            let reload = ActionButton::new("editor-reload", strings::RELOAD, ButtonKind::Secondary)
                .small()
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.reload_outside(id, window, cx);
                }));
            let buttons = div().flex().gap(px(6.)).child(compare).child(reload);
            buttons.into_any_element()
        });
        let warning = warning_strip(Self::outside_words(outside), buttons, cx);
        let bar = div().id("editor-outside-bar").test_support().pt(px(6.));
        Some(bar.child(warning).into_any_element())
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
                    strings::SAVE_AS_ROOT.get(),
                    ButtonKind::Secondary,
                );
                let root = Self::root_button(look, id, cx);
                (strings::DENIED.into(), root)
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
    pub(super) fn root_button(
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

    fn text(&self, open: &Open, doc: Doc, large: bool, cx: &Context<Self>) -> AnyElement {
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
                .child(said(strings::NO_COLORS_NOTE))
        });
        let size = self.catalog.read(cx).settings().editor_font_size;
        let size = px(f32::from(size.pixels()));
        let code = open.code.as_ref();
        let editor = code.map(|code| {
            let catalog = self.catalog.clone();
            CodeEditor::new(&code.state)
                .text_size(size)
                .on_zoom(move |larger, _, cx| {
                    catalog.update(cx, |catalog, cx| {
                        let size = catalog.settings().editor_font_size.step(larger);
                        catalog.change_settings(move |s| s.editor_font_size = size, cx);
                    });
                })
        });
        div()
            .size_full()
            .flex()
            .flex_col()
            .children(match doc {
                Doc::Server(edit) => Self::not_sent(edit, cx),
                Doc::Local(_) => Self::outside(doc, cx),
            })
            .children(note)
            .children(self.search_bar(cx))
            .child(div().flex_1().min_h_0().py(px(6.)).children(editor))
            .into_any_element()
    }
}
