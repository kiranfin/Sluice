//! The buttons of the title line and the line below the differences.

use gpui_kit::{
    AnyElement, Context, InteractiveElement as _, IntoElement as _, ParentElement as _,
    Styled as _, base::TestSupportExt as _, div, px,
};

use super::{DiffView, Open, Opener, Stage};
use crate::{
    components::{ActionButton, ButtonKind, IconButton, Segmented, TextButton, tool_separator},
    strings, theme,
};

impl DiffView {
    /// Moving from change to change and how the lines are shown.
    pub(super) fn tools(&self, open: &Open, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Stage::Lines(found) = &open.stage else {
            return Vec::new();
        };
        let view = cx.entity();
        let previous = cx.listener(|this, _, _, cx| this.step(false, cx));
        let next = cx.listener(|this, _, _, cx| this.step(true, cx));
        let shown = Segmented::new(
            "diff-mode",
            &[
                (true, strings::SIDE_BY_SIDE.get()),
                (false, strings::BELOW_EACH_OTHER.get()),
            ],
            self.split,
            move |split, _, cx| view.update(cx, |this, cx| this.put_side_by_side(split, cx)),
        );
        let whole = TextButton::new(
            "diff-whole",
            strings::WHOLE_FILE,
            strings::WHOLE_FILE_HINT,
            cx.listener(|this, _, _, cx| this.toggle_whole(cx)),
        )
        .pressed(found.whole);
        vec![
            IconButton::new("diff-previous", "up", strings::DIFF_PREVIOUS, previous)
                .into_any_element(),
            IconButton::new("diff-next", "down", strings::DIFF_NEXT, next).into_any_element(),
            tool_separator(cx).into_any_element(),
            shown.into_any_element(),
            whole.into_any_element(),
            tool_separator(cx).into_any_element(),
        ]
    }

    pub(super) fn footer(open: &Open, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let summary = match &open.stage {
            Stage::Lines(found) => {
                let patches = &found.patches;
                let (changes, added) = (patches.changes, patches.added);
                strings::diff_summary(changes, added, patches.removed, &found.notes)
            }
            _ => String::new(),
        };
        let sum = div()
            .id("diff-summary")
            .test_support()
            .flex_1()
            .min_w_0()
            .truncate()
            .px(px(10.))
            .text_color(theme::current(cx).colors.muted)
            .child(summary);
        let differs = match &open.stage {
            Stage::Lines(_) => true,
            Stage::Note(note) => !note.is_same(),
            Stage::Loading | Stage::Failed(_) => false,
        };
        let restore = (open.opener == Opener::Versions && differs).then(|| {
            ActionButton::new(
                "diff-restore",
                strings::VERSION_RESTORE_THIS,
                ButtonKind::Primary,
            )
            .on_click(cx.listener(|this, _, window, cx| this.restore(window, cx)))
            .into_any_element()
        });
        let label = if open.opener == Opener::Files {
            strings::CLOSE
        } else {
            strings::BACK
        };
        let close = ActionButton::new("diff-close", label, ButtonKind::Secondary)
            .on_click(cx.listener(|this, _, window, cx| this.close(window, cx)));
        std::iter::once(sum.into_any_element())
            .chain(restore)
            .chain([close.into_any_element()])
            .collect()
    }
}
