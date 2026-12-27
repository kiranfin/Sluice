//! The current folder, as a row of clickable steps or as a field to type it into.

use super::{DropTarget, text_menu::field_menu};
use gpui_kit::{
    AnyElement, App, ClickEvent, Div, Entity, InteractiveElement as _, IntoElement as _,
    MouseButton, ParentElement as _, SharedString, Stateful, StatefulInteractiveElement as _,
    Styled as _, Window, base::Button, base::TestSupportExt as _, component::input::Input, div,
    prelude::FluentBuilder as _, px, relative,
};

use super::FieldState;
use crate::theme;

/// Longest path shown in full; deeper ones drop their first steps.
const STEPS_SHOWN: usize = 4;
/// Room that is left to click into, however long the path is.
const EDIT_ROOM: f32 = 24.;
/// Largest part of the bar the current folder takes before its name is cut.
const CURRENT_SHARE: f32 = 0.65;

/// The steps of a path, top folder first. `on_pick` receives the index of the clicked step
/// and `on_edit` is called for a click on the free room behind the steps, named `edit_id`.
/// `targets` says what a step does with what is let go over it. `trailing` stands at the
/// right end, for what belongs to the folder.
pub fn path_bar<T: 'static>(
    (id, edit_id): (&'static str, &'static str),
    steps: &[SharedString],
    (on_pick, mut targets): (
        impl Fn(usize, &mut Window, &mut App) + Clone + 'static,
        impl FnMut(usize) -> Option<DropTarget<T>>,
    ),
    on_edit: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    trailing: Option<AnyElement>,
    cx: &App,
) -> AnyElement {
    let c = theme::current(cx).colors.clone();
    let visible = shown(steps);
    let last = visible.len().saturating_sub(1);
    // The root is written as a slash itself and needs none after it.
    let after_step: Vec<_> = std::iter::once(false)
        .chain(visible.iter().map(|(_, label)| label.as_ref() != "/"))
        .collect();
    let buttons = visible.into_iter().zip(after_step).enumerate().map(
        |(position, ((index, label), slash))| {
            let current = position == last;
            let step = step((id, index), label, current, on_pick.clone(), cx);
            let step = holder((edit_id, index), step, targets(index), cx);
            let separator = slash.then(|| div().text_color(c.muted).opacity(0.6).child("/"));
            div()
                .flex()
                .min_w_0()
                .items_center()
                // The folder on screen keeps its name, the steps above it give way first.
                .when(current, |this| {
                    this.flex_shrink_0().max_w(relative(CURRENT_SHARE))
                })
                .children(separator)
                .child(step)
        },
    );
    let room = div()
        .id(edit_id)
        .flex_1()
        .min_w(px(EDIT_ROOM))
        .h_full()
        .cursor_text()
        .on_click(on_edit)
        .test_support();
    div()
        .h(px(28.))
        .flex_1()
        .min_w_0()
        .flex()
        .items_center()
        .overflow_hidden()
        .pl(px(5.))
        .pr(px(if trailing.is_some() { 1. } else { 5. }))
        .rounded(px(8.))
        .bg(c.control)
        .children(buttons)
        .child(room)
        .children(trailing)
        .into_any_element()
}

/// The steps that fit, each with its index in the whole path.
fn shown(steps: &[SharedString]) -> Vec<(usize, SharedString)> {
    let first = steps.len().saturating_sub(STEPS_SHOWN);
    // With steps left out, the ellipsis leads to the deepest one of them.
    let skipped = (first > 0).then(|| (first - 1, SharedString::from("…")));
    let rest = steps.iter().cloned().enumerate().skip(first);
    skipped.into_iter().chain(rest).collect()
}

/// The button of one folder; `current` is the one on screen.
fn step(
    id: (&'static str, usize),
    label: SharedString,
    current: bool,
    on_pick: impl Fn(usize, &mut Window, &mut App) + 'static,
    cx: &App,
) -> Button {
    let c = theme::current(cx).colors.clone();
    let index = id.1;
    Button::new(id)
        .accessibility_label(label.clone())
        .min_w_0()
        .h(px(22.))
        .px(px(4.))
        .rounded(px(6.))
        .border_1()
        .border_color(gpui_kit::transparent_black())
        .focus_visible(move |style| style.border_color(c.accent))
        .text_color(if current { c.text } else { c.muted })
        .hover(move |style| style.bg(c.control_hover).text_color(c.text))
        .on_click(move |_, window, cx| on_pick(index, window, cx))
        .child(div().truncate().line_height(px(18.)).child(label))
}

/// Holds a step and takes what is let go over it.
fn holder<T: 'static>(
    id: (&'static str, usize),
    step: Button,
    target: Option<DropTarget<T>>,
    cx: &App,
) -> Stateful<Div> {
    let holder = div()
        .id(id)
        .flex()
        .min_w_0()
        .rounded(px(6.))
        .border_1()
        .border_color(gpui_kit::transparent_black())
        .child(step);
    match target {
        Some(target) => target.attach(holder, cx),
        None => holder,
    }
}

/// The path bar while a folder is typed into it.
pub fn path_field(id: &'static str, state: &Entity<FieldState>, cx: &App) -> AnyElement {
    let c = &theme::current(cx).colors;
    div()
        .id(id)
        .test_support()
        .h(px(28.))
        .flex_1()
        .min_w_0()
        .flex()
        .items_center()
        .rounded(px(8.))
        .border_1()
        .border_color(c.accent)
        .bg(c.bg)
        // A right click in the field is not one in the list behind it.
        .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
        .child(
            Input::new(state)
                .context_menu(field_menu(state))
                .appearance(false)
                .text_size(px(13.)),
        )
        .into_any_element()
}
