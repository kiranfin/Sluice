//! Taking servers over from `FileZilla`.

use std::{fs, io};

use gpui_kit::{
    AnyElement, Context, InteractiveElement as _, IntoElement, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use sluice_core::{Import, ImportedServer, ServerId, parse_sitemanager};

use super::{Servers, ask::Ask};
use crate::{
    components::{ActionButton, ButtonKind, CheckRow, Dialog},
    strings, theme,
};

/// Width of the import dialog.
const IMPORT_WIDTH: f32 = 460.;

/// `None` without a file, `Err` for one that cannot be understood.
fn read(path: &std::path::Path) -> Result<Option<Import>, String> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.to_string()),
    };
    parse_sitemanager(&text)
        .map(Some)
        .map_err(|error| error.to_string())
}

impl Servers {
    /// Looks into `FileZilla`'s server list, which is only ever read.
    pub(super) fn read_filezilla(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(path) = self.services.filezilla.clone() else {
            return;
        };
        let reading = cx.background_executor().spawn(async move { read(&path) });
        cx.spawn_in(window, async move |this, cx| {
            let found = reading.await;
            // The page is gone when the window closes; then nobody waits for this.
            this.update_in(cx, |this, window, cx| {
                this.found(found, cx);
                if std::mem::take(&mut this.wants_import) {
                    this.open_import(window, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    fn found(&mut self, found: Result<Option<Import>, String>, cx: &mut Context<Self>) {
        self.filezilla_failed = found.is_err();
        let import = found.unwrap_or_else(|error| {
            tracing::warn!(%error, "reading the FileZilla list failed");
            None
        });
        let import = import.unwrap_or_default();
        self.filezilla = import.servers;
        self.filezilla_skipped = import.skipped;
        cx.notify();
    }

    /// The entries Sluice does not have yet.
    pub(super) fn new_in_filezilla(&self, cx: &gpui_kit::App) -> Vec<&ImportedServer> {
        let saved = self.catalog.read(cx).servers();
        self.filezilla
            .iter()
            .filter(|found| {
                !saved
                    .iter()
                    .any(|server| server.same_account(&found.profile))
            })
            .collect()
    }

    pub(super) fn open_import(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let all = self.new_in_filezilla(cx);
        if all.is_empty() {
            return self.put_question(Ask::NothingToImport, window, cx);
        }
        self.picking = Some(all.iter().map(|found| found.profile.id.clone()).collect());
        self.ask_focus.focus(window, cx);
        cx.notify();
    }

    fn toggle(&mut self, id: &ServerId, cx: &mut Context<Self>) {
        if let Some(picking) = &mut self.picking
            && !picking.remove(id)
        {
            picking.insert(id.clone());
        }
        cx.notify();
    }

    fn take_over(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(picking) = self.picking.take() else {
            return;
        };
        let mut last = None;
        let mut color = self.catalog.read(cx).servers().len();
        let mut unsaved_secret = false;
        for found in &self.filezilla {
            if !picking.contains(&found.profile.id) {
                continue;
            }
            let mut profile = found.profile.clone();
            profile.color = u8::try_from(color % 4).unwrap_or(0);
            color += 1;
            if let Some(password) = &found.password
                && let Err(error) = self.services.secrets.set(&profile.id, password)
            {
                tracing::error!(%error, "saving an imported password failed");
                unsaved_secret = true;
            }
            last = Some(profile.id.clone());
            self.catalog
                .update(cx, |catalog, cx| catalog.save_server(&profile, cx));
        }
        if unsaved_secret {
            self.catalog
                .update(cx, |catalog, cx| catalog.warn(strings::SECRET_UNSAVED, cx));
        }
        self.close_question(window, cx);
        // What is half typed stays in the form.
        if !self.form.dirty(cx) {
            self.show(last.as_ref(), window, cx);
        }
    }

    fn import_rows(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(picking) = self.picking.clone() else {
            return div().into_any_element();
        };
        let rows: Vec<_> = self
            .new_in_filezilla(cx)
            .into_iter()
            .map(|found| {
                let profile = &found.profile;
                let note = if found.locked {
                    strings::LOCKED
                } else {
                    strings::protocol_name(profile.protocol)
                };
                (
                    profile.id.clone(),
                    profile.name.clone(),
                    profile.address(),
                    note,
                )
            })
            .collect();
        let rows = rows
            .into_iter()
            .enumerate()
            .map(|(index, (id, name, address, note))| {
                let checked = picking.contains(&id);
                let flip = cx.listener(move |this, _, _, cx| this.toggle(&id, cx));
                let row = CheckRow::new(("import", index), name, checked, flip);
                row.detail(address).side(note)
            });
        let background = theme::current(cx).colors.bg;
        div()
            .id("import-rows")
            .max_h(px(380.))
            .overflow_y_scroll()
            .p(px(5.))
            .rounded(px(10.))
            .bg(background)
            .children(rows)
            .into_any_element()
    }

    pub(super) fn import_dialog(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let count = self.picking.as_ref()?.len();
        let muted = theme::current(cx).colors.muted;
        let quiet = |text: String| div().text_color(muted).child(text);
        let skipped = self.filezilla_skipped;
        let note = (skipped > 0).then(|| quiet(strings::skipped(skipped)));
        let locked = self.new_in_filezilla(cx).iter().any(|found| found.locked);
        let why = locked.then(|| quiet(strings::LOCKED_WHY.to_owned()));
        let confirm = ActionButton::new(
            "dialog-confirm",
            strings::import_count(count),
            ButtonKind::Primary,
        )
        .enabled(count > 0)
        .on_click(cx.listener(|this, _, window, cx| this.take_over(window, cx)));
        let view = cx.entity();
        let cancel = move |window: &mut Window, cx: &mut gpui_kit::App| {
            view.update(cx, |this, cx| this.close_question(window, cx));
        };
        let mut dialog = Dialog::new(strings::IMPORT_TITLE, &self.ask_focus, cancel)
            .width(IMPORT_WIDTH)
            .child(div().child(strings::IMPORT_INTRO))
            .child(self.import_rows(cx));
        for text in [why, note].into_iter().flatten() {
            dialog = dialog.child(text);
        }
        let dialog = dialog.buttons([confirm, Self::cancel_button(cx)]);
        Some(dialog.into_any_element())
    }
}
