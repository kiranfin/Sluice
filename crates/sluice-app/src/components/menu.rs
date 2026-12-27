//! Menus: the ones below the title bar and those of the right mouse button.

use std::rc::Rc;

use gpui_kit::{
    Anchor, AnyElement, App, Context, DismissEvent, Edges, Entity, FocusHandle, Focusable as _,
    IntoElement, ParentElement as _, Pixels, Point, SharedString, Styled as _, Subscription,
    Window, anchored,
    component::menu::{PopupMenu, PopupMenuItem},
    deferred, div,
    prelude::FluentBuilder as _,
    px,
};

use super::{file_name::shown, rem_scope::RemScope};
use crate::theme;

pub(super) type Handler = Rc<dyn Fn(&mut Window, &mut App)>;

/// What a menu leaves of the window's height: the title line above it and a bit below.
const MARGIN: f32 = 48.;
/// Size of an entry's text.
const TEXT: f32 = 13.;
/// Space of its own beside an entry's text, on top of what the toolkit leaves.
const INSET: f32 = 4.;
/// The toolkit draws the entry of a submenu itself, with its text at this many `rem`.
const SUBMENU_TEXT_REM: f32 = 0.875;

/// One line of a menu.
pub enum MenuLine {
    /// Something that can be chosen.
    Item(MenuItem),
    /// Says what the lines below it are about.
    Heading(SharedString),
    /// A line between groups.
    Separator,
    /// An entry that opens further lines beside it.
    Submenu(SharedString, Rc<[MenuLine]>),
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

    fn build(&self, inset: f32) -> PopupMenuItem {
        let (label, shortcut, enabled) = (self.label.clone(), self.shortcut.clone(), self.enabled);
        let on_click = self.on_click.clone();
        PopupMenuItem::element(move |_, cx| {
            content(label.clone(), shortcut.clone(), (enabled, inset), cx)
        })
        .accessibility_label(self.label.clone())
        .disabled(!self.enabled)
        .checked(self.checked)
        .on_click(move |_, window, cx| on_click(window, cx))
    }
}

/// What every menu starts with. `back` gets the keyboard again once the menu is gone.
fn framed(menu: PopupMenu, back: Option<FocusHandle>) -> PopupMenu {
    menu.min_w(px(220.))
        .when_some(back, PopupMenu::action_context)
}

/// Puts `line` at the end of `menu`.
fn add(
    menu: PopupMenu,
    line: &MenuLine,
    (back, inset): (Option<&FocusHandle>, f32),
    window: &mut Window,
    cx: &mut Context<PopupMenu>,
) -> PopupMenu {
    match line {
        MenuLine::Item(item) => menu.item(item.build(inset)),
        MenuLine::Separator => menu.separator(),
        MenuLine::Heading(text) => menu.label(text.clone()),
        MenuLine::Submenu(label, lines) => {
            let (lines, back) = (lines.clone(), back.cloned());
            menu.submenu(label.clone(), window, cx, move |menu, window, cx| {
                lines.iter().fold(framed(menu, back.clone()), |menu, line| {
                    add(menu, line, (back.as_ref(), inset), window, cx)
                })
            })
        }
    }
}

fn content(
    label: SharedString,
    shortcut: Option<SharedString>,
    (enabled, inset): (bool, f32),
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
        .px(px(inset))
        .text_size(px(TEXT))
        .when(!enabled, |this| this.opacity(0.6))
        .child(shown(label))
        .children(shortcut.map(|key| div().text_size(px(12.)).text_color(c.muted).child(key)))
}

/// A menu on screen. Views keep it until it reports that it was closed.
pub struct OpenMenu {
    menu: Entity<PopupMenu>,
    position: Option<Point<Pixels>>,
    upward: bool,
    /// Another size of `rem`, for a menu with a submenu.
    rem: Option<Pixels>,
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
        // The entry of a submenu takes no look of its own, so the menu comes to it: the
        // toolkit's text gets our size, and ours loses the inset that entry does not have.
        let nested = lines
            .iter()
            .any(|line| matches!(line, MenuLine::Submenu(..)));
        let rem = nested.then(|| px(TEXT / SUBMENU_TEXT_REM));
        let inset = if nested { 0. } else { INSET };
        let menu = PopupMenu::build(window, cx, move |menu, window, cx| {
            let menu = framed(menu, back.clone()).max_h(height).scrollable(true);
            lines.iter().fold(menu, |menu, line| {
                add(menu, line, (back.as_ref(), inset), window, cx)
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
            rem,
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
        deferred(RemScope::new(self.rem, place.child(self.menu.clone())))
            .with_priority(1)
            .into_any_element()
    }
}
