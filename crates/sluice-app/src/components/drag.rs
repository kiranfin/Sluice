//! Dragging files, and the places that take them.

use std::{path::PathBuf, rc::Rc};

use gpui_kit::{
    AnyElement, App, Context, ElementId, ExternalPaths, InteractiveElement, IntoElement,
    ParentElement as _, Pixels, Point, Render, SharedString, Styled as _, Window, div, px,
};

use super::floating;
use crate::theme;

/// How far the label sits from the tip of the pointer, so that it never covers the target.
const CHIP_GAP: f32 = 12.;

/// The label that follows the pointer while something is dragged.
pub struct DragChip {
    label: SharedString,
    /// Where inside the dragged element it was grabbed.
    grab: Point<Pixels>,
}

impl DragChip {
    /// A chip saying `label`, for an element grabbed at `grab`.
    #[must_use]
    pub fn new(label: impl Into<SharedString>, grab: Point<Pixels>) -> Self {
        Self {
            label: label.into(),
            grab,
        }
    }
}

impl Render for DragChip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = theme::current(cx);
        let text = theme.colors.text;
        let family = theme.appearance.typeface.family();
        let chip = floating(cx)
            .px(px(10.))
            .py(px(5.))
            .text_color(text)
            .font_family(family)
            .rounded(px(8.))
            .text_size(px(13.))
            .child(self.label.clone());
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

/// What a place does with what is let go over it: a dragged `T` of this app, or files from
/// the Explorer.
pub struct DropTarget<T> {
    accepts: Accepts<T>,
    on_items: OnItems<T>,
    on_paths: Option<OnPaths>,
}

impl<T> Clone for DropTarget<T> {
    fn clone(&self) -> Self {
        Self {
            accepts: Rc::clone(&self.accepts),
            on_items: Rc::clone(&self.on_items),
            on_paths: self.on_paths.clone(),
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
        }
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
