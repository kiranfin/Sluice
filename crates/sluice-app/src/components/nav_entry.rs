//! One server in the list on the left, with its name or only its icon.

use gpui_kit::{
    App, ClickEvent, ElementId, FontWeight, InteractiveElement as _, IntoElement, MouseButton,
    MouseDownEvent, ParentElement as _, Pixels, Point, RenderOnce, SharedString,
    StatefulInteractiveElement as _, Styled as _, Svg, Window, base::Button, div,
    prelude::FluentBuilder as _, px,
};

use super::{icon::hint, live::live_edge};
use crate::{strings, theme};

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
type MenuHandler = Box<dyn Fn(Point<Pixels>, &mut Window, &mut App)>;

/// How much of the entry there is room for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Shape {
    /// Icon and name.
    Named,
    /// The same, set in below the heading of its group.
    Indented,
    /// Only the icon.
    Icon,
}

/// An icon and a name, with a dot for a live connection. In a narrow list the name is the
/// tooltip and the dot sits on the corner of the icon.
#[derive(IntoElement)]
pub struct NavEntry {
    id: ElementId,
    icon: Svg,
    label: SharedString,
    current: bool,
    connected: bool,
    production: bool,
    shape: Shape,
    /// One entry of a list that is one stop of the keyboard, and whether the keys are on
    /// it.
    listed: Option<bool>,
    on_click: ClickHandler,
    on_menu: Option<MenuHandler>,
}

impl NavEntry {
    /// An entry that calls `on_click`.
    pub fn new(
        id: impl Into<ElementId>,
        icon: Svg,
        label: impl Into<SharedString>,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            icon,
            label: label.into(),
            current: false,
            connected: false,
            production: false,
            shape: Shape::Named,
            listed: None,
            on_click: Box::new(on_click),
            on_menu: None,
        }
    }

    /// Marks the entry on screen.
    #[must_use]
    pub fn current(mut self, current: bool) -> Self {
        self.current = current;
        self
    }

    /// Called when the right button goes down, with the place for the menu.
    #[must_use]
    pub fn on_menu(
        mut self,
        on_menu: impl Fn(Point<Pixels>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_menu = Some(Box::new(on_menu));
        self
    }

    /// Makes it part of a list that takes the keyboard as a whole; `cursor` rings it.
    #[must_use]
    pub fn listed(mut self, cursor: bool) -> Self {
        self.listed = Some(cursor);
        self
    }

    /// Shows only the icon, for a narrow list.
    #[must_use]
    pub fn icon_only(mut self, icon_only: bool) -> Self {
        if icon_only {
            self.shape = Shape::Icon;
        }
        self
    }

    /// Sets the entry in, below the heading of its group; a list of icons has none.
    #[must_use]
    pub fn indented(mut self, indented: bool) -> Self {
        if indented && self.shape == Shape::Named {
            self.shape = Shape::Indented;
        }
        self
    }

    /// Gives a live server its red edge, and says so in the tooltip and the name.
    #[must_use]
    pub fn production(mut self, production: bool) -> Self {
        self.production = production;
        self
    }

    /// Shows the green dot of a live connection.
    #[must_use]
    pub fn connected(mut self, connected: bool) -> Self {
        self.connected = connected;
        self
    }
}

/// The dot that stands for a connection: filled while it is there, hollow once it is not,
/// so that the two differ by more than their color.
pub fn connection_dot(live: bool, cx: &App) -> impl IntoElement + use<> {
    let c = &theme::current(cx).colors;
    div()
        .flex_shrink_0()
        .size(px(7.))
        .rounded(px(7.))
        .map(|this| {
            if live {
                this.bg(c.ok)
            } else {
                this.border_1().border_color(c.muted)
            }
        })
}

fn on_right_click(entry: Button, on_menu: MenuHandler) -> Button {
    entry.on_mouse_down(
        MouseButton::Right,
        move |event: &MouseDownEvent, window, cx| {
            // The entry must not take the keyboard from the menu it opens.
            window.prevent_default();
            on_menu(event.position, window, cx);
        },
    )
}

impl RenderOnce for NavEntry {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = theme::current(cx).colors.clone();
        let dot = self.connected.then(|| connection_dot(true, cx));
        let narrow = self.shape == Shape::Icon;
        let indented = self.shape == Shape::Indented;
        let edge = self.production.then(|| live_edge(0., cx));
        let named: SharedString = if self.production {
            strings::live_name(&self.label).into()
        } else {
            self.label.clone()
        };
        let tip = (narrow || self.production).then(|| named.clone());
        let ring = match self.listed {
            Some(true) => c.accent.into(),
            _ => gpui_kit::transparent_black(),
        };
        Button::new(self.id)
            .focusable(self.listed.is_none())
            .accessibility_label(named)
            .when(self.listed == Some(true), |this| {
                this.aria_active_descendant()
            })
            .selected(self.current)
            .relative()
            .w_full()
            .h(px(30.))
            .flex_shrink_0()
            .when(!narrow, |this| this.justify_start().gap(px(9.)).px(px(9.)))
            .when(indented, |this| this.pl(px(18.)))
            .when_some(tip, |this, tip| this.tooltip(hint(tip)))
            .rounded(px(8.))
            .border_1()
            .border_color(ring)
            .focus_visible(move |style| style.border_color(c.accent))
            .hover(move |style| style.bg(c.control))
            .when(self.current, |this| {
                this.bg(c.control).font_weight(FontWeight::MEDIUM)
            })
            .on_click(self.on_click)
            .when_some(self.on_menu, on_right_click)
            .children(edge)
            .child(self.icon)
            .map(|this| {
                if narrow {
                    let corner = div().absolute().top(px(3.)).right(px(3.));
                    this.children(dot.map(|dot| corner.child(dot)))
                } else {
                    this.child(div().flex_1().min_w_0().truncate().child(self.label))
                        .children(dot)
                }
            })
    }
}
