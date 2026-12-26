//! The tabs in the title line, one per connection.

use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, FontWeight, InteractiveElement as _, IntoElement, MouseButton, MouseDownEvent,
    ParentElement as _, Pixels, Point, ScrollHandle, SharedString, StatefulInteractiveElement as _,
    Styled, Window, base::Button, div, prelude::FluentBuilder as _, px,
};

use super::{
    connection_dot,
    icon::{hint, icon},
    live::live_edge,
};
use crate::theme;

/// How wide a tab is, and how narrow it gets before the strip scrolls.
const WIDTH: f32 = 150.;
const MINIMUM_WIDTH: f32 = 104.;

/// What the sign in front of a tab says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabSign {
    /// No server yet.
    Empty,
    /// A server that is not connected.
    Offline,
    /// Connected.
    Live,
    /// Something is being transferred.
    Busy,
    /// A question waits for an answer.
    Question,
}

/// One tab, already formatted.
pub struct TabItem {
    /// Server name.
    pub label: SharedString,
    /// Tells two tabs of one server apart, from the second on.
    pub number: Option<usize>,
    /// The sign in front.
    pub sign: TabSign,
    /// Tooltip, and with the label the name for screen readers.
    pub state: SharedString,
    /// Whether it is on screen.
    pub current: bool,
    /// Whether its server is a live one, which gives it a red edge.
    pub production: bool,
}

/// Something done to the tab at a position.
type TabHandler = Box<dyn Fn(usize, &mut Window, &mut App)>;
/// The same with a place on screen.
type TabMenuHandler = Box<dyn Fn(usize, Point<Pixels>, &mut Window, &mut App)>;

/// What can be done with a tab, told by its position.
pub struct TabActions {
    /// Brings it to the front.
    pub show: TabHandler,
    /// Closes it, by the cross or the middle button.
    pub close: TabHandler,
    /// The right button went down at that place.
    pub menu: TabMenuHandler,
    /// The label of the close buttons.
    pub close_label: SharedString,
}

/// The tabs side by side. `scroll` keeps the place when there are more than fit.
pub fn tab_strip(
    tabs: Vec<TabItem>,
    scroll: &ScrollHandle,
    actions: TabActions,
    cx: &App,
) -> AnyElement {
    let actions = Rc::new(actions);
    let tabs = tabs
        .into_iter()
        .enumerate()
        .map(|(index, item)| tab(index, item, &actions, cx));
    div()
        .id("tabs")
        .min_w_0()
        .flex()
        .gap(px(3.))
        .overflow_x_scroll()
        .track_scroll(scroll)
        .children(tabs)
        .into_any_element()
}

fn sign(sign: TabSign, cx: &App) -> Option<AnyElement> {
    let c = &theme::current(cx).colors;
    match sign {
        TabSign::Empty => None,
        TabSign::Offline => Some(connection_dot(false, cx).into_any_element()),
        TabSign::Live => Some(connection_dot(true, cx).into_any_element()),
        TabSign::Busy => Some(icon("upload", c.accent).size(px(13.)).into_any_element()),
        TabSign::Question => Some(
            icon("ask", c.status_changed)
                .size(px(14.))
                .into_any_element(),
        ),
    }
}

fn tab(index: usize, item: TabItem, actions: &Rc<TabActions>, cx: &App) -> AnyElement {
    let c = theme::current(cx).colors.clone();
    let group = SharedString::from(format!("tab-{index}"));
    let name = SharedString::from(format!("{}, {}", item.label, item.state));
    let show = Rc::clone(actions);
    let main = Button::new(("tab", index))
        .accessibility_label(name)
        .selected(item.current)
        .flex_1()
        .min_w_0()
        .h_full()
        .justify_start()
        .gap(px(8.))
        .pl(px(10.))
        .pr(px(4.))
        .rounded(px(8.))
        .border_1()
        .border_color(gpui_kit::transparent_black())
        .focus_visible(move |style| style.border_color(c.accent))
        .tooltip(hint(item.state))
        .on_click(move |_, window, cx| (show.show)(index, window, cx))
        .children(sign(item.sign, cx))
        .child(div().min_w_0().truncate().child(item.label))
        .children(item.number.map(|number| {
            div()
                .flex_shrink_0()
                .text_size(px(12.))
                .child(format!("({number})"))
        }));
    let close = close_button(index, group.clone(), item.current, actions, cx);
    let (menu, middle) = (Rc::clone(actions), Rc::clone(actions));
    div()
        .relative()
        .group(group)
        .w(px(WIDTH))
        .min_w(px(MINIMUM_WIDTH))
        .h(px(28.))
        .flex()
        .items_center()
        .rounded(px(8.))
        .text_color(if item.current { c.text } else { c.muted })
        .when(item.current, |this| {
            this.bg(c.control_hover).font_weight(FontWeight::MEDIUM)
        })
        .when(!item.current, |this| {
            this.hover(move |style| style.bg(c.control).text_color(c.text))
        })
        .on_mouse_down(
            MouseButton::Right,
            move |event: &MouseDownEvent, window, cx| {
                // The tab must not take the keyboard from the menu it opens.
                window.prevent_default();
                (menu.menu)(index, event.position, window, cx);
            },
        )
        .on_mouse_down(MouseButton::Middle, move |_, window, cx| {
            (middle.close)(index, window, cx);
        })
        .child(main)
        .child(close)
        .children(item.production.then(|| live_edge(1., cx)))
        .into_any_element()
}

/// The cross. Only the tab on screen keeps room for it; on the others it lies over the end of
/// the name while the pointer is there.
fn close_button(
    index: usize,
    group: SharedString,
    current: bool,
    actions: &Rc<TabActions>,
    cx: &App,
) -> impl IntoElement + use<> {
    let c = &theme::current(cx).colors;
    let (backdrop, hover, muted) = (c.control, c.control_hover, c.muted);
    let label = actions.close_label.clone();
    let close = Rc::clone(actions);
    Button::new(("close-tab", index))
        .accessibility_label(label.clone())
        .size(px(20.))
        .flex_shrink_0()
        .mr(px(5.))
        .ml(px(2.))
        .rounded(px(6.))
        .when(!current, |this| {
            this.absolute()
                .right(px(5.))
                .top(px(4.))
                .mr(px(0.))
                .bg(backdrop)
                .invisible()
                .group_hover(group, Styled::visible)
        })
        .hover(move |style| style.bg(hover))
        .tooltip(hint(label))
        .on_click(move |_, window, cx| (close.close)(index, window, cx))
        .child(icon("close", muted).size(px(12.)))
}
