//! The thin bar beside whatever scrolls: it shows while the content moves and while the
//! pointer is over it, gets wider when grabbed, and a click beside its thumb goes there.

use gpui_kit::{
    App, Div, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, Refineable as _,
    RenderOnce, ScrollHandle, StatefulInteractiveElement as _, StyleRefinement, Styled,
    UniformList, UniformListScrollHandle, Window,
    base::TestSupportExt as _,
    component::scroll::{Scrollbar, ScrollbarAxis, ScrollbarHandle, ScrollbarMode},
    div, px, transparent_black,
};

use crate::theme;

/// The strip at the right that the bar is drawn in. Whatever scrolls leaves it free, so that
/// the bar covers no text and no button.
pub const GUTTER: f32 = 10.;

/// What scrolls, and by which handle.
enum Body {
    /// A column that this makes scroll, by the handle of its view or by one of its own.
    Column(Div, Option<ScrollHandle>),
    /// The same, across as well as down, for a picture.
    Both(Div, ScrollHandle),
    /// A list of rows that its view moves.
    Rows(UniformList, UniformListScrollHandle),
    /// A list of rows that nobody else moves.
    OwnRows(UniformList),
    /// What scrolls itself already, such as a list of rows of any height.
    Ready(gpui_kit::AnyElement, Box<Scrollbar>),
}

/// Something that scrolls, with its bar. Style it to give it its place.
#[derive(IntoElement)]
pub struct Scrolled {
    id: ElementId,
    body: Body,
    style: StyleRefinement,
}

impl Scrolled {
    fn new(id: impl Into<ElementId>, body: Body) -> Self {
        Self {
            id: id.into(),
            body,
            style: StyleRefinement::default(),
        }
    }

    /// `column` scrolls up and down under the id `id`. It has to leave [`GUTTER`] free at
    /// its right.
    pub fn column(id: impl Into<ElementId>, column: Div) -> Self {
        Self::new(id, Body::Column(column, None))
    }

    /// A column whose view scrolls it too, by `handle`.
    pub fn tracked(id: impl Into<ElementId>, column: Div, handle: &ScrollHandle) -> Self {
        Self::new(id, Body::Column(column, Some(handle.clone())))
    }

    /// `area` scrolls both ways, by `handle`.
    pub fn both(id: impl Into<ElementId>, area: Div, handle: &ScrollHandle) -> Self {
        Self::new(id, Body::Both(area, handle.clone()))
    }

    /// Rows that their view moves by `handle`.
    pub fn rows(
        id: impl Into<ElementId>,
        list: UniformList,
        handle: &UniformListScrollHandle,
    ) -> Self {
        Self::new(id, Body::Rows(list, handle.clone()))
    }

    /// Rows that only the wheel and the bar move.
    pub fn own_rows(id: impl Into<ElementId>, list: UniformList) -> Self {
        Self::new(id, Body::OwnRows(list))
    }

    /// `list` scrolls by `handle` already. It keeps its own room free for the bar.
    pub fn around<H: ScrollbarHandle + Clone>(
        id: impl Into<ElementId>,
        list: impl IntoElement,
        handle: &H,
    ) -> Self {
        let bar = Box::new(Scrollbar::vertical(handle));
        Self::new(id, Body::Ready(list.into_any_element(), bar))
    }
}

impl Styled for Scrolled {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// `bar` in the colors of the theme. It is wider under the pointer and while it is held.
fn styled(bar: Scrollbar, over: bool, cx: &App) -> Scrollbar {
    let thumb = theme::current(cx).colors.line_strong;
    let none = transparent_black();
    // With the pointer over the content the bar stays; otherwise it fades once all is still.
    let mode = if over {
        ScrollbarMode::Always
    } else {
        ScrollbarMode::Scrolling
    };
    bar.mode(mode).styles(|styles| {
        styles
            .track(|track| track.bg(none).border_color(none).width(px(GUTTER)))
            .track_hover(|track| track.bg(none).border_color(none))
            .track_active(|track| track.bg(none).border_color(none))
            .thumb(|style| style.bg(thumb).width(px(4.)).inset(px(2.)).radius(px(2.)))
            .thumb_hover(|style| style.bg(thumb).width(px(8.)).inset(px(1.)).radius(px(4.)))
            .thumb_active(|style| style.bg(thumb).width(px(8.)).inset(px(1.)).radius(px(4.)))
    })
}

/// The column that scrolls fills its place and gives way when that is small.
fn filling(column: Div) -> Div {
    column.flex_grow(1.).flex_shrink(1.).min_h_0()
}

impl RenderOnce for Scrolled {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id;
        let key = |part: &'static str| ElementId::from((id.clone(), part));
        let over = window.use_keyed_state(key("over"), cx, |_, _| false);
        let own = window.use_keyed_state(key("handle"), cx, |_, _| {
            (ScrollHandle::new(), UniformListScrollHandle::new())
        });
        let (column_handle, list_handle) = own.read(cx).clone();
        let gutter = |list: UniformList, handle: &UniformListScrollHandle| {
            let list = list.track_scroll(handle).size_full();
            let held = div().flex_1().min_h_0().pr(px(GUTTER)).child(list);
            (held.into_any_element(), Scrollbar::vertical(handle))
        };
        let (content, bar) = match self.body {
            Body::Column(column, handle) => {
                let handle = handle.unwrap_or(column_handle);
                let column = filling(column)
                    .id(id.clone())
                    .overflow_y_scroll()
                    .track_scroll(&handle)
                    .test_support();
                (column.into_any_element(), Scrollbar::vertical(&handle))
            }
            Body::Both(area, handle) => {
                let area = filling(area)
                    .id(id.clone())
                    .overflow_scroll()
                    .track_scroll(&handle)
                    .test_support();
                let bar = Scrollbar::new(&handle).axis(ScrollbarAxis::Both);
                (area.into_any_element(), bar)
            }
            Body::Rows(list, handle) => gutter(list, &handle),
            Body::OwnRows(list) => gutter(list, &list_handle),
            Body::Ready(list, bar) => (list, *bar),
        };
        let shown = *over.read(cx);
        let bar = styled(bar.id(key("bar")).viewport_from_layout(), shown, cx);
        let mut frame = div()
            .id(key("frame"))
            .relative()
            .flex()
            .flex_col()
            .on_hover(move |&hovered, _, cx| {
                over.update(cx, |over, cx| {
                    *over = hovered;
                    cx.notify();
                });
            })
            .child(content)
            .child(div().absolute().inset_0().child(bar));
        frame.style().refine(&self.style);
        frame
    }
}
