//! The line below the hits: how many there are, what was left out, and the ways out.

use gpui_kit::{
    AnyElement, Context, InteractiveElement as _, IntoElement as _, ParentElement as _, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, base::TestSupportExt as _, div, px,
};
use sluice_core::LookIn;

use super::{ServerSearchView, Stage};
use crate::{
    components::{ActionButton, ButtonKind},
    strings, theme,
};

impl ServerSearchView {
    pub(super) fn footer(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let colors = theme::current(cx).colors.clone();
        let said = self.facts();
        let spoken = said.join(", ");
        let facts = said.into_iter().enumerate().map(|(index, fact)| {
            let limit = matches!(self.stage, Stage::Full) && index == 0;
            let color = if limit {
                colors.status_changed
            } else {
                colors.muted
            };
            div().text_color(color).child(fact)
        });
        let facts = div()
            .id("search-facts")
            .test_support()
            .role(Role::Paragraph)
            .aria_label(spoken)
            .flex_1()
            .min_w_0()
            .flex()
            .flex_wrap()
            .gap_x(px(18.))
            .px(px(8.))
            .text_size(px(12.))
            .children(facts);
        let cancel = matches!(self.stage, Stage::Running).then(|| {
            ActionButton::new("search-cancel", strings::CANCEL, ButtonKind::Secondary)
                .on_click(cx.listener(|this, _, _, cx| this.stop(cx)))
                .into_any_element()
        });
        // With nothing found, the screen above offers it.
        let broken = matches!(self.stage, Stage::Lost | Stage::Failed(_));
        let again = (broken && !self.found.is_empty()).then(|| {
            ActionButton::new("search-again", strings::TRY_AGAIN, ButtonKind::Secondary)
                .on_click(cx.listener(|this, _, window, cx| this.start(window, cx)))
                .into_any_element()
        });
        let close = ActionButton::new("search-close", strings::CLOSE, ButtonKind::Secondary)
            .on_click(cx.listener(|this, _, _, cx| this.close(cx)));
        std::iter::once(facts.into_any_element())
            .chain(cancel)
            .chain(again)
            .chain([close.into_any_element()])
            .collect()
    }

    /// What there is to say about the result, the limit first where it was reached.
    fn facts(&self) -> Vec<SharedString> {
        let Some(asked) = &self.asked else {
            return Vec::new();
        };
        if matches!(self.stage, Stage::Before) {
            return Vec::new();
        }
        let broken = match &self.stage {
            Stage::Lost => Some(SharedString::from(strings::SEARCH_LOST.get())),
            Stage::Failed(reason) => Some(reason.clone()),
            _ => None,
        };
        if let Some(broken) = broken {
            if self.found.is_empty() {
                return Vec::new();
            }
            let files = (asked.look_in == LookIn::Contents).then(|| self.found.files());
            let counted = strings::hits_in(self.found.count(), files);
            return vec![broken, strings::search_stopped(&counted).into()];
        }
        let contents = asked.look_in == LookIn::Contents;
        let running = matches!(self.stage, Stage::Running);
        let files = contents.then(|| self.found.files());
        let counted = strings::hits_in(self.found.count(), files);
        let count = match self.stage {
            Stage::Full => Some(strings::search_full()),
            Stage::Running => Some(strings::still_searching(&counted)),
            _ if self.found.is_empty() => None,
            Stage::Stopped => Some(strings::search_stopped(&counted)),
            _ => Some(counted),
        };
        let ignored = asked.left_out.to_text();
        let ignored = (!ignored.is_empty()).then(|| strings::ignored_left_out(&ignored));
        let big = (contents && !running).then(strings::big_files_left_out);
        let refused = (self.refused > 0).then(|| strings::refused_folders(self.refused));
        let facts = [count, ignored, big, refused];
        facts
            .into_iter()
            .flatten()
            .map(SharedString::from)
            .collect()
    }
}
