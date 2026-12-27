//! Tabs side by side: one per connection in the title line, one per file in the editor.

mod reorder;

use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, FontWeight, InteractiveElement as _, IntoElement, MouseButton, MouseDownEvent,
    ParentElement as _, Pixels, Point, ScrollHandle, SharedString, StatefulInteractiveElement as _,
    Styled, Window, base::Button, base::TestSupportExt as _, div, prelude::FluentBuilder as _, px,
};
use sluice_core::FileKind;

use super::{
    connection_dot,
    file_name::shown,
    icon::{file_icon, hint, icon},
    live::live_edge,
};
use crate::theme;

/// What tells one strip from another: its ids, and the size of its tabs.
pub struct TabLook {
    strip: &'static str,
    tab: &'static str,
    cross: &'static str,
    /// The dot on the tab on screen, if that one holds something that is not saved.
    unsaved: &'static str,
    /// How wide a tab is, and how narrow it gets before the strip scrolls.
    width: f32,
    minimum: f32,
}

/// The tabs of the connections.
pub const CONNECTION_TABS: TabLook = TabLook {
    strip: "tabs",
    tab: "tab",
    cross: "close-tab",
    unsaved: "tab-unsaved",
    width: 150.,
    minimum: 104.,
};

/// The tabs of the files in the editor, whose names are longer.
pub const FILE_TABS: TabLook = TabLook {
    strip: "editor-tabs",
    tab: "editor-tab",
    cross: "close-editor-tab",
    unsaved: "editor-unsaved",
    width: 180.,
    minimum: 116.,
};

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
    /// A file that is as it was saved, by its kind.
    File(FileKind),
    /// A file is on its way to this PC.
    Loading,
    /// A file holds something that is not saved.
    Unsaved,
    /// Something did not arrive, or waits for a word.
    Trouble,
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

/// From one position to another.
type TabMoveHandler = Box<dyn Fn(usize, usize, &mut Window, &mut App)>;

/// What can be done with a tab, told by its position.
pub struct TabActions {
    /// Brings it to the front.
    pub show: TabHandler,
    /// Closes it, by the cross or the middle button.
    pub close: TabHandler,
    /// The right button went down at that place.
    pub menu: TabMenuHandler,
    /// Takes it to another position, where it was dragged to.
    pub move_to: TabMoveHandler,
    /// The label of the close buttons.
    pub close_label: SharedString,
}

/// The tabs side by side. `scroll` keeps the place when there are more than fit.
pub fn tab_strip(
    look: &'static TabLook,
    tabs: Vec<TabItem>,
    scroll: &ScrollHandle,
    actions: TabActions,
    cx: &App,
) -> AnyElement {
    let actions = Rc::new(actions);
    let tabs = tabs.into_iter().enumerate().map(|(index, mut item)| {
        // The tabs of the editor are named after files of the server.
        (item.label, item.state) = (shown(item.label), shown(item.state));
        tab(look, index, &item, &actions, cx)
    });
    div()
        .id(look.strip)
        .min_w_0()
        .flex()
        .gap(px(3.))
        .overflow_x_scroll()
        .track_scroll(scroll)
        .children(tabs)
        .into_any_element()
}

/// The unsaved dot of the tab on screen, which `id` names.
fn unsaved_dot(id: Option<&'static str>, cx: &App) -> AnyElement {
    let color = theme::current(cx).colors.status_changed;
    let dot = div().size(px(8.)).flex_shrink_0().rounded_full().bg(color);
    match id {
        Some(id) => dot.id(id).test_support().into_any_element(),
        None => dot.into_any_element(),
    }
}

fn sign(sign: TabSign, dot: Option<&'static str>, cx: &App) -> Option<AnyElement> {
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
        TabSign::File(kind) => Some(file_icon(kind, cx).size(px(14.)).into_any_element()),
        TabSign::Loading => Some(icon("download", c.accent).size(px(13.)).into_any_element()),
        TabSign::Unsaved => Some(unsaved_dot(dot, cx)),
        TabSign::Trouble => Some(icon("warn", c.bad).size(px(14.)).into_any_element()),
    }
}

fn tab(
    look: &'static TabLook,
    index: usize,
    item: &TabItem,
    actions: &Rc<TabActions>,
    cx: &App,
) -> AnyElement {
    let c = theme::current(cx).colors.clone();
    let group = SharedString::from(format!("{}-{index}", look.tab));
    let dot = item.current.then_some(look.unsaved);
    let main = main_button((look.tab, index), item, dot, actions, cx);
    let main = reorder::carried(main, look, index, item.label.clone());
    let id = (look.cross, index);
    let close = close_button(id, group.clone(), item.current, actions, cx);
    let (menu, middle) = (Rc::clone(actions), Rc::clone(actions));
    let holder = div()
        .relative()
        .group(group)
        .w(px(look.width))
        .min_w(px(look.minimum))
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
        .children(item.production.then(|| live_edge(1., cx)));
    reorder::landing(holder, look, index, actions, cx).into_any_element()
}

/// The tab without its cross: what is clicked to bring it to the front.
fn main_button(
    (tab, index): (&'static str, usize),
    item: &TabItem,
    dot: Option<&'static str>,
    actions: &Rc<TabActions>,
    cx: &App,
) -> Button {
    let c = theme::current(cx).colors.clone();
    let name = SharedString::from(format!("{}, {}", item.label, item.state));
    let show = Rc::clone(actions);
    Button::new((tab, index))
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
        .tooltip(hint(item.state.clone()))
        .on_click(move |_, window, cx| (show.show)(index, window, cx))
        .children(sign(item.sign, dot, cx))
        .child(div().min_w_0().truncate().child(item.label.clone()))
        .children(item.number.map(|number| {
            div()
                .flex_shrink_0()
                .text_size(px(12.))
                .child(format!("({number})"))
        }))
}

/// The cross. Only the tab on screen keeps room for it; on the others it lies over the end of
/// the name while the pointer is there.
fn close_button(
    (cross, index): (&'static str, usize),
    group: SharedString,
    current: bool,
    actions: &Rc<TabActions>,
    cx: &App,
) -> impl IntoElement + use<> {
    let c = &theme::current(cx).colors;
    let (backdrop, hover, muted) = (c.control, c.control_hover, c.muted);
    let label = actions.close_label.clone();
    let close = Rc::clone(actions);
    Button::new((cross, index))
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
