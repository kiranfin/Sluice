//! A whole line that ticks and clears a box.

use gpui_kit::{
    App, ClickEvent, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, SharedString, Styled as _, Window, base::Button, div, prelude::FluentBuilder as _,
    px,
};

use super::{
    file_name::shown,
    tick_box::{Tick, tick_box},
};
use crate::theme;

/// Width of the titles of rows in columns.
const TITLE_COLUMN: f32 = 130.;

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// How a row lies in its place.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Shape {
    /// A line of its own, the detail below the title.
    Line,
    /// A line of its own, the detail beside the title.
    Columns,
    /// Only as wide as its words.
    Inline,
}

/// A box with a title and an optional second line.
#[derive(IntoElement)]
pub struct CheckRow {
    id: ElementId,
    title: SharedString,
    detail: Option<SharedString>,
    side: Option<SharedString>,
    checked: bool,
    shape: Shape,
    enabled: bool,
    on_click: ClickHandler,
}

impl CheckRow {
    /// `on_click` should flip the value behind `checked`.
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        checked: bool,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            title: shown(title.into()),
            detail: None,
            side: None,
            checked,
            shape: Shape::Line,
            enabled: true,
            on_click: Box::new(on_click),
        }
    }

    /// A disabled row is dimmed and ignores clicks.
    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Only as wide as its words, for switches beside each other.
    #[must_use]
    pub fn inline(mut self) -> Self {
        self.shape = Shape::Inline;
        self
    }

    /// A second, quieter line below the title.
    #[must_use]
    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(shown(detail.into()));
        self
    }

    /// Puts the detail beside the title instead of below it, so that a long list stays
    /// short and its columns line up.
    #[must_use]
    pub fn in_columns(mut self) -> Self {
        self.shape = Shape::Columns;
        self
    }

    /// A quiet note at the right end.
    #[must_use]
    pub fn side(mut self, side: impl Into<SharedString>) -> Self {
        self.side = Some(shown(side.into()));
        self
    }
}

impl RenderOnce for CheckRow {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = theme::current(cx).colors.clone();
        let mark = tick_box(Tick::of(self.checked), false, cx);
        let title = div().truncate().child(self.title.clone());
        let columns = self.shape == Shape::Columns;
        let title = if columns {
            title.w(px(TITLE_COLUMN)).flex_shrink_0()
        } else {
            title
        };
        let detail = self.detail.map(|detail| {
            let detail = div().truncate().text_color(c.muted).child(detail);
            detail.min_w_0()
        });
        let text = div().flex_1().min_w_0().flex().gap(px(8.));
        let text = if columns {
            text
        } else {
            text.flex_col().gap_0()
        };
        let text = text.child(title).children(detail);
        Button::new(self.id)
            .accessibility_label(self.title)
            .selected(self.checked)
            .when(self.shape != Shape::Inline, gpui_kit::Styled::w_full)
            .min_h(px(28.))
            .py(px(4.))
            .px(px(6.))
            .justify_start()
            .gap(px(9.))
            .rounded(px(7.))
            .border_1()
            .border_color(gpui_kit::transparent_black())
            .focus_visible(move |style| style.border_color(c.accent))
            .text_color(c.text)
            .disabled(!self.enabled)
            .when(!self.enabled, |this| this.opacity(0.45))
            .when(self.enabled, |this| {
                this.hover(move |style| style.bg(c.control))
            })
            .line_height(px(18.))
            .on_click(self.on_click)
            .child(mark)
            .child(text)
            .children(
                self.side
                    .map(|side| div().flex_shrink_0().text_color(c.muted).child(side)),
            )
    }
}
