//! The further pairs and bookmarks of a saved server in the form. They come about in the
//! file view; here they are renamed, given a web address or removed.

use std::path::PathBuf;

use gpui_kit::{
    AnyElement, App, Context, Entity, InteractiveElement as _, IntoElement as _,
    ParentElement as _, Styled as _, Subscription, Window, base::TestSupportExt as _, div, px,
};
use sluice_core::{Bookmark, FolderPair};

use super::{Servers, form::listen};
use crate::{
    components::{
        ActionButton, ButtonKind, FieldState, IconButton, TextField, field_state, form_block, icon,
    },
    format::{local_path, short_path},
    strings, theme,
};

/// The most letters of a path in the form.
const FORM_PATH: usize = 36;

/// The fields of one further pair.
pub(super) struct PairFields {
    local: PathBuf,
    remote: String,
    name: Entity<FieldState>,
    web: Entity<FieldState>,
    _typing: [Subscription; 2],
}

impl PairFields {
    pub(super) fn new(pair: &FolderPair, window: &mut Window, cx: &mut Context<Servers>) -> Self {
        let mut field = |hint, value: &str| {
            let state = field_state(hint, false, window, cx);
            let value = value.to_owned();
            state.update(cx, |state, cx| state.set_value(value, window, cx));
            let typing = listen(&state, window, cx);
            (state, typing)
        };
        let (name, name_typing) = field(strings::PAIR_NAME, &pair.name);
        let address = pair.web_address.as_deref().unwrap_or_default();
        let (web, web_typing) = field(strings::PAIR_WEB_HINT, address);
        Self {
            local: pair.local.clone(),
            remote: pair.remote.clone(),
            name,
            web,
            _typing: [name_typing, web_typing],
        }
    }

    /// The pair as typed.
    pub(super) fn pair(&self, cx: &App) -> FolderPair {
        let web = self.web.read(cx).value().to_string();
        FolderPair {
            name: self.name.read(cx).value().to_string(),
            local: self.local.clone(),
            remote: self.remote.clone(),
            web_address: (!web.is_empty()).then_some(web),
        }
    }
}

impl Servers {
    /// The lists of a saved server or of its duplicate; a new one has none yet.
    pub(super) fn saved_folder_rows(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        if self.form.editing.is_none() && self.form.copy_of.is_none() {
            return Vec::new();
        }
        let pairs: Vec<_> = (0..self.form.pairs.len())
            .map(|index| self.pair_card(index, cx))
            .collect();
        let marks: Vec<_> = (0..self.form.marks.len())
            .map(|index| self.mark_row(index, cx))
            .collect();
        vec![
            form_block(
                strings::MORE_PAIRS,
                listed(pairs, ("no-pairs", strings::NO_PAIRS.get()), cx),
            ),
            form_block(
                strings::MARKED,
                listed(marks, ("no-marks", strings::NOTHING_MARKED.get()), cx),
            ),
        ]
    }

    fn pair_card(&self, index: usize, cx: &mut Context<Self>) -> AnyElement {
        let pair = &self.form.pairs[index];
        let c = theme::current(cx).colors.clone();
        let remove = ActionButton::new("pair-remove", strings::REMOVE, ButtonKind::Secondary)
            .small()
            .on_click(cx.listener(move |this, _, _, cx| {
                this.form.pairs.remove(index);
                cx.notify();
            }));
        let name = TextField::new("pair-name", strings::PAIR_NAME, &pair.name).bare();
        let folders = div()
            .flex()
            .flex_col()
            .gap(px(2.))
            .px(px(4.))
            .text_size(px(12.))
            .text_color(c.muted)
            .child(folder_line("pc", &local_path(&pair.local), cx))
            .child(folder_line("server", &pair.remote, cx));
        div()
            .id(("pair", index))
            .flex()
            .flex_col()
            .gap(px(6.))
            .p(px(8.))
            .rounded(px(10.))
            .border_1()
            .border_color(c.line)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(div().flex_1().min_w_0().child(name))
                    .child(remove),
            )
            .child(folders)
            .child(TextField::new("pair-web", strings::FIELD_WEB, &pair.web).bare())
            .test_support()
            .into_any_element()
    }

    fn mark_row(&self, index: usize, cx: &mut Context<Self>) -> AnyElement {
        let (kind, path) = match &self.form.marks[index] {
            Bookmark::Local(path) => ("pc", local_path(path)),
            Bookmark::Remote(path) => ("server", path.clone()),
        };
        let remove = IconButton::new(
            ("mark-remove", index),
            "close",
            strings::REMOVE,
            cx.listener(move |this, _, _, cx| {
                this.form.marks.remove(index);
                cx.notify();
            }),
        );
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(div().flex_1().min_w_0().child(folder_line(kind, &path, cx)))
            .child(remove)
            .into_any_element()
    }
}

/// A folder with the side it is on. A long one keeps its end, which names it.
fn folder_line(side: &'static str, path: &str, cx: &App) -> AnyElement {
    let muted = theme::current(cx).colors.muted;
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(icon(side, muted).flex_shrink_0())
        .child(
            div()
                .min_w_0()
                .truncate()
                // A bookmark may hold a folder name a server chose.
                .child(sluice_core::shown_name(&short_path(path, FORM_PATH)).into_owned()),
        )
        .into_any_element()
}

/// The entries below each other, or why there are none.
fn listed(
    entries: Vec<AnyElement>,
    (id, none): (&'static str, &'static str),
    cx: &App,
) -> AnyElement {
    if entries.is_empty() {
        let muted = theme::current(cx).colors.muted;
        return div()
            .min_h(px(28.))
            .flex()
            .items_center()
            .text_color(muted)
            .child(div().id(id).min_w_0().child(none).test_support())
            .into_any_element();
    }
    div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .children(entries)
        .into_any_element()
}
