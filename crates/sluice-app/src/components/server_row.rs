//! A saved server in the server list.

use gpui_kit::{
    App, ClickEvent, Div, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, SharedString, Styled, Svg, Window, base::Button, div, prelude::FluentBuilder as _,
    px,
};

use super::{ActionButton, ButtonKind};
use crate::{
    strings,
    theme::{self, Palette},
};

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// What a row shows, already formatted.
pub struct ServerSummary {
    /// Display name.
    pub name: SharedString,
    /// `user@host`.
    pub address: SharedString,
    /// Protocol and login.
    pub how: SharedString,
    /// Whether it is unencrypted.
    pub unsafe_protocol: bool,
    /// Last login.
    pub last: SharedString,
}

/// Connects on click and offers to edit.
#[derive(IntoElement)]
pub struct ServerRow {
    index: usize,
    icon: Svg,
    summary: ServerSummary,
    on_connect: ClickHandler,
    on_edit: ClickHandler,
}

impl ServerRow {
    /// The row number `index` of the list.
    pub fn new(
        index: usize,
        icon: Svg,
        summary: ServerSummary,
        on_connect: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        on_edit: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            index,
            icon,
            summary,
            on_connect: Box::new(on_connect),
            on_edit: Box::new(on_edit),
        }
    }
}

/// Below this window width the two right columns share one.
const STACK_BELOW: f32 = 1300.;

/// Name and address, then how and when it was used.
fn columns(summary: ServerSummary, stacked: bool, c: &Palette) -> Vec<Div> {
    let names = div()
        .flex_1()
        .min_w_0()
        .child(
            div()
                .truncate()
                .font_weight(FontWeight::MEDIUM)
                .child(summary.name.clone()),
        )
        .child(div().truncate().text_color(c.muted).child(summary.address));
    let how = div()
        .w(px(140.))
        .flex_shrink_0()
        .truncate()
        .when(stacked, Styled::text_right)
        .text_color(if summary.unsafe_protocol {
            c.bad
        } else {
            c.muted
        })
        .child(summary.how);
    let last = div()
        .w(px(104.))
        .flex_shrink_0()
        .flex()
        .justify_end()
        .text_color(c.muted)
        .child(summary.last);
    if stacked {
        let used = div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .items_end()
            .child(how)
            .child(last);
        vec![names, used]
    } else {
        vec![names, how, last]
    }
}

impl RenderOnce for ServerRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let stacked = window.viewport_size().width < px(STACK_BELOW);
        let c = theme::current(cx).colors.clone();
        let connect = Button::new(("server", self.index))
            .accessibility_label(self.summary.name.clone())
            .flex_1()
            .min_w_0()
            .h(px(46.))
            .px(px(10.))
            .justify_start()
            .gap(px(12.))
            .rounded(px(8.))
            .border_1()
            .border_color(gpui_kit::transparent_black())
            .focus_visible(move |style| style.border_color(c.accent))
            .hover(move |style| style.bg(c.control))
            .line_height(px(17.))
            .on_click(self.on_connect)
            .child(self.icon)
            .children(columns(self.summary, stacked, &c));
        let edit = ActionButton::new(
            ("edit-server", self.index),
            strings::CHANGE,
            ButtonKind::Secondary,
        )
        .small()
        .on_click(self.on_edit);
        div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap(px(6.))
            .pr(px(8.))
            .child(connect)
            .child(edit)
    }
}
