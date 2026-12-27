//! All saved servers on the left of the dialog, and what adds to them and takes from them.

use gpui_kit::{
    AnyElement, App, Context, IntoElement as _, ParentElement as _, Styled as _, div, px,
};
use sluice_core::ServerProfile;

use super::{
    Servers,
    ask::{Ask, Next},
};
use crate::components::{GUTTER, Scrolled};
use crate::{
    components::{ActionButton, ButtonKind, NavEntry, said, server_icon},
    strings, theme,
    views::grouped::{ServerLine, server_lines},
};

/// Width of the column.
const WIDTH: f32 = 210.;

impl Servers {
    fn entries(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let editing = self.form.editing.as_ref();
        // What the form shows never folds away.
        let stays = |server: &ServerProfile| editing == Some(&server.id);
        let lines = server_lines(&self.catalog, "manage-group", true, stays, cx);
        lines
            .into_iter()
            .map(|line| match line {
                ServerLine::Group(heading) => heading.into_any_element(),
                ServerLine::Divider => div().into_any_element(),
                ServerLine::Server(index, server, indented) => {
                    let entry = self.entry(index, *server, cx);
                    entry.indented(indented).into_any_element()
                }
            })
            .collect()
    }

    fn entry(&self, index: usize, server: ServerProfile, cx: &mut Context<Self>) -> NavEntry {
        let shown = self.form.editing.as_ref() == Some(&server.id);
        let mark = server_icon(server.icon, server.color, cx);
        let pick = cx.listener(move |this, _, window, cx| {
            this.go(Next::Show(Some(server.id.clone())), window, cx);
        });
        NavEntry::new(("manage-server", index), mark, server.name, pick)
            .current(shown)
            .production(server.production)
    }

    /// The sentence that stands in the list as long as there is no server.
    fn first_step(&self, cx: &App) -> Option<AnyElement> {
        let empty = self.catalog.read(cx).servers().is_empty();
        empty.then(|| {
            div()
                .p(px(8.))
                .text_color(theme::current(cx).colors.muted)
                .child(said(strings::FIRST_SERVER.get()))
                .into_any_element()
        })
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
        let column = div()
            .p(px(5.))
            .pr(px(GUTTER))
            .rounded(px(10.))
            .bg(background)
            .flex()
            .flex_col()
            .gap(px(1.))
            .children(self.entries(cx))
            .children(self.first_step(cx));
        let entries = Scrolled::column("manage-list", column).flex_1().min_h_0();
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
