//! Release notes as they are shown: paragraphs and points, with code set apart. The words
//! may come from the net, so they are cleaned like every other text of a server.

use std::ops::Range;

use gpui_kit::{
    AnyElement, App, FontWeight, HighlightStyle, InteractiveElement as _, IntoElement as _,
    ParentElement as _, SharedString, Styled as _, StyledText, div, px,
};
use sluice_core::NoteBlock;

use super::{
    file_name::shown_lines,
    said::{said, told},
};
use crate::theme;

/// The blocks of notes below each other. `id` keeps two lists with the same words apart.
pub fn release_notes(id: impl Into<SharedString>, blocks: &[NoteBlock], cx: &App) -> AnyElement {
    let c = &theme::current(cx).colors;
    let (code, dot_color) = (c.control_hover, c.muted);
    let id: SharedString = id.into();
    let lines = blocks.iter().enumerate().map(|(index, block)| {
        let words = shown_lines(block.text.clone().into());
        let marked = block.code.iter().map(|range: &Range<usize>| {
            let style = HighlightStyle {
                background_color: Some(code.into()),
                ..HighlightStyle::default()
            };
            (range.clone(), style)
        });
        let styled = StyledText::new(words.clone()).with_highlights(marked.collect::<Vec<_>>());
        let key =
            gpui_kit::ElementId::from((gpui_kit::ElementId::from(id.clone()), index.to_string()));
        let text = told(div().id(key), words).child(styled);
        if !block.point {
            return text.into_any_element();
        }
        let dot = div()
            .flex_shrink_0()
            .mt(px(7.))
            .size(px(4.))
            .rounded(px(2.))
            .bg(dot_color);
        let text = text.flex_1().min_w_0();
        div()
            .flex()
            .gap(px(9.))
            .pl(px(3.))
            .child(dot)
            .child(text)
            .into_any_element()
    });
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .children(lines)
        .into_any_element()
}

/// The number above the notes of one version, with a word beside it if `tag` names one.
pub fn version_heading(version: &str, tag: Option<SharedString>, cx: &App) -> AnyElement {
    let c = &theme::current(cx).colors;
    let number = said(version.to_owned())
        .text_size(px(15.))
        .font_weight(FontWeight::SEMIBOLD);
    let tag = tag.map(|tag| {
        said(tag)
            .px(px(7.))
            .rounded(px(6.))
            .bg(c.control_hover)
            .text_size(px(11.))
            .text_color(c.muted)
    });
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(number)
        .children(tag)
        .into_any_element()
}
