//! The result: the filter, what was left out and the table of differences.

use gpui_kit::{
    AnyElement, ClickEvent, Context, InteractiveElement as _, IntoElement as _, ParentElement as _,
    Role, SharedString, StatefulInteractiveElement as _, Styled as _, base::TestSupportExt as _,
    div,
};
use jiff::tz::TimeZone;
use sluice_core::{Difference, EntryKind, FileKind, Stamp, State};

use super::{CompareEvent, CompareView, Done};
use crate::{
    components::{
        ActionButton, ButtonKind, CompareRow, CompareSide, FilterChip, Status, Tick,
        compare_header, compare_list, filter_chips, strip, warning_strip,
    },
    format,
    model::Review,
    strings,
};

/// The choices of the filter, in the order of the chips.
const FILTERS: [(Option<State>, strings::Text); 5] = [
    (None, strings::FILTER_ALL),
    (Some(State::New), strings::STATUS_NEW),
    (Some(State::Changed), strings::STATUS_CHANGED),
    (Some(State::ServerNewer), strings::STATUS_SERVER_NEWER),
    (Some(State::ServerOnly), strings::STATUS_SERVER_ONLY),
];

fn status(state: State) -> Status {
    match state {
        State::New => Status::New,
        State::Changed => Status::Changed,
        State::ServerNewer => Status::ServerNewer,
        State::ServerOnly => Status::ServerOnly,
    }
}

fn side(stamp: Option<Stamp>, kind: EntryKind, now: i64, zone: &TimeZone) -> CompareSide {
    let Some(stamp) = stamp else {
        return CompareSide::default();
    };
    CompareSide {
        size: if kind == EntryKind::Folder {
            SharedString::default()
        } else {
            format::size(stamp.size).into()
        },
        date: stamp
            .modified
            .map_or_else(SharedString::default, |modified| {
                format::date(modified, now, zone).into()
            }),
    }
}

/// What is said behind the name of a folder.
fn note(line: &Difference) -> Option<SharedString> {
    match (line.kind, line.state) {
        (EntryKind::File, _) => None,
        (EntryKind::Folder, State::New) => Some(strings::NOTE_EMPTY_FOLDER.into()),
        (EntryKind::Folder, _) => Some(strings::folder_holds(line.contains).into()),
    }
}

impl CompareView {
    pub(super) fn left_out(done: &Done, cx: &Context<Self>) -> Option<AnyElement> {
        (!done.left_out.is_empty())
            .then(|| warning_strip(strings::left_out(&done.left_out), None, cx))
    }

    /// The differences themselves, on whose ticks the pointer can be pulled down.
    fn list(&self, count: usize, cx: &mut Context<Self>) -> AnyElement {
        let (rows, swept) = (cx.entity(), cx.entity());
        compare_list(
            "compare-list",
            count,
            &self.scroll,
            move |range, _, cx| rows.update(cx, |this, cx| this.rows(range, cx)),
            move |pull, _, cx| swept.update(cx, |this, cx| this.swept(pull, cx)),
        )
    }

    /// What went wrong, with the way to log in again where only that helps.
    fn trouble(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let text = self.trouble.clone()?;
        let reconnect = self.files.login_is_lost().then(|| {
            ActionButton::new(
                "compare-reconnect",
                strings::RECONNECT,
                ButtonKind::Secondary,
            )
            .small()
            .on_click(cx.listener(|_, _, _, cx| cx.emit(CompareEvent::Reconnect)))
            .into_any_element()
        });
        Some(strip(text, reconnect, cx))
    }

    pub(super) fn results(&self, done: &Done, cx: &mut Context<Self>) -> AnyElement {
        let view = cx.entity();
        let review = &done.review;
        let chips = FILTERS.map(|(state, label)| FilterChip {
            label: label.get(),
            count: review.count(state),
        });
        let chosen = FILTERS
            .iter()
            .position(|(state, _)| *state == review.filter());
        let filter = filter_chips(
            "compare-filter",
            chips.into(),
            chosen.unwrap_or(0),
            move |index, _, cx| {
                view.update(cx, |this, cx| {
                    this.current = 0;
                    this.change_review(|review| review.set_filter(FILTERS[index].0), cx);
                });
            },
            cx,
        );
        let (ticked, all) = review.covered();
        let toggle_all = cx.listener(|this, _, _, cx| {
            this.change_review(Review::toggle_covered, cx);
        });
        let header = compare_header(
            self.compared.server.clone(),
            Tick::over(ticked, all),
            toggle_all,
            cx,
        );
        let list = self.list(review.len(), cx);
        let trouble = self.trouble(cx);
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(filter)
            .children(Self::left_out(done, cx))
            .children(trouble)
            .child(header)
            .child(
                div()
                    .id("compare-table")
                    .test_support()
                    .role(Role::Group)
                    .aria_label(strings::COMPARE.get())
                    .track_focus(&self.list_focus)
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .child(list),
            )
            .into_any_element()
    }

    fn rows(&self, range: std::ops::Range<usize>, cx: &mut Context<Self>) -> Vec<CompareRow> {
        let Some(review) = self.review() else {
            return Vec::new();
        };
        let (now, zone) = (crate::model::now(), TimeZone::system());
        range
            .filter_map(|index| {
                let line = review.line(index)?;
                let mut row = self.row(index, line, cx);
                row.ticked = review.is_ticked(&line.path);
                if review.is_under_way(&line.path) {
                    row.status = Status::UnderWay;
                }
                row.here = side(line.local, line.kind, now, &zone);
                row.there = side(line.server, line.kind, now, &zone);
                Some(row)
            })
            .collect()
    }

    /// The row of a line, still without its sides and its tick.
    fn row(&self, index: usize, line: &Difference, cx: &mut Context<Self>) -> CompareRow {
        let start = line.path.rfind('/').map_or(0, |slash| slash + 1);
        let (folders, name) = line.path.split_at(start);
        let toggle = cx.listener(move |this, event: &ClickEvent, window, cx| {
            this.list_focus.focus(window, cx);
            this.toggle(index, cx);
            // The first click of the two has flipped the tick, this one flips it back.
            if event.click_count() == 2 {
                this.show_differences(index, cx);
            }
        });
        let id = ("compare-row", index);
        let mut row = CompareRow::new(id, name.to_owned(), status(line.state), toggle);
        row.folders = folders.to_owned().into();
        row.kind = FileKind::of(name, line.kind == EntryKind::Folder);
        row.note = note(line);
        row.current = index == self.current;
        if self.review().is_some_and(|review| review.can_differ(line)) {
            row.differences(cx.listener(move |this, _, window, cx| {
                this.list_focus.focus(window, cx);
                this.show_differences(index, cx);
            }));
        }
        row
    }
}
