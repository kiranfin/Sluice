//! Taking servers over from `FileZilla`.

use std::{fs, io};

use gpui_kit::{
    AnyElement, Context, InteractiveElement as _, IntoElement, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use sluice_core::{Import, ImportedServer, ServerId, parse_sitemanager};

use super::Servers;
use crate::{
    components::{ActionButton, ButtonKind, CheckRow, dialog},
    strings, theme,
};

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
    pub(crate) fn read_filezilla(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.services.filezilla.clone() else {
            return;
        };
        let reading = cx.background_executor().spawn(async move { read(&path) });
        cx.spawn(async move |this, cx| {
            let found = reading.await;
            // The page is gone when the window closes; then nobody waits for this.
            this.update(cx, |this, cx| this.found(found, cx)).ok();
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
        self.picking = Some(all.iter().map(|found| found.profile.id.clone()).collect());
        self.dialog_focus.focus(window, cx);
        cx.notify();
    }

    fn close_import(&mut self, cx: &mut Context<Self>) {
        self.picking = None;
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

    fn take_over(&mut self, cx: &mut Context<Self>) {
        let Some(picking) = self.picking.take() else {
            return;
        };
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
            self.catalog
                .update(cx, |catalog, cx| catalog.save_server(profile, cx));
        }
        if unsaved_secret {
            self.catalog
                .update(cx, |catalog, cx| catalog.warn(strings::SECRET_UNSAVED, cx));
        }
        cx.notify();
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
                (
                    profile.id.clone(),
                    profile.name.clone(),
                    profile.address(),
                    found.locked,
                )
            })
            .collect();
        let rows = rows
            .into_iter()
            .enumerate()
            .map(|(index, (id, name, address, locked))| {
                let checked = picking.contains(&id);
                let flip = cx.listener(move |this, _, _, cx| this.toggle(&id, cx));
                let row = CheckRow::new(("import", index), name, checked, flip).detail(address);
                if locked {
                    row.side(strings::LOCKED)
                } else {
                    row
                }
            });
        div()
            .id("import-rows")
            .max_h(px(380.))
            .overflow_y_scroll()
            .children(rows)
            .into_any_element()
    }

    pub(super) fn import_dialog(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let count = self.picking.as_ref()?.len();
        let muted = theme::current(cx).colors.muted;
        let skipped = self.filezilla_skipped;
        let note = (skipped > 0).then(|| {
            div()
                .text_color(muted)
                .child(strings::skipped(skipped))
                .into_any_element()
        });
        let locked = self.new_in_filezilla(cx).iter().any(|found| found.locked);
        let why = locked.then(|| {
            div()
                .text_color(muted)
                .child(strings::LOCKED_WHY)
                .into_any_element()
        });
        let body = std::iter::once(self.import_rows(cx))
            .chain(why)
            .chain(note)
            .collect();
        let cancel = ActionButton::new("dialog-cancel", strings::CANCEL, ButtonKind::Secondary)
            .on_click(cx.listener(|this, _, _, cx| this.close_import(cx)));
        let confirm = ActionButton::new(
            "dialog-confirm",
            strings::import_count(count),
            ButtonKind::Primary,
        )
        .enabled(count > 0)
        .on_click(cx.listener(|this, _, _, cx| this.take_over(cx)));
        let view = cx.entity();
        Some(dialog(
            strings::IMPORT_TITLE,
            body,
            vec![cancel.into_any_element(), confirm.into_any_element()],
            &self.dialog_focus,
            move |_, cx| view.update(cx, Servers::close_import),
            cx,
        ))
    }
}
