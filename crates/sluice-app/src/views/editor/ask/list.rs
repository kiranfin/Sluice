//! The files the question about closing all of them is about.

use gpui_kit::{
    AnyElement, Context, InteractiveElement as _, IntoElement as _, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, base::TestSupportExt as _, div, px,
};
use sluice_core::FileKind;

use super::super::{EditorView, tabs::place};
use crate::{
    components::{file_icon, live_chip},
    theme,
};

/// Beyond this the list scrolls, so that the buttons stay on screen.
const HEIGHT: f32 = 240.;

impl EditorView {
    pub(super) fn unsaved_list(&self, cx: &Context<Self>) -> AnyElement {
        let muted = theme::current(cx).colors.muted;
        let wanted = self.needing_word(cx);
        let edits = self.edits.read(cx);
        let rows = self
            .titles(cx)
            .into_iter()
            .filter(|(id, _)| wanted.contains(id))
            .filter_map(|(id, title)| {
                let edit = edits.item(id)?;
                let chip = self
                    .is_live(edit, cx)
                    .then(|| live_chip("closing-live", cx));
                let row = div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .py(px(4.))
                    .child(file_icon(FileKind::of(edit.name(), false), cx).size(px(14.)))
                    .child(div().flex_shrink_0().child(title))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_color(muted)
                            .child(place(edit)),
                    )
                    .children(chip);
                Some(row)
            });
        div()
            .id("closing-files")
            .test_support()
            .max_h(px(HEIGHT))
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .children(rows)
            .into_any_element()
    }
}
