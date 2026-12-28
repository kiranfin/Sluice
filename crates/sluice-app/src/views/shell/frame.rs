//! How the window is put together: title line and toolbar above, sidebar and page, status
//! bar below, and the dialogs over all of it.

use gpui_kit::{
    App, Context, Div, FontFeatures, IntoElement, ParentElement as _, Render, Styled as _, Window,
    div, prelude::FluentBuilder as _, px, relative,
};

use super::Shell;
use crate::{
    components::{OpenMenu, SmoothScroll},
    theme,
};

/// The root of a window: the background and the letters everything in it inherits.
pub(super) fn surface(cx: &App) -> Div {
    let theme = theme::current(cx);
    div()
        .size_full()
        .flex()
        .flex_col()
        .bg(theme.colors.bg)
        .text_color(theme.colors.text)
        .font_family(theme.appearance.typeface.family())
        .text_size(px(13.))
        .line_height(relative(1.4))
        .font_features(FontFeatures(std::sync::Arc::new(vec![("tnum".into(), 1)])))
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.sync_output(cx);
        self.sync_log(window, cx);
        let content = self.tabs.front().files.clone().into_any_element();
        let dialogs = self.over_the_page(window, cx);
        let sidebar = self.catalog.read(cx).settings().layout.sidebar;
        let page = div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(8.))
            .children(self.problem(cx))
            .children(self.edit_notice(cx))
            .children(self.archive_strip(cx))
            .child(div().flex_1().min_h_0().child(self.with_lower(content, cx)))
            .into_any_element();
        let page = div()
            .flex_1()
            .min_w_0()
            .pr(px(10.))
            .when(!sidebar, |this| this.pl(px(10.)))
            .child(self.with_side(page, cx));
        let window_content = surface(cx)
            .relative()
            .child(self.title(cx))
            .child(self.toolbar(window, cx))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .children(sidebar.then(|| self.sidebar(window, cx)))
                    .child(page),
            )
            .child(self.status_bar(cx))
            .children(dialogs)
            .children(self.context.as_ref().map(OpenMenu::element));
        SmoothScroll::new(window_content)
    }
}
