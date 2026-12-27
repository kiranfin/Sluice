//! What a search found: one line per hit, one of them chosen with the arrow keys.

use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, InteractiveElement as _, IntoElement, ParentElement as _, Role, ScrollHandle,
    SharedString, StatefulInteractiveElement as _, Styled as _, Svg, Window, base::Button, div,
    prelude::FluentBuilder as _, px,
};

use super::{GUTTER, Scrolled, file_name::shown};
use crate::theme;

/// The list keeps this height, so that the dialog does not jump while typing.
const HEIGHT: f32 = 270.;

/// One thing that was found.
pub struct Hit {
    /// What kind of thing it is.
    pub icon: Svg,
    /// Its name.
    pub label: SharedString,
    /// Where it is, on the right.
    pub place: SharedString,
}

type PickHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// The hits with the one at `chosen` marked; without any, `empty` says what to do. `scroll`
/// belongs to the view, which scrolls to the chosen line, and `on_pick` gets the line that
/// was clicked.
pub fn hit_list(
    hits: Vec<Hit>,
    chosen: usize,
    scroll: &ScrollHandle,
    empty: &'static str,
    on_pick: impl Fn(usize, &mut Window, &mut App) + 'static,
    cx: &App,
) -> AnyElement {
    let c = theme::current(cx).colors.clone();
    let nothing = hits.is_empty();
    let on_pick: PickHandler = Rc::new(on_pick);
    let rows = hits.into_iter().enumerate().map(|(index, hit)| {
        let on_pick = Rc::clone(&on_pick);
        let (label, place) = (shown(hit.label), shown(hit.place));
        let current = index == chosen;
        let (selection, control) = (c.selection, c.control);
        Button::new(("hit", index))
            .accessibility_label(format!("{label}, {place}"))
            .role(Role::ListBoxOption)
            .aria_selected(current)
            .selected(current)
            .focusable(false)
            .w_full()
            .h(px(30.))
            .flex_shrink_0()
            .justify_start()
            .gap(px(9.))
            .px(px(9.))
            .rounded(px(7.))
            .when(current, |this| this.bg(selection))
            .hover(move |style| if current { style } else { style.bg(control) })
            .on_click(move |_, window, cx| on_pick(index, window, cx))
            .child(hit.icon)
            .child(div().flex_1().min_w_0().truncate().child(label))
            .child(div().flex_shrink_0().text_color(c.muted).child(place))
    });
    let column = div()
        .flex()
        .flex_col()
        .p(px(4.))
        .pr(px(GUTTER))
        .rounded(px(8.))
        .bg(c.bg)
        .children(rows)
        .when(nothing, |this| {
            this.child(div().p(px(8.)).text_color(c.muted).child(empty))
        });
    Scrolled::tracked("hits", column, scroll)
        .h(px(HEIGHT))
        .flex_shrink_0()
        .into_any_element()
}
