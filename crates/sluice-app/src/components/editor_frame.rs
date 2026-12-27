//! The card of the editor and of the other large views. Unlike a [`super::Dialog`] it fills
//! the window, and it leaves Tab to what is inside.

use gpui_kit::{
    AnyElement, App, Div, ElementId, FocusHandle, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, SharedString, Styled as _, Window,
    base::{FocusTrapElement as _, TestSupportExt as _},
    div, px, relative,
};

use super::{IconButton, file_name::shown, floating, tool_separator};
use crate::{strings, theme};

/// Lines of code do not get easier to read beyond this.
const WIDTH: f32 = 1280.;

type CloseHandler = std::rc::Rc<dyn Fn(&mut Window, &mut App)>;

/// What the title line holds.
enum Head {
    /// What is on screen: its picture and its name.
    Title {
        icon: AnyElement,
        title: SharedString,
    },
    /// The tabs of several files; the place and the tools move into a line below them.
    Tabs(AnyElement),
}

/// A card over the dimmed window with a title line, the content and a line below it. Escape
/// and the cross close it, unless the content takes the key first.
#[derive(IntoElement)]
pub struct EditorFrame {
    focus: FocusHandle,
    head: Head,
    place: SharedString,
    tools: Vec<AnyElement>,
    bar: Option<AnyElement>,
    body: AnyElement,
    footer: Vec<AnyElement>,
    on_close: CloseHandler,
    /// What Escape does instead of closing, with a button of its own.
    on_away: Option<CloseHandler>,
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
        let head = Head::Title {
            icon: icon.into_any_element(),
            title: shown(title.into()),
        };
        Self::with_head(focus, head, place.into(), body, on_close)
    }

    /// Like [`Self::new`] for several files: `tabs` take the title line, and the cross
    /// closes all of them.
    pub fn tabbed(
        focus: &FocusHandle,
        tabs: impl IntoElement,
        place: impl Into<SharedString>,
        body: impl IntoElement,
        on_close: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        let head = Head::Tabs(tabs.into_any_element());
        Self::with_head(focus, head, place.into(), body, on_close)
    }

    fn with_head(
        focus: &FocusHandle,
        head: Head,
        place: SharedString,
        body: impl IntoElement,
        on_close: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            focus: focus.clone(),
            head,
            place: shown(place),
            tools: Vec::new(),
            bar: None,
            body: body.into_any_element(),
            footer: Vec::new(),
            on_close: std::rc::Rc::new(on_close),
            on_away: None,
        }
    }

    /// Lets Escape, and a button beside the cross, put the card away instead of closing it.
    #[must_use]
    pub fn away(mut self, away: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_away = Some(std::rc::Rc::new(away));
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
        let escape = self
            .on_away
            .clone()
            .unwrap_or_else(|| self.on_close.clone());
        let lines = header(self.head, self.place, self.tools, self.on_away, cx);
        let close = self.on_close;
        let tip = if lines.tabbed {
            strings::CLOSE_ALL_TIP
        } else {
            strings::CLOSE
        };
        let cross = IconButton::new("editor-close", "close", tip, move |_, w, cx| close(w, cx));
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
            .child(lines.first.child(cross))
            .children(lines.second)
            .children(self.bar)
            .child(surface)
            .child(footer);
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
                    escape(window, cx);
                }
            })
            .child(card)
            .focus_trap(ElementId::from(&self.focus), &self.focus)
    }
}

/// The lines above the content.
struct Lines {
    /// Still without the cross, which ends it.
    first: Div,
    second: Option<Div>,
    tabbed: bool,
}

fn header(
    head: Head,
    place: SharedString,
    tools: Vec<AnyElement>,
    away: Option<CloseHandler>,
    cx: &App,
) -> Lines {
    let away = away.map(|away| {
        let tip = strings::PUT_AWAY_TIP;
        IconButton::new("editor-away", "minimize", tip, move |_, w, cx| away(w, cx))
    });
    let tool_row = |tools: Vec<AnyElement>| {
        let row = div().flex().flex_shrink_0().items_center().gap(px(2.));
        row.children(tools)
    };
    match head {
        Head::Title { icon, title } => {
            let line = title_line(icon, title, place, cx).child(tool_row(tools));
            Lines {
                first: line,
                second: None,
                tabbed: false,
            }
        }
        Head::Tabs(tabs) => {
            let first = div()
                .h(px(44.))
                .flex_shrink_0()
                .flex()
                .items_center()
                .gap(px(4.))
                .px(px(10.))
                .child(div().flex_1().min_w_0().child(tabs))
                .children(away)
                .child(tool_separator(cx));
            Lines {
                first,
                second: Some(place_line(place, cx).child(tool_row(tools))),
                tabbed: true,
            }
        }
    }
}

/// The line below the tabs, without the tools at its end.
fn place_line(place: SharedString, cx: &App) -> Div {
    let muted = theme::current(cx).colors.muted;
    div()
        .h(px(34.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(10.))
        .pl(px(18.))
        .pr(px(10.))
        .child(
            div()
                .id("editor-place")
                .test_support()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_color(muted)
                .child(place),
        )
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

/// The title line of a single thing, without the buttons at its end.
fn title_line(icon: AnyElement, title: SharedString, place: SharedString, cx: &App) -> Div {
    let c = &theme::current(cx).colors;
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
