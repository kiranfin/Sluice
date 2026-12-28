//! What is looked for: the field, names or contents, and the switches.

use gpui_kit::{
    AnyElement, Context, InteractiveElement as _, IntoElement as _, ParentElement as _,
    Styled as _, base::TestSupportExt as _, div, px,
};
use sluice_core::{LookIn, Protocol};

use super::ServerSearchView;
use crate::{
    components::{ActionButton, ButtonKind, CheckRow, Segmented, TextField},
    strings, theme,
};

impl ServerSearchView {
    pub(super) fn bar(&self, cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap(px(4.))
            .px(px(10.))
            .pb(px(8.))
            .child(self.asking(cx))
            .child(self.switches(cx))
            .into_any_element()
    }

    fn asking(&self, cx: &mut Context<Self>) -> AnyElement {
        let view = cx.entity();
        let options = [
            (LookIn::Names, strings::SEARCH_NAMES.get()),
            (LookIn::Contents, strings::SEARCH_CONTENTS.get()),
        ];
        let off = self.names_only().then_some(LookIn::Contents);
        let choice = Segmented::new("search-in", &options, self.look_in, move |value, w, cx| {
            view.update(cx, |this, cx| this.look(value, w, cx));
        })
        .disabled(off);
        let start = ActionButton::new("search-start", strings::START_SEARCH, ButtonKind::Primary)
            .on_click(cx.listener(|this, _, window, cx| this.start(window, cx)));
        let field = TextField::new("search-text", strings::SEARCH_SERVER, &self.field).bare();
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(div().flex_1().min_w_0().child(field))
            .child(choice)
            .child(start)
            .into_any_element()
    }

    fn switches(&self, cx: &mut Context<Self>) -> AnyElement {
        let case = CheckRow::new(
            "search-case",
            strings::CASE_MATTERS,
            self.switches.case_matters,
            cx.listener(|this, _, _, cx| {
                this.switches.case_matters = !this.switches.case_matters;
                cx.notify();
            }),
        )
        .inline();
        let ignored = CheckRow::new(
            "search-ignored",
            strings::SEARCH_IGNORED,
            self.switches.with_ignored,
            cx.listener(|this, _, _, cx| {
                this.switches.with_ignored = !this.switches.with_ignored;
                cx.notify();
            }),
        )
        .inline();
        let why = self.names_only().then(|| {
            let color = theme::current(cx).colors.status_changed;
            let text = match self.protocol {
                Protocol::Sftp => strings::NO_COMMANDS_NAMES_ONLY.into(),
                other => strings::ftp_names_only(strings::protocol_name(other)),
            };
            let line = div().min_w_0().truncate().text_size(px(12.));
            line.id("search-names-only")
                .test_support()
                .text_color(color)
                .child(text)
        });
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(14.))
            .child(case)
            .child(ignored)
            .children(why)
            .into_any_element()
    }
}
