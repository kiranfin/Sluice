//! Navigation on the left.

use gpui_kit::{
    AnyElement, Context, ElementId, FontWeight, InteractiveElement as _, IntoElement as _,
    ParentElement as _, Rgba, Styled as _, base::Button, div, prelude::FluentBuilder as _, px, svg,
};

use super::{Page, Showcase};
use crate::{
    components::{AvatarTint, avatar},
    strings, theme,
};

const SERVERS: [(&str, AvatarTint, bool); 4] = [
    ("web-01", AvatarTint::Blue, true),
    ("staging", AvatarTint::Orange, false),
    ("nas-keller", AvatarTint::Violet, false),
    ("drucker", AvatarTint::Teal, false),
];

pub(super) fn render(page: Page, cx: &mut Context<Showcase>) -> AnyElement {
    let c = theme::current(cx).colors.clone();
    let servers = SERVERS.iter().map(|&(name, tint, connected)| {
        let current = connected && page == Page::Files;
        entry(name, current, cx)
            .on_click(cx.listener(|this, _, _, cx| this.show(Page::Files, cx)))
            .child(avatar(name, tint, cx))
            .child(div().truncate().child(name))
            .children(connected.then(|| div().ml_auto().size(px(8.)).rounded(px(8.)).bg(c.ok)))
    });
    let pages = [
        (strings::PAGE_FILES, Page::Files),
        (strings::PAGE_GALLERY, Page::Gallery),
    ]
    .map(|(label, target)| {
        entry(label, page == target, cx)
            .text_color(c.muted)
            .on_click(cx.listener(move |this, _, _, cx| this.show(target, cx)))
            .child(label)
    });

    div()
        .w(px(224.))
        .flex_shrink_0()
        .flex()
        .flex_col()
        .gap(px(4.))
        .px(px(12.))
        .py(px(18.))
        .child(brand(c.primary, c.primary_ink))
        .child(search(cx))
        .children(servers)
        .child(
            div()
                .mt_auto()
                .flex()
                .flex_col()
                .gap(px(4.))
                .children(pages),
        )
        .into_any_element()
}

fn brand(fill: Rgba, ink: Rgba) -> AnyElement {
    let mark = div()
        .size(px(22.))
        .rounded(px(7.))
        .bg(fill)
        .flex()
        .items_center()
        .justify_center()
        .child(svg().path("icons/logo.svg").size(px(16.)).text_color(ink));
    div()
        .flex()
        .items_center()
        .gap(px(10.))
        .px(px(10.))
        .pb(px(20.))
        .text_size(px(16.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(mark)
        .child(strings::APP_NAME)
        .into_any_element()
}

/// Looks like the search field; the palette itself arrives in milestone 6.
fn search(cx: &Context<Showcase>) -> AnyElement {
    let c = &theme::current(cx).colors;
    div()
        .h(px(44.))
        .mb(px(16.))
        .px(px(12.))
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_between()
        .rounded(px(12.))
        .bg(c.nav_selected)
        .text_color(c.muted)
        .child(strings::SEARCH)
        .child(div().text_size(px(12.)).child(strings::SEARCH_KEYS))
        .into_any_element()
}

fn entry(label: &'static str, current: bool, cx: &Context<Showcase>) -> Button {
    let c = theme::current(cx).colors.clone();
    Button::new(ElementId::Name(label.into()))
        .accessibility_label(label)
        .w_full()
        .h(px(48.))
        .flex_shrink_0()
        .justify_start()
        .gap(px(11.))
        .px(px(10.))
        .rounded(px(12.))
        .border_2()
        .border_color(gpui_kit::transparent_black())
        .focus_visible(move |style| style.border_color(c.accent))
        .cursor_pointer()
        .map(|this| {
            if current {
                this.bg(c.nav_selected).font_weight(FontWeight::MEDIUM)
            } else {
                this.hover(move |style| style.bg(c.raised))
            }
        })
}
