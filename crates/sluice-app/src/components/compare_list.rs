//! The differences of two folders as a table: a tick, the path, size and date on both
//! sides and how they differ. Only the rows on screen are built.

use std::ops::Range;

use gpui_kit::{
    AnyElement, App, ClickEvent, Div, ElementId, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, UniformListScrollHandle, Window, base::Button, div, prelude::FluentBuilder as _,
    px, uniform_list,
};
use sluice_core::FileKind;

use super::{GUTTER, Scrolled, Sweep, Swept};
use super::{
    IconButton, Status, file_icon,
    file_name::shown,
    status_text,
    tick_box::{Tick, tick_box},
};
use crate::{strings, theme};

const TICK: f32 = 36.;
const PATH_MIN: f32 = 140.;
const SIZE: f32 = 78.;
const DATE: f32 = 118.;
const STATUS: f32 = 150.;
/// Room for the button of the differences.
const DIFF: f32 = 34.;
const PADDING: f32 = 8.;
/// Room beside the rows, the same for the head above them.
const INSET: f32 = 6.;

/// Size and date of one side, already formatted; empty where there is nothing.
#[derive(Debug, Clone, Default)]
pub struct CompareSide {
    /// Size; empty for folders.
    pub size: SharedString,
    /// Last change.
    pub date: SharedString,
}

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// One line of the table.
#[derive(IntoElement)]
pub struct CompareRow {
    id: ElementId,
    /// The folders in front of the name, with their last `/`.
    pub folders: SharedString,
    /// The last part of the path.
    pub name: SharedString,
    /// Decides the icon.
    pub kind: FileKind,
    /// Said behind the name, such as how much a folder holds.
    pub note: Option<SharedString>,
    /// On this PC.
    pub here: CompareSide,
    /// On the server.
    pub there: CompareSide,
    /// How they differ.
    pub status: Status,
    /// Whether it is picked.
    pub ticked: bool,
    /// Whether the keys apply to it.
    pub current: bool,
    on_click: ClickHandler,
    on_differences: Option<ClickHandler>,
}

impl CompareRow {
    /// A row without sides or note; `on_click` should flip its tick.
    pub fn new(
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        status: Status,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            folders: SharedString::default(),
            name: name.into(),
            kind: FileKind::Text,
            note: None,
            here: CompareSide::default(),
            there: CompareSide::default(),
            status,
            ticked: false,
            current: false,
            on_click: Box::new(on_click),
            on_differences: None,
        }
    }

    /// Adds a button at the end that shows what differs.
    pub fn differences(&mut self, on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) {
        self.on_differences = Some(Box::new(on_click));
    }
}

/// The button at the end of a row, or the room it would take.
fn differences_cell(row: ElementId, on_click: Option<ClickHandler>) -> Div {
    let button = on_click.map(|on_click| {
        let id = ElementId::from((row, "differences"));
        IconButton::new(
            id,
            "diff",
            strings::SHOW_DIFFERENCES,
            move |event, window, cx| {
                // Not a click on the row, which would flip its tick.
                cx.stop_propagation();
                on_click(event, window, cx);
            },
        )
    });
    div()
        .w(px(DIFF))
        .flex_shrink_0()
        .flex()
        .justify_center()
        .children(button)
}

fn cell(width: f32) -> Div {
    div()
        .w(px(width))
        .flex_shrink_0()
        .px(px(PADDING))
        .truncate()
}

fn number(width: f32) -> Div {
    div()
        .w(px(width))
        .flex_shrink_0()
        .flex()
        .justify_end()
        .px(px(PADDING))
}

fn path_cell() -> Div {
    div()
        .flex_1()
        .min_w(px(PATH_MIN))
        .flex()
        .items_center()
        .gap(px(PADDING))
        .px(px(PADDING))
}

fn side(side: CompareSide) -> [Div; 2] {
    [number(SIZE).child(side.size), cell(DATE).child(side.date)]
}

impl RenderOnce for CompareRow {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme::current(cx);
        let c = theme.colors.clone();
        let height = f32::from(theme.appearance.density.row_height());
        let label = self.said();
        let text = div()
            .flex()
            .min_w_0()
            .child(div().min_w_0().truncate().child(shown(self.folders)))
            .child(
                div()
                    .flex_shrink_0()
                    .text_color(c.text)
                    .child(shown(self.name)),
            )
            .children(self.note.map(|note| div().flex_shrink_0().child(note)));
        let name = path_cell()
            .overflow_hidden()
            .child(file_icon(self.kind, cx))
            .child(text);
        let tick = div()
            .w(px(TICK))
            .flex_shrink_0()
            .flex()
            .justify_center()
            // Under way, there is nothing to pick.
            .when(self.status == Status::UnderWay, |this| this.opacity(0.4))
            .child(tick_box(Tick::of(self.ticked), self.current, cx));
        let differences = differences_cell(self.id.clone(), self.on_differences);
        Button::new(self.id)
            .accessibility_label(label)
            .role(Role::CheckBox)
            .aria_toggled(Tick::of(self.ticked).toggled())
            .when(
                self.current,
                gpui_kit::StatefulInteractiveElement::aria_active_descendant,
            )
            // The list keeps the keyboard, so that the arrows go on from the clicked row.
            .focusable(false)
            .w_full()
            .h(px(height))
            .justify_start()
            .overflow_hidden()
            .line_height(px(18.))
            .rounded(px(6.))
            .text_color(c.muted)
            .map(|this| {
                if self.current {
                    this.bg(c.selection)
                } else {
                    this.hover(move |style| style.bg(c.control))
                }
            })
            .on_click(self.on_click)
            .child(tick)
            .child(name)
            .children(side(self.here))
            .children(side(self.there))
            .child(cell(STATUS).child(status_text(self.status, cx)))
            .child(differences)
    }
}

/// The box above the ticks, which ticks or clears every new and changed line.
fn tick_all(
    all: Tick,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> Button {
    let accent = theme::current(cx).colors.accent;
    Button::new("compare-all")
        .accessibility_label(strings::COMPARE_TICK_ALL)
        .role(Role::CheckBox)
        .aria_toggled(all.toggled())
        .w(px(TICK))
        .h_full()
        .flex_shrink_0()
        .rounded(px(6.))
        .border_1()
        .border_color(gpui_kit::transparent_black())
        .focus_visible(move |style| style.border_color(accent))
        .on_click(on_click)
        .child(tick_box(all, false, cx))
}

/// The two lines above the rows: whose columns are whose, and what they hold. The box ticks
/// or clears every new and changed line.
pub fn compare_header(
    server: SharedString,
    all: Tick,
    on_toggle_all: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> AnyElement {
    let c = &theme::current(cx).colors;
    let line = || {
        div()
            .flex_shrink_0()
            .flex()
            .items_center()
            .ml(px(INSET))
            .mr(px(GUTTER))
            .text_size(px(12.))
    };
    let pair = |title: SharedString| {
        div()
            .w(px(SIZE + DATE))
            .flex_shrink_0()
            .pl(px(30.))
            .truncate()
            .child(title)
    };
    let sides = line()
        .h(px(20.))
        .text_color(c.text)
        .child(div().w(px(TICK)).flex_shrink_0())
        .child(path_cell())
        .child(pair(strings::THIS_PC.into()))
        .child(pair(server))
        .child(cell(STATUS))
        .child(div().w(px(DIFF)).flex_shrink_0());
    let every = tick_all(all, on_toggle_all, cx);
    let titles = line()
        .h(px(26.))
        .text_color(c.muted)
        .border_b_1()
        .border_color(c.line)
        .child(every)
        .child(path_cell().child(strings::COLUMN_FILE))
        .child(number(SIZE).child(strings::COLUMN_SIZE))
        .child(cell(DATE).child(strings::COLUMN_MODIFIED))
        .child(number(SIZE).child(strings::COLUMN_SIZE))
        .child(cell(DATE).child(strings::COLUMN_MODIFIED))
        .child(cell(STATUS).child(strings::COLUMN_STATUS))
        .child(div().w(px(DIFF)).flex_shrink_0());
    div()
        .flex_shrink_0()
        .child(sides)
        .child(titles)
        .into_any_element()
}

/// A scrolling list of `count` rows. `rows` is asked for the visible range only, and
/// `on_sweep` hears of the pointer pulled down the column of ticks.
pub fn compare_list(
    id: &'static str,
    count: usize,
    scroll: &UniformListScrollHandle,
    rows: impl Fn(Range<usize>, &mut Window, &mut App) -> Vec<CompareRow> + 'static,
    on_sweep: impl Fn(Swept, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let list = Scrolled::rows(id, uniform_list(id, count, rows), scroll).size_full();
    let list = Sweep::new((id, 1_usize), list, (scroll, count), on_sweep).within(TICK);
    div()
        .flex_1()
        .min_h_0()
        .pl(px(INSET))
        .py(px(3.))
        .child(list)
        .into_any_element()
}
