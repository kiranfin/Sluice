//! All saved servers on the left of the dialog, and what adds to them and takes from them.

use gpui_kit::{
    AnyElement, Context, InteractiveElement as _, IntoElement as _, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, div, px,
};

use super::{
    Servers,
    ask::{Ask, Next},
};
use crate::{
    components::{ActionButton, ButtonKind, NavEntry, server_icon},
    strings, theme,
};

/// Width of the column.
const WIDTH: f32 = 210.;

impl Servers {
    fn entries(&self, cx: &mut Context<Self>) -> Vec<NavEntry> {
        let servers = self.catalog.read(cx).servers().to_vec();
        servers
            .into_iter()
            .enumerate()
            .map(|(index, server)| {
                let shown = self.form.editing.as_ref() == Some(&server.id);
                let mark = server_icon(server.icon, server.color, cx);
                let pick = cx.listener(move |this, _, window, cx| {
                    this.go(Next::Show(Some(server.id.clone())), window, cx);
                });
                NavEntry::new(("manage-server", index), mark, server.name, pick).current(shown)
            })
            .collect()
    }

    fn list_buttons(&self, cx: &mut Context<Self>) -> [AnyElement; 2] {
        let add = ActionButton::new("new-in-list", strings::NEW, ButtonKind::Secondary)
            .on_click(cx.listener(|this, _, window, cx| this.go(Next::Show(None), window, cx)));
        let remove = ActionButton::new("remove", strings::REMOVE, ButtonKind::Secondary)
            .enabled(self.form.editing.is_some())
            .on_click(cx.listener(|this, _, window, cx| {
                this.put_question(Ask::Remove, window, cx);
            }));
        let import = ActionButton::new("pick-import", strings::IMPORT, ButtonKind::Secondary)
            .on_click(cx.listener(|this, _, window, cx| this.open_import(window, cx)));
        // In a column the button takes the whole width it is given.
        let half = |button| div().flex_1().flex().flex_col().child(button);
        let pair = div()
            .flex()
            .gap(px(6.))
            .child(half(add))
            .child(half(remove));
        let whole = div().flex().flex_col().child(import);
        [pair.into_any_element(), whole.into_any_element()]
    }

    pub(super) fn list(&self, cx: &mut Context<Self>) -> AnyElement {
        let background = theme::current(cx).colors.bg;
        let entries = div()
            .id("manage-list")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .p(px(5.))
            .rounded(px(10.))
            .bg(background)
            .flex()
            .flex_col()
            .gap(px(1.))
            .children(self.entries(cx));
        div()
            .w(px(WIDTH))
            .flex_shrink_0()
            .min_h_0()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(entries)
            .children(self.list_buttons(cx))
            .into_any_element()
    }
}
