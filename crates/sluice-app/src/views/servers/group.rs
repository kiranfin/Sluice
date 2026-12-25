//! The group of the server in the form: typed, or picked from those there are.

use gpui_kit::{
    AnyElement, ClickEvent, Context, ParentElement as _, Pixels, Point, Styled as _, Window, div,
    px,
};
use sluice_core::grouped;

use super::Servers;
use crate::{
    components::{IconButton, MenuItem, MenuLine, OpenMenu, TextField, form_row},
    strings,
};

impl Servers {
    /// The names of the groups that saved servers are in.
    fn known_groups(&self, cx: &gpui_kit::App) -> Vec<String> {
        let groups = grouped(self.catalog.read(cx).servers());
        let names = groups.into_iter().filter_map(|group| group.name);
        names.map(str::to_owned).collect()
    }

    pub(super) fn group_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let field = TextField::new("group", strings::FIELD_GROUP, &self.form.group).bare();
        let choose = (!self.known_groups(cx).is_empty()).then(|| {
            IconButton::new(
                "choose-group",
                "down",
                strings::CHOOSE_GROUP,
                cx.listener(|this, event: &ClickEvent, window, cx| {
                    this.open_groups(event.position(), window, cx);
                }),
            )
        });
        let line = div()
            .flex()
            .items_center()
            .gap(px(6.))
            .child(div().flex_1().min_w_0().child(field))
            .children(choose);
        form_row(strings::FIELD_GROUP, line)
    }

    fn open_groups(&mut self, at: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        let typed = self.form.group.read(cx).value().to_string();
        let typed = typed.trim();
        let view = cx.entity();
        let entry = |label: String, group: String| {
            let view = view.clone();
            let chosen = group == typed;
            let item = MenuItem::new(label, move |window, cx| {
                view.update(cx, |this, cx| this.pick_group(group.clone(), window, cx));
            });
            MenuLine::Item(item.checked(chosen))
        };
        let mut lines: Vec<_> = self
            .known_groups(cx)
            .into_iter()
            .map(|name| entry(name.clone(), name))
            .collect();
        lines.push(MenuLine::Separator);
        lines.push(entry(strings::NO_GROUP.to_owned(), String::new()));
        let close = |this: &mut Self, cx: &mut Context<Self>| {
            this.group_menu = None;
            cx.notify();
        };
        self.group_menu = Some(OpenMenu::new(lines, Some(at), close, window, cx));
        cx.notify();
    }

    fn pick_group(&mut self, group: String, window: &mut Window, cx: &mut Context<Self>) {
        let field = self.form.group.clone();
        field.update(cx, |state, cx| state.set_value(group, window, cx));
        cx.notify();
    }
}
