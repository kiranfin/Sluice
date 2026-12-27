//! A short word about something that just happened, which goes away by itself.

use gpui_kit::{
    AnyElement, App, BoxShadow, InteractiveElement as _, IntoElement as _, ParentElement as _,
    Role, SharedString, StatefulInteractiveElement as _, Styled as _, base::TestSupportExt as _,
    div, point, px,
};

use super::{
    code_editor::without_ligatures,
    file_name::{shown, shown_lines},
};
use crate::theme;

/// `text` above the lower edge of its parent, followed by `code` in fixed pitch, and a
/// button if there is something to do about it.
pub fn toast(
    id: &'static str,
    text: impl Into<SharedString>,
    (code, action): (Option<SharedString>, Option<AnyElement>),
    cx: &App,
) -> AnyElement {
    let c = &theme::current(cx).colors;
    let shadow = BoxShadow {
        color: c.shadow.into(),
        offset: point(px(0.), px(8.)),
        blur_radius: px(22.),
        spread_radius: px(0.),
        inset: false,
    };
    let code = code.map(shown).map(|code| {
        div()
            .min_w_0()
            .font_family("Geist Mono")
            // A command has to show every space, which joined signs would swallow.
            .font_features(without_ligatures())
            .text_color(c.muted)
            .child(code)
    });
    let text = shown_lines(text.into());
    let card = div()
        .id(id)
        .test_support()
        .role(Role::Status)
        .aria_label(text.clone())
        // A click on it is not one on what lies below.
        .occlude()
        .max_w(gpui_kit::relative(0.8))
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(6.))
        .px(px(14.))
        .py(px(9.))
        .rounded(px(9.))
        .bg(c.float)
        .border_1()
        .border_color(c.line)
        .shadow(vec![shadow])
        .child(div().min_w_0().child(text))
        .children(code)
        .children(action.map(|action| div().flex_shrink_0().ml(px(6.)).child(action)));
    div()
        .absolute()
        .left_0()
        .right_0()
        .bottom(px(36.))
        .flex()
        .justify_center()
        .child(card)
        .into_any_element()
}
