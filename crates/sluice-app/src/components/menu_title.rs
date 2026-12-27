//! A word in the title bar that opens a menu.

use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce,
    SharedString, Styled as _, Window, base::Button, div, prelude::FluentBuilder as _, px,
};

use super::menu::Handler;
use crate::theme;

/// A word in the title bar that opens a menu.
#[derive(IntoElement)]
pub struct MenuTitle {
    id: &'static str,
    label: SharedString,
    menu: Option<AnyElement>,
    on_press: Handler,
    on_click: Handler,
    on_enter: Handler,
}

impl MenuTitle {
    /// `menu` is the open menu of this title. `on_press` comes before an open menu closes
    /// itself, `on_click` after, and `on_enter` when the pointer arrives.
    pub fn new(
        id: &'static str,
        label: impl Into<SharedString>,
        menu: Option<AnyElement>,
        on_press: impl Fn(&mut Window, &mut App) + 'static,
        on_click: impl Fn(&mut Window, &mut App) + 'static,
        on_enter: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id,
            label: label.into(),
            menu,
            on_press: Rc::new(on_press),
            on_click: Rc::new(on_click),
            on_enter: Rc::new(on_enter),
        }
    }
}

impl RenderOnce for MenuTitle {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        use gpui_kit::StatefulInteractiveElement as _;

        let c = theme::current(cx).colors.clone();
        let open = self.menu.is_some();
        let (on_press, on_click, on_enter) = (self.on_press, self.on_click, self.on_enter);
        let button = Button::new(self.id)
            .accessibility_label(self.label.clone())
            .selected(open)
            .h(px(26.))
            .px(px(8.))
            .rounded(px(7.))
            .border_1()
            .border_color(gpui_kit::transparent_black())
            .focus_visible(move |style| style.border_color(c.accent))
            .text_color(if open { c.text } else { c.muted })
            .when(open, |this| this.bg(c.control))
            .hover(move |style| style.bg(c.control).text_color(c.text))
            .capture_any_mouse_down(move |_, window, cx| on_press(window, cx))
            .on_hover(move |inside, window, cx| {
                if *inside {
                    on_enter(window, cx);
                }
            })
            .on_click(move |_, window, cx| on_click(window, cx))
            .child(self.label);
        let menu = self
            .menu
            .map(|menu| div().absolute().left_0().top(px(30.)).child(menu));
        div().relative().child(button).children(menu)
    }
}
