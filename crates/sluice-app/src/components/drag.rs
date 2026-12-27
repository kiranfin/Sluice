//! Dragging files, and the places that take them.

use std::{cell::RefCell, path::PathBuf, rc::Rc};

use gpui_kit::{
    AnyElement, App, Context, ElementId, ExternalPaths, FontWeight, Global, InteractiveElement,
    IntoElement, ParentElement as _, Pixels, Point, Render, SharedString, Styled as _, Window, div,
    px,
};

use super::{file_name::shown, floating};
use crate::theme;

/// How far the label sits from the tip of the pointer, so that it never covers the target.
const CHIP_GAP: f32 = 12.;

/// What the chip says below its label: what letting go where the pointer is would do.
#[derive(Default)]
struct Said(Option<SharedString>);

impl Global for Said {}

/// Takes back what the chip says, as the pointer has moved on.
pub fn hush(cx: &mut App) {
    cx.default_global::<Said>().0 = None;
}

/// The label that follows the pointer while something is dragged.
pub struct DragChip {
    label: SharedString,
    /// Where inside the dragged element it was grabbed.
    grab: Point<Pixels>,
}

impl DragChip {
    /// A chip saying `label`, for an element grabbed at `grab`, at the start of a drag.
    #[must_use]
    pub fn new(label: impl Into<SharedString>, grab: Point<Pixels>, cx: &mut App) -> Self {
        hush(cx);
        Self {
            label: shown(label.into()),
            grab,
        }
    }
}

impl Render for DragChip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let said = cx.try_global::<Said>().and_then(|said| said.0.clone());
        let theme = theme::current(cx);
        let (text, muted) = (theme.colors.text, theme.colors.muted);
        let family = theme.appearance.typeface.family();
        let chip = floating(cx)
            .px(px(10.))
            .py(px(5.))
            .text_color(text)
            .font_family(family)
            .rounded(px(8.))
            .text_size(px(13.))
            .child(
                div()
                    .font_weight(FontWeight::MEDIUM)
                    .child(self.label.clone()),
            )
            .children(said.map(|said| div().text_color(muted).text_size(px(12.)).child(said)));
        // The toolkit places this view where the dragged element would be; the padding
        // moves the chip from there to the pointer.
        div()
            .pl(self.grab.x + px(CHIP_GAP))
            .pt(self.grab.y + px(CHIP_GAP))
            .child(chip)
    }
}

type Accepts<T> = Rc<dyn Fn(&T) -> bool>;
type OnItems<T> = Rc<dyn Fn(&T, &mut Window, &mut App)>;
type OnPaths = Rc<dyn Fn(&[PathBuf], &mut Window, &mut App)>;
type Says<T> = Rc<dyn Fn(&T) -> SharedString>;
type OnOver = Rc<dyn Fn(&mut App)>;

/// What a place does with what is let go over it: a dragged `T` of this app, or files from
/// the Explorer.
pub struct DropTarget<T> {
    accepts: Accepts<T>,
    on_items: OnItems<T>,
    on_paths: Option<OnPaths>,
    over: Option<(Says<T>, OnOver)>,
}

impl<T> Clone for DropTarget<T> {
    fn clone(&self) -> Self {
        Self {
            accepts: Rc::clone(&self.accepts),
            on_items: Rc::clone(&self.on_items),
            on_paths: self.on_paths.clone(),
            over: self.over.clone(),
        }
    }
}

impl<T: 'static> DropTarget<T> {
    /// Takes the dragged values that pass `accepts`.
    pub fn new(
        accepts: impl Fn(&T) -> bool + 'static,
        on_items: impl Fn(&T, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            accepts: Rc::new(accepts),
            on_items: Rc::new(on_items),
            on_paths: None,
            over: None,
        }
    }

    /// While a `T` it takes is over it, the chip says what `says` makes of it, and `on_over`
    /// learns that the pointer is here.
    #[must_use]
    pub fn over(
        mut self,
        says: impl Fn(&T) -> SharedString + 'static,
        on_over: impl Fn(&mut App) + 'static,
    ) -> Self {
        self.over = Some((Rc::new(says), Rc::new(on_over)));
        self
    }

    /// Also takes files dragged in from the Explorer.
    #[must_use]
    pub fn paths(mut self, on_paths: impl Fn(&[PathBuf], &mut Window, &mut App) + 'static) -> Self {
        self.on_paths = Some(Rc::new(on_paths));
        self
    }

    /// Makes `element` take drops and light up while something it takes is over it.
    pub(super) fn attach<E: InteractiveElement>(self, element: E, cx: &App) -> E {
        let c = &theme::current(cx).colors;
        let (fill, edge) = (c.selection, c.accent);
        let element = match self.over {
            Some(over) => follow(element, Rc::clone(&self.accepts), over),
            None => element,
        };
        let accepts = self.accepts;
        let takes_paths = self.on_paths.is_some();
        let on_items = self.on_items;
        let element = element
            .can_drop(move |value, _, _| match value.downcast_ref::<T>() {
                Some(items) => accepts(items),
                None => takes_paths && value.is::<ExternalPaths>(),
            })
            .drag_over::<T>(move |style, _, _, _| style.bg(fill).border_color(edge))
            .on_drop(move |items: &T, window, cx| on_items(items, window, cx));
        match self.on_paths {
            Some(on_paths) => element
                .drag_over::<ExternalPaths>(move |style, _, _, _| style.bg(fill).border_color(edge))
                .on_drop(move |dropped: &ExternalPaths, window, cx| {
                    on_paths(dropped.paths(), window, cx);
                }),
            None => element,
        }
    }
}

/// Keeps the chip and the owner told while the pointer is over `element`. Every move is
/// seen by all, and only then by those under the pointer, the innermost first.
fn follow<T: 'static, E: InteractiveElement>(
    element: E,
    accepts: Accepts<T>,
    (says, on_over): (Says<T>, OnOver),
) -> E {
    let welcome = Rc::new(RefCell::new(None));
    let heard = Rc::clone(&welcome);
    element
        .on_drag_move::<T>(move |event, _, cx| {
            let dragged = event.drag(cx);
            *heard.borrow_mut() = accepts(dragged).then(|| shown(says(dragged)));
        })
        .on_mouse_move(move |_, _, cx| {
            let Some(text) = welcome.borrow_mut().take() else {
                return;
            };
            if cx.default_global::<Said>().0.is_none() {
                cx.default_global::<Said>().0 = Some(text);
                on_over(cx);
            }
        })
}

/// `body` as a whole takes drops.
pub fn drop_zone<T: 'static>(
    id: impl Into<ElementId>,
    body: AnyElement,
    target: DropTarget<T>,
    cx: &App,
) -> AnyElement {
    let zone = div()
        .id(id.into())
        .size_full()
        .rounded(px(8.))
        .border_1()
        .border_color(gpui_kit::transparent_black())
        .child(body);
    target.attach(zone, cx).into_any_element()
}
