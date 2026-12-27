//! The card of the editor. Unlike a [`super::Dialog`] it fills the window, and it leaves
//! Tab to what is inside.

use gpui_kit::{
    AnyElement, App, Div, ElementId, FocusHandle, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, SharedString, Styled as _, Window,
    base::{FocusTrapElement as _, TestSupportExt as _},
    div, px, relative,
};

use super::{IconButton, floating};
use crate::{strings, theme};

/// Lines of code do not get easier to read beyond this.
const WIDTH: f32 = 1280.;

type CloseHandler = std::rc::Rc<dyn Fn(&mut Window, &mut App)>;

/// A card over the dimmed window with a title line, the content and a line below it. Escape
/// and the cross close it, unless the content takes the key first.
#[derive(IntoElement)]
pub struct EditorFrame {
    focus: FocusHandle,
    icon: AnyElement,
    title: SharedString,
    place: SharedString,
    marked: bool,
    tools: Vec<AnyElement>,
    bar: Option<AnyElement>,
    body: AnyElement,
    footer: Vec<AnyElement>,
    on_close: CloseHandler,
}

impl EditorFrame {
    /// The keyboard has to be moved into `focus` for Escape to arrive.
    pub fn new(
        focus: &FocusHandle,
        icon: impl IntoElement,
        title: impl Into<SharedString>,
        place: impl Into<SharedString>,
        body: impl IntoElement,
        on_close: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            focus: focus.clone(),
            icon: icon.into_any_element(),
            title: title.into(),
            place: place.into(),
            marked: false,
            tools: Vec::new(),
            bar: None,
            body: body.into_any_element(),
            footer: Vec::new(),
            on_close: std::rc::Rc::new(on_close),
        }
    }

    /// Puts a dot behind the title: there is something that is not saved.
    #[must_use]
    pub fn marked(mut self, marked: bool) -> Self {
        self.marked = marked;
        self
    }

    /// Adds to the title line, in front of the cross.
    #[must_use]
    pub fn tools(mut self, tools: impl IntoIterator<Item = AnyElement>) -> Self {
        self.tools.extend(tools);
        self
    }

    /// Puts something between the title line and the content, such as what to look for.
    #[must_use]
    pub fn bar(mut self, bar: impl IntoElement) -> Self {
        self.bar = Some(bar.into_any_element());
        self
    }

    /// Adds to the line below the content, from the left.
    #[must_use]
    pub fn footer(mut self, parts: impl IntoIterator<Item = AnyElement>) -> Self {
        self.footer.extend(parts);
        self
    }
}

impl RenderOnce for EditorFrame {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = theme::current(cx).colors.clone();
        let close = self.on_close.clone();
        let cross = IconButton::new("editor-close", "close", strings::CLOSE, move |_, w, cx| {
            close(w, cx);
        });
        let tools = div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap(px(2.))
            .children(self.tools)
            .child(cross);
        let header = header(self.icon, self.title, self.marked, self.place, cx).child(tools);
        let surface = div()
            .flex_1()
            .min_h_0()
            .mx(px(10.))
            .rounded(px(10.))
            .bg(c.code_surface())
            .overflow_hidden()
            .flex()
            .flex_col()
            .child(self.body);
        let footer = footer(self.footer);
        let card = floating(cx)
            .w(px(WIDTH))
            .max_w_full()
            .h_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .child(header)
            .children(self.bar)
            .child(surface)
            .child(footer);
        let on_close = self.on_close;
        div()
            .absolute()
            .inset_0()
            .p(px(20.))
            .flex()
            .justify_center()
            .bg(c.veil)
            .occlude()
            // Bubbling, so that the content can use the key for itself.
            .on_key_down(move |event, window, cx| {
                if event.keystroke.key == "escape" {
                    cx.stop_propagation();
                    on_close(window, cx);
                }
            })
            .child(card)
            .focus_trap(ElementId::from(&self.focus), &self.focus)
    }
}

/// The line below the content. Without anything in it, only the margin of the card is left.
fn footer(parts: Vec<AnyElement>) -> Div {
    if parts.is_empty() {
        return div().h(px(10.)).flex_shrink_0();
    }
    div()
        .min_h(px(54.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(4.))
        .px(px(10.))
        .py(px(8.))
        .children(parts)
}

/// The title line, without the buttons at its end.
fn header(
    icon: AnyElement,
    title: SharedString,
    marked: bool,
    place: SharedString,
    cx: &App,
) -> Div {
    let c = &theme::current(cx).colors;
    let dot = marked.then(|| {
        div()
            .id("editor-unsaved")
            .test_support()
            .size(px(8.))
            .flex_shrink_0()
            .rounded_full()
            .bg(c.status_changed)
    });
    div()
        .h(px(50.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(10.))
        .pl(px(18.))
        .pr(px(10.))
        .child(icon)
        .child(
            div()
                .min_w_0()
                .max_w(relative(0.45))
                .truncate()
                .text_size(px(15.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(title),
        )
        .children(dot)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_color(c.muted)
                .child(place),
        )
}

/// How far something has come, `share` from 0 to 1.
pub fn progress_bar(share: f32, cx: &App) -> AnyElement {
    let c = &theme::current(cx).colors;
    let done = div()
        .h_full()
        .rounded(px(2.))
        .w(relative(share.clamp(0., 1.)))
        .bg(c.accent);
    div()
        .w(px(240.))
        .h(px(4.))
        .rounded(px(2.))
        .bg(c.control_hover)
        .child(done)
        .into_any_element()
}
