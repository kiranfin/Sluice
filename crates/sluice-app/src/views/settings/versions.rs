//! The page about earlier versions of server files: whether they are kept, how much they may
//! take and how to get rid of them.

use gpui_kit::{
    AnyElement, App, Context, InteractiveElement as _, IntoElement as _, ParentElement as _,
    Styled as _, Window, base::TestSupportExt as _, div, px,
};

use super::{SettingsDialog, pages::Choices};
use crate::{
    components::{ActionButton, ButtonKind, CheckRow, Dialog, GroupHeading, form_row, said},
    format, strings, theme,
};

/// A line that explains what is above it.
fn note(text: &'static str, cx: &App) -> AnyElement {
    let muted = theme::current(cx).colors.muted;
    said(text).text_color(muted).into_any_element()
}

/// What the page knows about the versions that are kept.
#[derive(Default)]
pub(super) struct Kept {
    /// How many there are and their bytes; `None` if the list cannot be read.
    used: Option<(usize, u64)>,
    /// Whether the question before deleting them all is open.
    pub(super) asking: bool,
    /// Deleting them did not work.
    failed: bool,
    /// Whether the limits are unfolded.
    limits_open: bool,
}

impl SettingsDialog {
    /// Looks up how much is kept, once for every visit of the page.
    pub(super) fn count_versions(&mut self, cx: &mut Context<Self>) {
        let list = self.catalog.read(cx).vault().list();
        if let Err(error) = &list {
            tracing::warn!(%error, "the versions cannot be read");
        }
        self.kept.used = list.ok().map(|list| (list.len(), list.size()));
    }

    pub(super) fn versions(&self, choices: &Choices, cx: &mut Context<Self>) -> AnyElement {
        let on = self.catalog.read(cx).settings().versions.keep;
        let flip = cx.listener(move |this: &mut Self, _, _, cx| {
            this.change(move |settings| settings.versions.keep = !on, cx);
        });
        let keep = CheckRow::new("keep-versions", strings::KEEP_VERSIONS, on, flip);
        div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(keep)
            .child(note(strings::KEEP_VERSIONS_NOTE.get(), cx))
            .child(form_row(strings::VERSIONS_USED, self.used_line(cx)))
            .children(self.limits(choices, on, cx))
            .into_any_element()
    }

    /// The heading "Erweitert" and, once it is unfolded, how much may be kept.
    fn limits(&self, choices: &Choices, on: bool, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let open = self.kept.limits_open;
        let toggle = cx.listener(|this, _, _, cx| {
            this.kept.limits_open = !this.kept.limits_open;
            cx.notify();
        });
        let heading = GroupHeading::new("versions-advanced", strings::ADVANCED, !open, toggle);
        let mut rows = vec![heading.into_any_element()];
        if !open {
            return rows;
        }
        let limits = [
            (
                strings::VERSIONS_PER_FILE,
                choices
                    .per_file
                    .element_enabled("choice-per-file", strings::VERSIONS_PER_FILE, on),
            ),
            (
                strings::VERSIONS_LARGEST,
                choices
                    .largest
                    .element_enabled("choice-largest", strings::VERSIONS_LARGEST, on),
            ),
            (
                strings::VERSIONS_TOTAL,
                choices
                    .total
                    .element_enabled("choice-total", strings::VERSIONS_TOTAL, on),
            ),
        ];
        rows.extend(limits.map(|(label, field)| form_row(label, field).into_any_element()));
        rows.push(note(strings::VERSIONS_LIMIT_NOTE.get(), cx));
        rows
    }

    fn used_line(&self, cx: &mut Context<Self>) -> AnyElement {
        let used = match self.kept.used {
            _ if self.kept.failed => strings::DELETE_VERSIONS_FAILED.into(),
            None => strings::VERSIONS_UNREADABLE.into(),
            Some((0, _)) => strings::VERSIONS_NOTHING.into(),
            Some((count, bytes)) => strings::versions_used(count, &format::size(bytes)),
        };
        // Also offered for a damaged list, which this puts right.
        let something = self.kept.used.is_none_or(|(count, _)| count > 0);
        let delete = ActionButton::new(
            "versions-delete",
            strings::DELETE_ALL_VERSIONS,
            ButtonKind::SecondaryDanger,
        )
        .small()
        .enabled(something)
        .on_click(cx.listener(|this, _, window, cx| {
            this.kept.asking = true;
            this.take_keyboard(window, cx);
            cx.notify();
        }));
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(
                div()
                    .id("versions-used")
                    .test_support()
                    .flex_1()
                    .min_w_0()
                    .child(used),
            )
            .child(delete)
            .into_any_element()
    }

    pub(super) fn delete_question(&self, cx: &mut Context<Self>) -> AnyElement {
        let muted = theme::current(cx).colors.muted;
        let view = cx.entity();
        let cancel = ActionButton::new("versions-keep", strings::CANCEL, ButtonKind::Secondary)
            .on_click(cx.listener(|this, _, window, cx| this.answer_delete(false, window, cx)));
        let delete = ActionButton::new(
            "versions-delete-confirm",
            strings::DELETE_ALL_VERSIONS,
            ButtonKind::Danger,
        )
        .on_click(cx.listener(|this, _, window, cx| this.answer_delete(true, window, cx)));
        Dialog::new(
            strings::DELETE_VERSIONS_TITLE,
            &self.focus,
            move |window, cx| {
                view.update(cx, |this, cx| this.answer_delete(false, window, cx));
            },
        )
        .child(said(strings::DELETE_VERSIONS_BODY).text_color(muted))
        .buttons([delete, cancel])
        .into_any_element()
    }

    fn answer_delete(&mut self, delete: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.kept.asking = false;
        self.take_keyboard(window, cx);
        if delete {
            let cleared = self.catalog.read(cx).vault().clear();
            if let Err(error) = &cleared {
                tracing::warn!(%error, "the versions were not deleted");
            }
            self.kept.failed = cleared.is_err();
            self.count_versions(cx);
        }
        cx.notify();
    }
}
