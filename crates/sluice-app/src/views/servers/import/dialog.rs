//! The list to tick, one heading for each source.

use std::collections::HashSet;

use gpui_kit::{
    AnyElement, App, Context, InteractiveElement as _, IntoElement as _, ParentElement as _, Role,
    StatefulInteractiveElement as _, Styled as _, Window, base::TestSupportExt as _, div, px,
};
use sluice_core::{ImportedServer, Login, ServerId};

use super::{Offered, Servers};
use crate::components::{GUTTER, Scrolled};
use crate::{
    components::{ActionButton, ButtonKind, CheckRow, Dialog, said},
    strings, theme,
};

/// Width of the dialog.
const WIDTH: f32 = 560.;

impl Servers {
    pub(crate) fn import_dialog(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let picking = self.found.picking.as_ref()?;
        let offered = self.offered(cx);
        let count = picking.len();
        let muted = theme::current(cx).colors.muted;
        let quiet = |text: String| said(text).text_color(muted);
        let confirm = ActionButton::new(
            "dialog-confirm",
            strings::import_count(count),
            ButtonKind::Primary,
        )
        .enabled(count > 0)
        .on_click(cx.listener(|this, _, window, cx| this.take_over(window, cx)));
        let view = cx.entity();
        let cancel = move |window: &mut Window, cx: &mut App| {
            view.update(cx, |this, cx| this.close_question(window, cx));
        };
        let mut dialog = Dialog::new(strings::IMPORT_TITLE, &self.ask_focus, cancel)
            .width(WIDTH)
            .child(said(strings::IMPORT_INTRO))
            .child(self.source_list(&offered, picking, cx));
        if offered.filezilla.iter().any(|found| found.locked) {
            dialog = dialog.child(quiet(strings::LOCKED_WHY.into()));
        }
        if self.found.skipped > 0 {
            dialog = dialog.child(quiet(strings::skipped(self.found.skipped)));
        }
        if !self.found.left_out.is_empty() {
            dialog = dialog
                .child(quiet(strings::LEFT_OUT.into()))
                .child(self.left_out_list(cx));
        }
        let dialog = dialog.buttons([confirm, Self::cancel_button(cx)]);
        Some(dialog.into_any_element())
    }

    fn source_list(
        &self,
        offered: &Offered,
        picking: &HashSet<ServerId>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let background = theme::current(cx).colors.bg;
        let mut rows = Vec::new();
        let mut index = 0;
        let sources = [
            (
                strings::SOURCE_FILEZILLA,
                self.found
                    .filezilla_failed
                    .then_some(strings::FILEZILLA_FAILED),
                &offered.filezilla,
            ),
            (
                strings::SOURCE_SSH.get(),
                self.found.ssh_failed.then_some(strings::SSH_FAILED),
                &offered.ssh,
            ),
        ];
        for (source, (title, failure, entries)) in sources.into_iter().enumerate() {
            if failure.is_none() && entries.is_empty() {
                continue;
            }
            rows.push(source_heading(title, cx));
            rows.extend(failure.map(|failure| failure_line(source, failure.get(), cx)));
            for found in entries {
                rows.push(self.import_row(index, found, offered, picking, cx));
                index += 1;
            }
        }
        let column = div()
            .p(px(5.))
            .pr(px(GUTTER))
            .rounded(px(10.))
            .bg(background)
            .children(rows);
        Scrolled::column("import-rows", column)
            .max_h(px(320.))
            .into_any_element()
    }

    fn import_row(
        &self,
        index: usize,
        found: &ImportedServer,
        offered: &Offered,
        picking: &HashSet<ServerId>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let profile = &found.profile;
        let id = profile.id.clone();
        let checked = picking.contains(&id);
        let flip = cx.listener(move |this, _, _, cx| this.toggle(&id, cx));
        CheckRow::new(("import", index), profile.name.clone(), checked, flip)
            .detail(profile.address())
            .side(self.import_note(found, offered, cx))
            .in_columns()
            .into_any_element()
    }

    /// What is worth knowing about an entry: its way, else how it logs in or travels.
    fn import_note(&self, found: &ImportedServer, offered: &Offered, cx: &App) -> String {
        let profile = &found.profile;
        if let Some(jump) = &profile.jump {
            let saved = self.catalog.read(cx).server(jump);
            let new = offered.ssh.iter().map(|one| &one.profile);
            let hop = saved.or_else(|| new.into_iter().find(|one| one.id == *jump));
            return strings::over(hop.map_or("", |hop| &hop.name));
        }
        if found.locked {
            strings::LOCKED.into()
        } else if offered
            .filezilla
            .iter()
            .any(|one| one.profile.id == profile.id)
        {
            strings::protocol_name(profile.protocol).to_owned()
        } else if matches!(profile.login, Login::KeyFile { .. }) {
            strings::LOGIN_KEY.into()
        } else {
            strings::LOGIN_PASSWORD.into()
        }
    }

    fn left_out_list(&self, cx: &App) -> AnyElement {
        let colors = theme::current(cx).colors.clone();
        let rows = self
            .found
            .left_out
            .iter()
            .enumerate()
            .map(|(index, entry)| {
                let why = strings::left_out_reason(&entry.reason);
                div()
                    .id(("left-out", index))
                    .role(Role::Label)
                    .aria_label(format!("{}: {why}", entry.name))
                    .aria_value(format!("{}: {why}", entry.name))
                    .test_support()
                    .flex()
                    .gap(px(8.))
                    .py(px(2.))
                    .child(div().child(entry.name.clone()))
                    .child(div().text_color(colors.muted).child(why))
            });
        let column = div()
            .px(px(12.))
            .py(px(8.))
            .rounded(px(8.))
            .bg(colors.bg)
            .children(rows);
        Scrolled::column("left-out", column)
            .max_h(px(96.))
            .into_any_element()
    }
}

fn source_heading(title: &'static str, cx: &App) -> AnyElement {
    let muted = theme::current(cx).colors.muted;
    let heading = div().px(px(8.)).pt(px(8.)).pb(px(3.));
    let heading = heading.text_size(px(12.)).text_color(muted);
    heading.child(title).into_any_element()
}

/// Why the entries of the source at `source` are missing.
fn failure_line(source: usize, failure: &'static str, cx: &App) -> AnyElement {
    let bad = theme::current(cx).colors.bad;
    div()
        .id(("source-failed", source))
        .role(Role::Label)
        .aria_label(failure)
        .aria_value(failure)
        .test_support()
        .px(px(8.))
        .pb(px(6.))
        .text_color(bad)
        .child(failure)
        .into_any_element()
}
