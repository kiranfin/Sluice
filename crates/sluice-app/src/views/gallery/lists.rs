//! The parts of the file lists and of the settings, which hold some state of their own.

use gpui_kit::{
    AnyElement, Context, Entity, IntoElement as _, ParentElement as _, SharedString, Styled as _,
    Window, div, px,
};
use sluice_core::{ColumnWidths, Density, FileKind, SortKey, SortOrder};

use super::Gallery;
use crate::{
    components::{
        Choice, ColumnHeader, FieldState, FileEntry, FileRow, Limits, Split, field_state, path_bar,
        path_field,
    },
    theme,
    views::settings::DENSITIES,
};

/// An invented folder.
const FOLDER: [&str; 4] = ["/", "var", "www", "portfolio"];

/// What the samples keep between two frames.
pub(super) struct Lists {
    path: Entity<FieldState>,
    name: Entity<FieldState>,
    choice: Choice<Density>,
    /// Width of the left side of the sample split, once dragged.
    split: Option<f32>,
}

impl Lists {
    pub(super) fn new(window: &mut Window, cx: &mut Context<Gallery>) -> Self {
        let field = |text: &str, window: &mut Window, cx: &mut Context<Gallery>| {
            let state = field_state("", false, window, cx);
            let text = text.to_owned();
            state.update(cx, |state, cx| state.set_value(text, window, cx));
            state
        };
        Self {
            path: field("/var/www/portfolio", window, cx),
            name: field("index.html", window, cx),
            choice: Choice::new(&DENSITIES, &Density::Compact, |_, _, _, _| {}, window, cx),
            split: None,
        }
    }

    /// Path bar, path field, headings, a row whose name is typed, a select and a split.
    pub(super) fn element(&self, cx: &mut Context<Gallery>) -> AnyElement {
        let c = theme::current(cx).colors.clone();
        let steps: Vec<SharedString> = FOLDER.into_iter().map(Into::into).collect();
        let order = SortOrder {
            key: SortKey::Name,
            descending: false,
        };
        let header = ColumnHeader::new("gallery-sort", order, |_, _, _| {})
            .with_status(true)
            .widths(ColumnWidths::default(), |_, _, _, _| {});
        div()
            .mt(px(16.))
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(div().flex().child(path_bar(
                ("gallery-path", "gallery-path-edit"),
                &steps,
                |_, _, _| {},
                |_, _, _| {},
                cx,
            )))
            .child(
                div()
                    .flex()
                    .child(path_field("gallery-field", &self.path, cx)),
            )
            .child(
                div()
                    .p(px(6.))
                    .rounded(px(11.))
                    .bg(c.bg)
                    .child(header)
                    .child(editing_row(&self.name)),
            )
            .child(self.choice.element("gallery-choice"))
            .child(self.split_sample(cx))
            .into_any_element()
    }

    fn split_sample(&self, cx: &mut Context<Gallery>) -> AnyElement {
        let bg = theme::current(cx).colors.bg;
        let side = || div().size_full().rounded(px(8.)).bg(bg);
        let limits = Limits {
            sized: (80., f32::MAX),
            rest: 80.,
        };
        let view = cx.entity().downgrade();
        let split = Split::columns("gallery-split", self.split, limits, side(), side());
        let split = split.on_resize(move |width, _, cx| {
            // The page is gone when the window closes; then nothing is left to size.
            view.update(cx, |this, cx| {
                this.lists.split = Some(width);
                cx.notify();
            })
            .ok();
        });
        div().h(px(60.)).child(split).into_any_element()
    }
}

fn editing_row(name: &Entity<FieldState>) -> FileRow {
    let entry = FileEntry {
        name: "index.html".into(),
        kind: FileKind::of("index.html", false),
        size: "8,4 KB".into(),
        date: "Heute, 18:55".into(),
        status: None,
        note: None,
        hidden: false,
    };
    FileRow::new("gallery-editing", entry, true, |_, _, _| {})
        .with_status(true)
        .editing(name, |_, _| {})
}
