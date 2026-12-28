//! The tools above the picture and the line below it.

use gpui_kit::{
    AnyElement, Context, InteractiveElement as _, IntoElement, ParentElement as _, Pixels, Role,
    SharedString, Size, StatefulInteractiveElement as _, Styled as _, base::TestSupportExt as _,
    div, px,
};
use jiff::tz::TimeZone;
use sluice_core::is_vector;

use super::{Open, PreviewView, State, stage};
use crate::{
    components::{ActionButton, ButtonKind, IconButton, Segmented, tool_separator},
    format,
    model::Place,
    strings, theme,
};

/// A short text of the lines above and below, which tests can read.
fn fact(id: &'static str, text: impl Into<SharedString>, cx: &Context<PreviewView>) -> AnyElement {
    let text = text.into();
    div()
        .id(id)
        .test_support()
        .role(Role::Status)
        .aria_label(text.clone())
        .flex_shrink_0()
        .px(px(8.))
        .text_size(px(12.))
        .text_color(theme::current(cx).colors.muted)
        .child(text)
        .into_any_element()
}

impl PreviewView {
    /// Zooming, which only a picture on screen takes.
    pub(super) fn tools(
        open: &Open,
        room: Size<Pixels>,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let State::Ready(ready) = &open.state else {
            return Vec::new();
        };
        let view = cx.entity();
        let fit = Segmented::new(
            "preview-zoom-to",
            &[
                (None, strings::FIT.get()),
                (Some(100), strings::ACTUAL_SIZE.get()),
            ],
            ready.zoom,
            move |zoom, window, cx| view.update(cx, |this, cx| this.zoom_to(zoom, window, cx)),
        );
        let step = |id, icon, label, larger| {
            let click = cx.listener(move |this, _, window, cx| this.zoom_step(larger, window, cx));
            IconButton::new(id, icon, label, click).into_any_element()
        };
        let percent = strings::zoom(stage::scale(ready, room) * 100.);
        vec![
            fit.into_any_element(),
            step("preview-smaller", "minimize", strings::SMALLER_TIP, false),
            div()
                .min_w(px(52.))
                .flex()
                .justify_center()
                .child(fact("preview-zoom", percent, cx))
                .into_any_element(),
            step("preview-larger", "plus", strings::LARGER_TIP, true),
            tool_separator(cx).into_any_element(),
        ]
    }

    /// What the file is, the way through the list and what can be done with it.
    pub(super) fn footer(open: &Open, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(entry) = open.gallery.entry() else {
            return Vec::new();
        };
        let mut parts = Vec::new();
        let ready = match &open.state {
            State::Ready(ready) => Some(&ready.picture),
            _ => None,
        };
        if let Some(picture) = ready {
            let pixels = strings::pixels(picture.width, picture.height);
            parts.push(fact("preview-pixels", pixels, cx));
        }
        parts.push(fact("preview-size", format::size(entry.size), cx));
        if let Some(picture) = ready {
            parts.push(fact("preview-kind", picture.kind.label(), cx));
        }
        if let Some(modified) = entry.modified {
            let date = format::date(modified, crate::model::now(), &TimeZone::system());
            parts.push(fact("preview-date", date, cx));
        }
        parts.push(div().flex_1().into_any_element());
        parts.extend(Self::paging(open, cx));
        if is_vector(&entry.name) {
            let click = cx.listener(|this, _, _, cx| this.as_text(cx));
            let button = ActionButton::new(
                "preview-as-text",
                strings::EDIT_AS_TEXT,
                ButtonKind::Secondary,
            );
            parts.push(button.on_click(click).into_any_element());
        }
        if ready.is_some() && matches!(open.gallery.place, Place::Remote(_)) {
            let click = cx.listener(|this, _, _, cx| this.download(cx));
            let button =
                ActionButton::new("preview-download", strings::DOWNLOAD, ButtonKind::Secondary);
            parts.push(button.on_click(click).into_any_element());
        }
        parts
    }

    fn paging(open: &Open, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let (at, count) = (open.gallery.at, open.gallery.pictures.len());
        let page = |id, icon, label, forward, enabled| {
            let click = cx.listener(move |this, _, window, cx| this.page(forward, window, cx));
            IconButton::new(id, icon, label, click)
                .enabled(enabled)
                .into_any_element()
        };
        let before = page(
            "preview-before",
            "back",
            strings::PICTURE_BEFORE_TIP,
            false,
            at > 0,
        );
        let after = page(
            "preview-after",
            "forward",
            strings::PICTURE_AFTER_TIP,
            true,
            at + 1 < count,
        );
        let place = strings::picture_of(at + 1, count);
        vec![before, fact("preview-place", place, cx), after]
    }
}
