//! A line above the lists for work that runs on the server while the files stay usable.

use gpui_kit::{
    AnyElement, App, InteractiveElement as _, IntoElement as _, ParentElement as _, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, base::TestSupportExt as _, div, px,
};

use super::{ActionButton, file_name::shown, icon::icon, progress_bar};
use crate::theme;

/// `what` is being done, `share` of it is, written out in `count`, and `stop` ends it.
pub fn job_strip(
    what: impl Into<SharedString>,
    share: f32,
    count: Option<SharedString>,
    stop: ActionButton,
    cx: &App,
) -> AnyElement {
    let c = &theme::current(cx).colors;
    let what = shown(what.into());
    div()
        .id("job-strip")
        .test_support()
        .role(Role::Status)
        .aria_label(what.clone())
        .min_h(px(36.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(10.))
        .py(px(5.))
        .pl(px(14.))
        .pr(px(6.))
        .rounded(px(10.))
        .bg(c.panel)
        .child(icon("box", c.accent))
        .child(div().min_w_0().truncate().child(what))
        .child(progress_bar(share, cx))
        .children(count.map(|count| div().flex_shrink_0().text_color(c.muted).child(count)))
        .child(div().flex_1())
        .child(stop)
        .into_any_element()
}
