//! The current folder, as a row of clickable steps or as a field to type it into.

use std::{cell::Cell, rc::Rc};

use super::{DropTarget, file_name, text_menu::field_menu};
use gpui_kit::{
    AnyElement, App, ClickEvent, Div, Entity, InteractiveElement as _, IntoElement, MouseButton,
    ParentElement as _, SharedString, Stateful, StatefulInteractiveElement as _, Styled as _,
    Window, base::Button, base::TestSupportExt as _, canvas, component::input::Input, div, font,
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
/// Text size of the steps, the one of the whole window.
const TEXT_SIZE: f32 = 13.;
/// What a step takes besides its name: the padding of its button and two borders.
const STEP_FRAME: f32 = 13.;
/// Width of the button that may stand at the right end.
const TRAILING: f32 = 26.;

/// The steps of a path, top folder first. `on_pick` receives the index of the clicked step
/// and `on_edit` is called for a click on the free room behind the steps, named `edit_id`.
/// `targets` says what a step does with what is let go over it. `trailing` stands at the
/// right end, for what belongs to the folder. `drawn` keeps the width of the bar from one
/// frame to the next, so that folders are left out before their names get cut.
pub fn path_bar<T: 'static>(
    (id, edit_id): (&'static str, &'static str),
    steps: &[SharedString],
    (on_pick, mut targets): (
        impl Fn(usize, &mut Window, &mut App) + Clone + 'static,
        impl FnMut(usize) -> Option<DropTarget<T>>,
    ),
    on_edit: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    (trailing, drawn): (Option<AnyElement>, Rc<Cell<f32>>),
    cx: &App,
) -> AnyElement {
    let c = theme::current(cx).colors.clone();
    // A folder is named by whoever made it.
    let steps: Vec<_> = steps.iter().cloned().map(file_name::shown).collect();
    let count = fitting(&steps, drawn.get(), trailing.is_some(), cx);
    let visible = shown(&steps, count);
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
        .relative()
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
        .child(measure(drawn))
        .children(buttons)
        .child(room)
        .children(trailing)
        .into_any_element()
}

/// Notes how wide the bar is drawn, and draws again when that has changed.
fn measure(drawn: Rc<Cell<f32>>) -> impl IntoElement {
    canvas(
        move |bounds, window, cx| {
            let width = f32::from(bounds.size.width);
            if (drawn.replace(width) - width).abs() > 0.5 {
                window.defer(cx, |window, _| window.refresh());
            }
        },
        |_, (), _, _| {},
    )
    .absolute()
    .inset_0()
}

/// How many steps a bar that is `width` wide can show in full. Before it has been drawn
/// its width is not known, and only their number counts.
fn fitting(steps: &[SharedString], width: f32, trailing: bool, cx: &App) -> usize {
    if width <= 0. {
        return STEPS_SHOWN;
    }
    let text = cx.text_system();
    let family = theme::current(cx).appearance.typeface.family();
    let font = text.resolve_font(&font(family));
    let length = |name: &str| -> f32 {
        let of = |letter| {
            let advance = text.advance(font, px(TEXT_SIZE), letter);
            advance.map_or(TEXT_SIZE, |size| f32::from(size.width))
        };
        name.chars().map(of).sum()
    };
    let slash = length("/");
    let mut widths: Vec<f32> = steps
        .iter()
        .map(|step| length(step) + STEP_FRAME + slash)
        .collect();
    // The current folder has its own limit and is cut at it.
    if let Some(current) = widths.last_mut() {
        *current = current.min(width * CURRENT_SHARE);
    }
    let ellipsis = length("…") + STEP_FRAME + slash;
    let end = if trailing { TRAILING + 1. } else { 5. };
    kept(&widths, ellipsis, width - 5. - end - EDIT_ROOM)
}

/// How many steps, from the current folder upwards, fit into `room`: at least that one and
/// at most [`STEPS_SHOWN`]. `ellipsis` is the width of what stands for the others.
fn kept(widths: &[f32], ellipsis: f32, room: f32) -> usize {
    let most = widths.len().min(STEPS_SHOWN);
    let mut used = widths.last().copied().unwrap_or_default();
    let mut kept = 1;
    while kept < most {
        let next = widths[widths.len() - kept - 1];
        let left_out = widths.len() > kept + 1;
        if used + next + if left_out { ellipsis } else { 0. } > room {
            break;
        }
        used += next;
        kept += 1;
    }
    kept.min(most)
}

/// The last `count` steps, each with its index in the whole path.
fn shown(steps: &[SharedString], count: usize) -> Vec<(usize, SharedString)> {
    let first = steps.len().saturating_sub(count);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folders_above_give_way_before_a_name_is_cut() {
        let widths = [40., 100., 100., 100., 80.];
        assert_eq!(kept(&widths, 20., 1000.), STEPS_SHOWN);
        assert_eq!(kept(&widths, 20., 300.), 3);
        assert_eq!(kept(&widths, 20., 299.), 2);
        assert_eq!(kept(&widths, 20., 10.), 1);
    }

    #[test]
    fn a_short_path_needs_no_room_for_an_ellipsis() {
        assert_eq!(kept(&[30., 30.], 20., 60.), 2);
        assert_eq!(kept(&[30.], 20., 0.), 1);
        assert_eq!(kept(&[], 20., 100.), 0);
    }

    #[test]
    fn the_ellipsis_leads_to_the_deepest_folder_left_out() {
        let steps: Vec<SharedString> = vec!["C:".into(), "Users".into(), "du".into()];
        let labels: Vec<_> = shown(&steps, 1)
            .into_iter()
            .map(|(index, label)| (index, label.to_string()))
            .collect();
        assert_eq!(labels, [(1, "…".to_owned()), (2, "du".to_owned())]);
        assert_eq!(shown(&steps, 3).len(), 3);
    }
}
