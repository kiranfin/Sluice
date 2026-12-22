//! The top line: what is on screen and what applies to it.

use gpui_kit::{
    AnyElement, Context, FontWeight, IntoElement, ParentElement as _, SharedString, Styled as _,
    div, px,
};

use super::{Page, Shell};
use crate::{
    components::{ActionButton, ButtonKind, window_header},
    model::Phase,
    strings, theme,
};

fn title(text: impl Into<SharedString>) -> gpui_kit::Div {
    div()
        .min_w_0()
        .truncate()
        .text_size(px(22.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(text.into())
}

impl Shell {
    pub(super) fn header(&self, cx: &mut Context<Self>) -> AnyElement {
        match self.page {
            Page::Files => self.files_header(cx),
            Page::Servers => window_header(title(strings::ALL_SERVERS), Vec::new(), cx),
            Page::Gallery => window_header(title(strings::GALLERY_PARTS), Vec::new(), cx),
        }
    }

    fn files_header(&self, cx: &mut Context<Self>) -> AnyElement {
        let session = self.session.read(cx);
        let name = session
            .server(cx)
            .map_or_else(String::new, |server| server.name.clone());
        let c = theme::current(cx).colors.clone();
        let (status, color) = match session.phase() {
            Phase::Connected(_) => (strings::CONNECTED_SAFELY, c.ok),
            Phase::Connecting => (strings::CONNECTING, c.muted),
            _ => (strings::NOT_CONNECTED, c.muted),
        };
        let heading = div()
            .flex()
            .min_w_0()
            .items_center()
            .gap(px(10.))
            .child(title(name))
            .child(div().flex_shrink_0().text_color(color).child(status));
        let hidden = self.catalog.read(cx).settings().show_hidden;
        let toggle = ActionButton::new("show-hidden", strings::SHOW_HIDDEN, ButtonKind::Quiet)
            .held(hidden)
            .on_click(cx.listener(|this, _, _, cx| {
                this.catalog.update(cx, |catalog, cx| {
                    catalog.change_settings(
                        |settings| settings.show_hidden = !settings.show_hidden,
                        cx,
                    );
                });
            }));
        window_header(heading, vec![toggle.into_any_element()], cx)
    }

    /// A data file that could not be read or written.
    pub(super) fn problem(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let problem = self.catalog.read(cx).problem()?.clone();
        let bad = theme::current(cx).colors.bad;
        Some(
            div()
                .flex_shrink_0()
                .text_color(bad)
                .child(problem)
                .into_any_element(),
        )
    }
}
