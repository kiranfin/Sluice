//! The current folder as a row of clickable steps.

use gpui_kit::{
    AnyElement, App, InteractiveElement as _, IntoElement as _, ParentElement as _, SharedString,
    Styled as _, Window, base::Button, div, px,
};

use crate::theme;

/// Longest path shown in full; deeper ones drop their first steps.
const STEPS_SHOWN: usize = 4;

/// The steps of a path, top folder first. `on_pick` receives the index of the clicked step.
pub fn path_bar(
    id: &'static str,
    steps: &[SharedString],
    on_pick: impl Fn(usize, &mut Window, &mut App) + Clone + 'static,
    cx: &App,
) -> AnyElement {
    let c = theme::current(cx).colors.clone();
    let first = steps.len().saturating_sub(STEPS_SHOWN);
    // With steps left out, the ellipsis leads to the deepest one of them.
    let skipped = (first > 0).then(|| (first - 1, SharedString::from("…")));
    let shown = steps.iter().cloned().enumerate().skip(first);
    let visible: Vec<_> = skipped.into_iter().chain(shown).collect();
    let last = visible.len().saturating_sub(1);
    // The root is written as a slash itself and needs none after it.
    let after_step: Vec<_> = std::iter::once(false)
        .chain(visible.iter().map(|(_, label)| label.as_ref() != "/"))
        .collect();
    let buttons = visible.into_iter().zip(after_step).enumerate().map(
        |(position, ((index, label), slash))| {
            let on_pick = on_pick.clone();
            let step = Button::new((id, index))
                .accessibility_label(label.clone())
                .min_w_0()
                .h(px(22.))
                .px(px(4.))
                .rounded(px(6.))
                .border_1()
                .border_color(gpui_kit::transparent_black())
                .focus_visible(move |style| style.border_color(c.accent))
                .text_color(if position == last { c.text } else { c.muted })
                .hover(move |style| style.bg(c.control_hover).text_color(c.text))
                .on_click(move |_, window, cx| on_pick(index, window, cx))
                .child(div().truncate().line_height(px(18.)).child(label));
            let separator = slash.then(|| div().text_color(c.muted).opacity(0.6).child("/"));
            div()
                .flex()
                .min_w_0()
                .items_center()
                .children(separator)
                .child(step)
        },
    );
    div()
        .h(px(28.))
        .flex_1()
        .min_w_0()
        .flex()
        .items_center()
        .overflow_hidden()
        .px(px(5.))
        .rounded(px(8.))
        .bg(c.control)
        .children(buttons)
        .into_any_element()
}
