//! Dragging a tab to another place in its strip.

use std::rc::Rc;

use gpui_kit::{
    App, AppContext as _, InteractiveElement, SharedString, StatefulInteractiveElement as _,
    Styled as _, base::Button, px,
};

use super::{TabActions, TabLook};
use crate::{components::DragChip, theme};

/// A tab that is being dragged.
struct TabDrag {
    /// Tabs only move within their own strip.
    strip: &'static str,
    from: usize,
}

/// `button` picks up the tab at `index`.
pub(super) fn carried(
    button: Button,
    look: &'static TabLook,
    index: usize,
    label: SharedString,
) -> Button {
    let drag = TabDrag {
        strip: look.strip,
        from: index,
    };
    button.on_drag(drag, move |_, grab, _, cx| {
        let chip = DragChip::new(label.clone(), grab, cx);
        cx.new(|_| chip)
    })
}

/// The tab at `index` takes one of its strip that is let go over it, which then stands
/// where this one was.
pub(super) fn landing<E: InteractiveElement>(
    tab: E,
    look: &'static TabLook,
    index: usize,
    actions: &Rc<TabActions>,
    cx: &App,
) -> E {
    let accent = theme::current(cx).colors.accent;
    let strip = look.strip;
    let actions = Rc::clone(actions);
    tab.can_drop(move |value, _, _| {
        let drag = value.downcast_ref::<TabDrag>();
        drag.is_some_and(|drag| drag.strip == strip && drag.from != index)
    })
    // A line on the side the dragged tab will come to stand on.
    .drag_over::<TabDrag>(move |style, drag, _, _| {
        let style = style.border_color(accent);
        if drag.from < index {
            style.border_r(px(2.))
        } else {
            style.border_l(px(2.))
        }
    })
    .on_drop(move |drag: &TabDrag, window, cx| {
        (actions.move_to)(drag.from, index, window, cx);
    })
}
