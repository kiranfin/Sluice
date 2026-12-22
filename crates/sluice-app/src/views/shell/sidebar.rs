//! Navigation on the left.

use gpui_kit::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    Rgba, Styled as _, div, px, svg,
};

use super::{Page, Shell};
use crate::{
    components::{AvatarTint, NavEntry, avatar},
    model::Phase,
    strings, theme,
};

/// Servers listed directly; the rest is behind "Alle Server".
const SERVERS_SHOWN: usize = 5;

impl Shell {
    fn server_entries(&self, cx: &mut Context<Self>) -> Vec<NavEntry> {
        let session = self.session.read(cx);
        let chosen = session.server(cx).map(|server| server.id.clone());
        let live = matches!(session.phase(), Phase::Connected(_));
        let servers: Vec<_> = self
            .catalog
            .read(cx)
            .servers()
            .iter()
            .take(SERVERS_SHOWN)
            .map(|server| (server.id.clone(), server.name.clone(), server.color))
            .collect();
        servers
            .into_iter()
            .enumerate()
            .map(|(index, (id, name, color))| {
                let is_chosen = chosen.as_ref() == Some(&id);
                let mark = avatar(&name, AvatarTint::number(color), cx);
                let open = cx.listener(move |this, _, _, cx| this.connect(id.clone(), cx));
                NavEntry::new(("nav-server", index), name, open)
                    .leading(mark)
                    .current(is_chosen && self.page == Page::Files)
                    .connected(is_chosen && live)
            })
            .collect()
    }

    fn page_entry(
        &self,
        id: &'static str,
        label: &'static str,
        page: Page,
        cx: &mut Context<Self>,
    ) -> NavEntry {
        let show = cx.listener(move |this, _, _, cx| this.show(page, cx));
        NavEntry::new(id, label, show)
            .current(self.page == page)
            .quiet()
    }

    pub(super) fn sidebar(&self, cx: &mut Context<Self>) -> AnyElement {
        let c = theme::current(cx).colors.clone();
        let plus = div()
            .size(px(30.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(9.))
            .border_1()
            .border_dashed()
            .border_color(c.line)
            .child(
                svg()
                    .path("icons/plus.svg")
                    .size(px(16.))
                    .text_color(c.muted),
            );
        let servers = self.server_entries(cx);
        let all = self
            .page_entry("nav-servers", strings::ALL_SERVERS, Page::Servers, cx)
            .leading(plus.into_any_element());
        let gallery = self.page_entry("nav-gallery", strings::PAGE_GALLERY, Page::Gallery, cx);
        div()
            .id("sidebar")
            .w(px(224.))
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap(px(4.))
            .px(px(12.))
            .py(px(18.))
            .child(brand(c.primary, c.primary_ink))
            .children(servers)
            .child(all)
            .child(div().mt_auto().child(gallery))
            .into_any_element()
    }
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
