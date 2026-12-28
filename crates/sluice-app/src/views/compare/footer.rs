//! The line below the list: how much is ticked and the two things that can be done.

use gpui_kit::{AnyElement, Context, IntoElement as _, ParentElement as _, Styled as _, div, px};

use super::{CompareView, Stage};
use crate::{
    components::{ActionButton, ButtonKind},
    strings, theme,
};

impl CompareView {
    /// Nothing without a list; the other states bring their own buttons.
    pub(super) fn footer(&self, cx: &Context<Self>) -> Vec<AnyElement> {
        let Stage::Done(done) = &self.stage else {
            return Vec::new();
        };
        let review = &done.review;
        if review.is_empty() {
            return Vec::new();
        }
        let (ticked, hidden) = review.ticked();
        let text = if self.deleting {
            strings::DELETING.into()
        } else {
            strings::compare_chosen(ticked, review.count(None), hidden)
        };
        let sum = div()
            .flex_1()
            .min_w_0()
            .truncate()
            .px(px(10.))
            .text_color(theme::current(cx).colors.muted)
            .child(text);
        let (uploads, deletions) = (review.uploads().count(), review.deletions().count());
        let delete = (deletions > 0).then(|| {
            let label = strings::compare_delete(deletions);
            ActionButton::new("compare-delete", label, ButtonKind::SecondaryDanger)
                .enabled(!self.deleting && !self.checking)
                .on_click(cx.listener(|this, _, _, cx| this.delete(cx)))
                .into_any_element()
        });
        let label = strings::compare_upload(uploads);
        let upload = ActionButton::new("compare-upload", label, ButtonKind::Primary)
            .enabled(uploads > 0 && !self.deleting && !self.checking)
            .on_click(cx.listener(|this, _, _, cx| this.upload(cx)));
        let close = Self::close_button("compare-close", ButtonKind::Secondary, cx);
        std::iter::once(sum.into_any_element())
            .chain(delete)
            .chain([upload.into_any_element(), close.into_any_element()])
            .collect()
    }
}
