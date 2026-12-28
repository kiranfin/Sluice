//! The page of the settings about newer versions: whether to look at the start, and a search
//! now with its answer.

use gpui_kit::{
    AnyElement, Context, InteractiveElement as _, IntoElement as _, ParentElement as _,
    SharedString, Styled as _, base::TestSupportExt as _, div, px,
};

use super::SettingsDialog;
use crate::{
    components::{ActionButton, ButtonKind, CheckRow, said},
    model::{Asked, Step, Updates},
    strings, theme,
};

impl SettingsDialog {
    pub(super) fn update_page(&self, cx: &mut Context<Self>) -> AnyElement {
        let at_start = !self.catalog.read(cx).settings().no_update_check;
        let check = CheckRow::new(
            "check-at-start",
            strings::CHECK_AT_START,
            at_start,
            cx.listener(move |this, _, _, cx| {
                this.change(|settings| settings.no_update_check = at_start, cx);
            }),
        )
        .detail(strings::CHECK_AT_START_DETAIL);
        let searching = matches!(self.updates.read(cx).step(), Step::Checking);
        let now = ActionButton::new("check-now", strings::CHECK_NOW, ButtonKind::Secondary)
            .enabled(!searching)
            .on_click(cx.listener(|this, _, _, cx| {
                this.updates
                    .update(cx, |updates, cx| updates.check(Asked::FromSettings, cx));
            }));
        div()
            .flex()
            .flex_col()
            .items_start()
            .gap(px(12.))
            .child(check)
            .child(now)
            .children(self.update_answer(cx))
            .into_any_element()
    }

    /// What the last search found, if there was one.
    fn update_answer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let version = env!("CARGO_PKG_VERSION");
        let (text, found): (SharedString, bool) = match self.updates.read(cx).step() {
            Step::Idle => return None,
            Step::Checking => (strings::CHECKING.into(), false),
            Step::Current => (strings::up_to_date(version).into(), false),
            Step::CheckFailed => (strings::CHECK_FAILED.into(), false),
            Step::Found(release) => {
                let newer = release.version.to_string();
                (strings::newer_version(&newer, version).into(), true)
            }
            Step::Loading(_, progress) => {
                let percent = progress.percent();
                let text = percent.map_or_else(
                    || strings::UPDATE_LOADING.into(),
                    |percent| strings::update_loading(percent).into(),
                );
                (text, false)
            }
            Step::LoadFailed(_, problem) => (problem.text().into(), true),
            Step::Ready(..) => (strings::VERIFYING.into(), false),
        };
        let muted = theme::current(cx).colors.muted;
        let show = found.then(|| {
            ActionButton::new("show-update", strings::SHOW_UPDATE, ButtonKind::Secondary).on_click(
                cx.listener(|this, _, window, cx| {
                    // The dialog opens once this one is out of the way.
                    this.close(window, cx);
                    this.updates.update(cx, Updates::show);
                }),
            )
        });
        let answer = div()
            .id("update-answer")
            .flex()
            .flex_col()
            .items_start()
            .gap(px(10.))
            .child(said(text).text_color(muted))
            .children(show)
            .test_support();
        Some(answer.into_any_element())
    }
}
