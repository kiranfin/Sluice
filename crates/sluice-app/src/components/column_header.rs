//! The headings above a file list, which also sort it.

use gpui_kit::{
    App, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce,
    Styled as _, Window, base::Button, div, prelude::FluentBuilder as _, px, relative, svg,
};
use sluice_core::{SortKey, SortOrder};

use crate::{strings, theme};

type PickHandler = Box<dyn Fn(SortKey, &mut Window, &mut App)>;

/// Name, date and size, with an arrow at the sorted one.
#[derive(IntoElement)]
pub struct ColumnHeader {
    id: &'static str,
    order: SortOrder,
    on_pick: PickHandler,
}

impl ColumnHeader {
    /// `on_pick` receives the clicked column.
    pub fn new(
        id: &'static str,
        order: SortOrder,
        on_pick: impl Fn(SortKey, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id,
            order,
            on_pick: Box::new(on_pick),
        }
    }
}

impl RenderOnce for ColumnHeader {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = theme::current(cx).colors.clone();
        let on_pick = std::rc::Rc::new(self.on_pick);
        let columns = [
            (SortKey::Name, strings::COLUMN_NAME, 0.5),
            (SortKey::Modified, strings::COLUMN_MODIFIED, 0.26),
            (SortKey::Size, strings::COLUMN_SIZE, 0.24),
        ];
        let headings = columns.into_iter().enumerate().map(|(index, column)| {
            let (key, label, width) = column;
            let active = self.order.key == key;
            let on_pick = std::rc::Rc::clone(&on_pick);
            let arrow = if self.order.descending {
                "icons/down.svg"
            } else {
                "icons/up.svg"
            };
            let button = Button::new((self.id, index))
                .accessibility_label(label)
                .selected(active)
                .h(px(28.))
                .px(px(6.))
                .gap(px(4.))
                .rounded(px(8.))
                .border_1()
                .border_color(gpui_kit::transparent_black())
                .focus_visible(move |style| style.border_color(c.accent))
                .cursor_pointer()
                .text_size(px(12.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(if active { c.text } else { c.muted })
                .hover(move |style| style.bg(c.raised))
                .on_click(move |_, window, cx| on_pick(key, window, cx))
                .child(label)
                .when(active, |this| {
                    this.child(svg().path(arrow).size(px(12.)).text_color(c.muted))
                });
            div()
                .w(relative(width))
                .flex()
                .when(key == SortKey::Size, gpui_kit::Styled::justify_end)
                .child(button)
        });
        div().flex().px(px(16.)).pb(px(4.)).children(headings)
    }
}
