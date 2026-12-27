//! The table of versions with their buttons.

use gpui_kit::{
    AnyElement, Context, InteractiveElement as _, IntoElement as _, ParentElement as _,
    Styled as _, base::TestSupportExt as _, div, px,
};
use jiff::tz::TimeZone;
use sluice_core::KeptVersion;

use super::{Open, VersionsView};
use crate::components::{GUTTER, Scrolled};
use crate::{
    components::{ActionButton, ButtonKind, icon, said},
    format,
    model::now,
    strings, theme,
};

const ROW_HEIGHT: f32 = 36.;
const HEADS_HEIGHT: f32 = 24.;
/// Rows on screen before the list scrolls.
const LIST_HEIGHT: f32 = 8. * ROW_HEIGHT;
const DATE_WIDTH: f32 = 130.;
const SIZE_WIDTH: f32 = 80.;

impl VersionsView {
    pub(super) fn body(&self, open: &Open, cx: &mut Context<Self>) -> AnyElement {
        let c = theme::current(cx).colors.clone();
        let text = |text: &'static str| div().text_color(c.muted).child(text);
        let content = match &open.list {
            None => text(strings::VERSIONS_UNREADABLE.get()).into_any_element(),
            Some(list) if list.is_empty() => {
                let keeps = self.catalog.read(cx).keeps(&open.subject.server, 0);
                text(if keeps {
                    strings::NO_VERSIONS.get()
                } else {
                    strings::NO_VERSIONS_OFF.get()
                })
                .into_any_element()
            }
            Some(list) => div()
                .flex()
                .flex_col()
                .gap(px(10.))
                .child(text(strings::VERSIONS_INTRO.get()))
                .child(self.table(open, list, cx))
                .into_any_element(),
        };
        let said = open.said.as_ref().map(|(words, good)| {
            let color = if *good { c.ok } else { c.bad };
            div()
                .id("versions-said")
                .test_support()
                .flex()
                .items_center()
                .gap(px(7.))
                .text_color(color)
                .children(good.then(|| icon("check", color)))
                .child(said(words.clone()))
        });
        div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(content)
            .children(said)
            .into_any_element()
    }

    fn table(&self, open: &Open, list: &[KeptVersion], cx: &mut Context<Self>) -> AnyElement {
        let muted = theme::current(cx).colors.muted;
        let heads = line()
            .h(px(HEADS_HEIGHT))
            .pr(px(GUTTER))
            .text_size(px(12.))
            .text_color(muted)
            .child(date_cell().child(strings::VERSION_FROM))
            .child(size_cell().child(strings::VERSION_SIZE))
            .child(div().flex_1().child(strings::VERSION_REPLACED));
        let busy = self.busy(&open.subject, cx);
        let rows: Vec<AnyElement> = list
            .iter()
            .enumerate()
            .map(|(index, version)| Self::row(index, version, busy, cx))
            .collect();
        let column = div().pr(px(GUTTER)).flex().flex_col().children(rows);
        let rows = Scrolled::column("versions-list", column).max_h(px(LIST_HEIGHT));
        div()
            .flex()
            .flex_col()
            .child(heads)
            .child(rows)
            .into_any_element()
    }

    fn row(index: usize, version: &KeptVersion, busy: bool, cx: &mut Context<Self>) -> AnyElement {
        let c = theme::current(cx).colors.clone();
        let zone = TimeZone::system();
        let date = |seconds| format::date(seconds, now(), &zone);
        let from = version.modified.map_or_else(String::new, date);
        let replaced = date(version.replaced);
        let (compare, restore) = (version.file.clone(), version.file.clone());
        let compare = ActionButton::new(
            ("version-compare", index),
            strings::VERSION_COMPARE,
            ButtonKind::Secondary,
        )
        .small()
        .on_click(cx.listener(move |this, _, _, cx| this.compare(&compare, cx)));
        let restore = ActionButton::new(
            ("version-restore", index),
            strings::VERSION_RESTORE,
            ButtonKind::Secondary,
        )
        .small()
        .enabled(!busy)
        .on_click(cx.listener(move |this, _, _, cx| this.restore(&restore, cx)));
        line()
            .id(("version-row", index))
            .test_support()
            .h(px(ROW_HEIGHT))
            .flex_shrink_0()
            .rounded(px(8.))
            .hover(move |style| style.bg(c.control))
            .child(date_cell().child(from))
            .child(
                size_cell()
                    .text_color(c.muted)
                    .child(format::size(version.size)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_color(c.muted)
                    .child(replaced),
            )
            .child(compare)
            .child(restore)
            .into_any_element()
    }
}

fn line() -> gpui_kit::Div {
    div().flex().items_center().gap(px(8.)).px(px(8.))
}

fn date_cell() -> gpui_kit::Div {
    div().w(px(DATE_WIDTH)).flex_shrink_0().truncate()
}

fn size_cell() -> gpui_kit::Div {
    div()
        .w(px(SIZE_WIDTH))
        .flex_shrink_0()
        .flex()
        .justify_end()
        .pr(px(12.))
}
