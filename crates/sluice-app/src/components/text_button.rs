//! A quiet word that can be clicked, for lines that mostly inform.

use gpui_kit::{
    App, ClickEvent, Div, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, Rgba, SharedString, StatefulInteractiveElement as _, Styled, Window,
    accesskit::Toggled, base::Button, div, prelude::FluentBuilder as _, px,
};

use super::icon::{hint, icon};
use crate::theme;

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Looks like the text around it until the pointer is on it. `label` is its tooltip and says
/// what a click does.
#[derive(IntoElement)]
pub struct TextButton {
    id: ElementId,
    text: SharedString,
    label: SharedString,
    /// `None` for a word that switches nothing.
    pressed: Option<bool>,
    /// The color of a word that says how something went.
    tone: Option<Rgba>,
    icon: Option<&'static str>,
    rest: Option<(SharedString, Rgba)>,
    on_click: ClickHandler,
}

impl TextButton {
    /// A button that shows `text`.
    pub fn new(
        id: impl Into<ElementId>,
        text: impl Into<SharedString>,
        label: impl Into<SharedString>,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            label: label.into(),
            pressed: None,
            tone: None,
            icon: None,
            rest: None,
            on_click: Box::new(on_click),
        }
    }

    /// A sign before the text, where the words alone do not say what they stand for.
    #[must_use]
    pub fn icon(mut self, name: &'static str) -> Self {
        self.icon = Some(name);
        self
    }

    /// More words right after the text, in a color that sets them apart.
    #[must_use]
    pub fn followed_by(mut self, rest: impl Into<SharedString>, color: Rgba) -> Self {
        self.rest = Some((rest.into(), color));
        self
    }

    /// For a word that says how something went, in a color of the theme.
    #[must_use]
    pub fn toned(mut self, tone: Rgba) -> Self {
        self.tone = Some(tone);
        self
    }

    /// For a word that switches something: shows that it is on.
    #[must_use]
    pub fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = Some(pressed);
        self
    }
}

impl RenderOnce for TextButton {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = &theme::current(cx).colors;
        let (hover, text, accent) = (c.control, c.text, c.accent);
        let on = self.pressed == Some(true);
        let lit = on.then_some(c.control_hover);
        let color = self.tone.unwrap_or(if on { text } else { c.muted });
        // A toned word keeps its color under the pointer.
        let lit_color = self.tone.unwrap_or(text);
        // What it shows and what a click does, so that neither is lost on a screen reader.
        let rest = self.rest.as_ref().map_or("", |(rest, _)| rest.as_ref());
        let name = format!("{}{rest}, {}", self.text, self.label);
        Button::new(self.id)
            .accessibility_label(name)
            .h(px(28.))
            .px(px(8.))
            .flex_shrink_0()
            .rounded(px(7.))
            .border_1()
            .border_color(gpui_kit::transparent_black())
            .focus_visible(move |style| style.border_color(accent))
            .text_size(px(12.))
            .selected(on)
            .when_some(self.pressed, |this, pressed| {
                this.aria_toggled(Toggled::from(pressed))
            })
            .text_color(color)
            .when_some(lit, Styled::bg)
            .hover(move |style| style.bg(lit.unwrap_or(hover)).text_color(lit_color))
            .tooltip(hint(self.label))
            .on_click(self.on_click)
            .child(words(
                self.text,
                self.icon.map(|name| (name, color)),
                self.rest,
            ))
    }
}

/// The sign, the text and what follows it, without room between the two texts.
fn words(
    text: SharedString,
    sign: Option<(&'static str, Rgba)>,
    rest: Option<(SharedString, Rgba)>,
) -> Div {
    let sign = sign.map(|(name, color)| icon(name, color).size(px(14.)).mr(px(6.)));
    let rest = rest.map(|(rest, color)| div().text_color(color).child(rest));
    div()
        .flex()
        .items_center()
        .children(sign)
        .child(text)
        .children(rest)
}

/// A link inside running text, such as in a question: in the accent color and in line with
/// the text around it.
#[derive(IntoElement)]
pub struct Link {
    id: ElementId,
    text: SharedString,
    on_click: ClickHandler,
}

impl Link {
    /// A link that reads `text`.
    pub fn new(
        id: impl Into<ElementId>,
        text: impl Into<SharedString>,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            on_click: Box::new(on_click),
        }
    }
}

impl RenderOnce for Link {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let accent = theme::current(cx).colors.accent;
        Button::new(self.id)
            .accessibility_label(self.text.clone())
            .h(px(24.))
            .flex_shrink_0()
            .border_1()
            .border_color(gpui_kit::transparent_black())
            .focus_visible(move |style| style.border_color(accent))
            .text_color(accent)
            .hover(Styled::underline)
            .on_click(self.on_click)
            .child(self.text)
    }
}
