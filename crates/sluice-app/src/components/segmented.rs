//! A row of options of which exactly one is chosen.

use std::rc::Rc;

use gpui_kit::{
    App, BoxShadow, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, Styled as _, Window, base::Button, div, point, prelude::FluentBuilder as _, px,
};

use crate::theme;

type PickHandler<T> = Rc<dyn Fn(T, &mut Window, &mut App)>;

/// Segmented control over values of type `T`.
#[derive(IntoElement)]
pub struct Segmented<T: Copy + PartialEq + 'static> {
    id: &'static str,
    options: Vec<(T, &'static str)>,
    selected: T,
    on_pick: PickHandler<T>,
    vertical: bool,
    off: Option<T>,
}

impl<T: Copy + PartialEq + 'static> Segmented<T> {
    /// `on_pick` receives the value of the clicked option.
    pub fn new(
        id: &'static str,
        options: &[(T, &'static str)],
        selected: T,
        on_pick: impl Fn(T, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id,
            options: options.to_vec(),
            selected,
            on_pick: Rc::new(on_pick),
            vertical: false,
            off: None,
        }
    }

    /// Dims one option and takes no click on it, for one that does not work here.
    #[must_use]
    pub fn disabled(mut self, value: Option<T>) -> Self {
        self.off = value;
        self
    }

    /// Stacks the options, for a list of pages.
    #[must_use]
    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }
}

impl<T: Copy + PartialEq + 'static> RenderOnce for Segmented<T> {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = theme::current(cx).colors.clone();
        let segments = self.options.into_iter().enumerate().map(|(index, option)| {
            let (value, label) = option;
            let selected = value == self.selected;
            let off = self.off == Some(value);
            let on_pick = Rc::clone(&self.on_pick);
            let accent = c.accent;
            let shadow = BoxShadow {
                color: c.shadow.into(),
                offset: point(px(0.), px(1.)),
                blur_radius: px(3.),
                spread_radius: px(0.),
                inset: false,
            };
            Button::new((self.id, index))
                .accessibility_label(label)
                .selected(selected)
                .h(px(if self.vertical { 28. } else { 24. }))
                .when(self.vertical, |this| this.w_full().justify_start())
                .px(px(11.))
                .rounded(px(6.))
                .border_1()
                .border_color(gpui_kit::transparent_black())
                .focus_visible(move |style| style.border_color(accent))
                .font_weight(FontWeight::MEDIUM)
                .text_color(if selected { c.text } else { c.muted })
                .when(selected, |this| this.bg(c.float).shadow(vec![shadow]))
                .disabled(off)
                .when(off, |this| this.opacity(0.45))
                .on_click(move |_, window, cx| on_pick(value, window, cx))
                .child(label)
        });
        div()
            .flex()
            .when(self.vertical, gpui_kit::Styled::flex_col)
            .flex_shrink_0()
            .gap(px(2.))
            .p(px(3.))
            .rounded(px(8.))
            .bg(c.bg)
            .children(segments)
    }
}
