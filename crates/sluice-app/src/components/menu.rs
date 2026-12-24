//! Menus: the ones below the title bar and those of the right mouse button.

use std::rc::Rc;

use gpui_kit::{
    Anchor, AnyElement, App, Context, DismissEvent, Edges, Entity, Focusable as _,
    InteractiveElement as _, IntoElement, ParentElement as _, Pixels, Point, RenderOnce,
    SharedString, Styled as _, Subscription, Window, anchored,
    base::Button,
    component::menu::{PopupMenu, PopupMenuItem},
    deferred, div,
    prelude::FluentBuilder as _,
    px,
};

use crate::theme;

type Handler = Rc<dyn Fn(&mut Window, &mut App)>;

/// What a menu leaves of the window's height: the title line above it and a bit below.
const MARGIN: f32 = 48.;

/// One line of a menu.
pub enum MenuLine {
    /// Something that can be chosen.
    Item(MenuItem),
    /// Says what the lines below it are about.
    Heading(SharedString),
    /// A line between groups.
    Separator,
}

/// Something that can be chosen from a menu.
pub struct MenuItem {
    label: SharedString,
    shortcut: Option<SharedString>,
    enabled: bool,
    checked: bool,
    on_click: Handler,
}

impl MenuItem {
    /// An entry that calls `on_click` and closes the menu.
    pub fn new(
        label: impl Into<SharedString>,
        on_click: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            shortcut: None,
            enabled: true,
            checked: false,
            on_click: Rc::new(on_click),
        }
    }

    /// The key that does the same, as text.
    #[must_use]
    pub fn shortcut(mut self, shortcut: Option<SharedString>) -> Self {
        self.shortcut = shortcut;
        self
    }

    /// A disabled entry is grey and cannot be chosen.
    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Puts a check mark in front.
    #[must_use]
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    fn build(self) -> PopupMenuItem {
        let (label, shortcut, enabled) = (self.label.clone(), self.shortcut, self.enabled);
        let on_click = self.on_click;
        PopupMenuItem::element(move |_, cx| content(label.clone(), shortcut.clone(), enabled, cx))
            .accessibility_label(self.label)
            .disabled(!self.enabled)
            .checked(self.checked)
            .on_click(move |_, window, cx| on_click(window, cx))
    }
}

fn content(
    label: SharedString,
    shortcut: Option<SharedString>,
    enabled: bool,
    cx: &App,
) -> impl IntoElement + use<> {
    let c = &theme::current(cx).colors;
    div()
        .h(px(28.))
        .flex_1()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(28.))
        .px(px(4.))
        .text_size(px(13.))
        .when(!enabled, |this| this.opacity(0.6))
        .child(label)
        .children(shortcut.map(|key| div().text_size(px(12.)).text_color(c.muted).child(key)))
}

/// A menu on screen. Views keep it until it reports that it was closed.
pub struct OpenMenu {
    menu: Entity<PopupMenu>,
    position: Option<Point<Pixels>>,
    upward: bool,
    _closed: Subscription,
}

impl OpenMenu {
    /// Opens a menu with the keyboard in it. Without a `position` it appears where its
    /// element is laid out. `on_close` has to drop it.
    pub fn new<T: 'static>(
        lines: Vec<MenuLine>,
        position: Option<Point<Pixels>>,
        on_close: impl Fn(&mut T, &mut Context<T>) + 'static,
        window: &mut Window,
        cx: &mut Context<T>,
    ) -> Self {
        // Left to itself the toolkit caps a long menu at half the window.
        let height = window.viewport_size().height - px(MARGIN);
        Self::capped(height, lines, position, on_close, window, cx)
    }

    /// Like [`Self::new`], but ending at `position` and scrolling above `height`: for a
    /// long list opened from the bottom of the window.
    pub fn above<T: 'static>(
        height: Pixels,
        lines: Vec<MenuLine>,
        position: Point<Pixels>,
        on_close: impl Fn(&mut T, &mut Context<T>) + 'static,
        window: &mut Window,
        cx: &mut Context<T>,
    ) -> Self {
        let mut menu = Self::capped(height, lines, Some(position), on_close, window, cx);
        menu.upward = true;
        menu
    }

    fn capped<T: 'static>(
        height: Pixels,
        lines: Vec<MenuLine>,
        position: Option<Point<Pixels>>,
        on_close: impl Fn(&mut T, &mut Context<T>) + 'static,
        window: &mut Window,
        cx: &mut Context<T>,
    ) -> Self {
        let back = window.focused(cx);
        let menu = PopupMenu::build(window, cx, move |menu, _, _| {
            let menu = menu
                .min_w(px(220.))
                .max_h(height)
                .scrollable(true)
                .when_some(back, PopupMenu::action_context);
            lines.into_iter().fold(menu, |menu, line| match line {
                MenuLine::Item(item) => menu.item(item.build()),
                MenuLine::Separator => menu.separator(),
                MenuLine::Heading(text) => menu.label(text),
            })
        });
        menu.focus_handle(cx).focus(window, cx);
        let closed = cx.subscribe(&menu, move |this, _, _: &DismissEvent, cx| {
            on_close(this, cx);
        });
        Self {
            menu,
            position,
            upward: false,
            _closed: closed,
        }
    }

    /// The menu above everything else, kept inside the window.
    #[must_use]
    pub fn element(&self) -> AnyElement {
        let place = anchored().snap_to_window_with_margin(Edges::all(px(6.)));
        let place = if self.upward {
            place.anchor(Anchor::BottomLeft)
        } else {
            place
        };
        let place = match self.position {
            Some(position) => place.position(position),
            None => place,
        };
        deferred(place.child(self.menu.clone()))
            .with_priority(1)
            .into_any_element()
    }
}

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
