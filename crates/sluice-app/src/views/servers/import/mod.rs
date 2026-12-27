//! Taking servers over from `FileZilla` and from the SSH configuration of this PC. Both are
//! only ever read.

mod dialog;

use std::{collections::HashSet, io, path::Path};

use gpui_kit::{App, Context, Window};
use sluice_core::{
    DiskFiles, Import, ImportedServer, LeftOut, LocalAccount, ServerId, SshImport, not_yet_saved,
    parse_sitemanager, read_ssh_config, toggle_pick,
};

use super::{Servers, ask::Ask};
use crate::{services::Services, strings};

/// What the other programs on this PC know.
#[derive(Default)]
pub(super) struct Found {
    filezilla: Vec<ImportedServer>,
    /// Entries of `FileZilla` with a protocol Sluice does not speak.
    skipped: usize,
    filezilla_failed: bool,
    ssh: Vec<ImportedServer>,
    /// Entries of the SSH configuration Sluice cannot take over.
    left_out: Vec<LeftOut>,
    ssh_failed: bool,
    /// Ticked entries while the dialog is open.
    pub(super) picking: Option<HashSet<ServerId>>,
    /// The dialog was asked for before the sources were read.
    pub(super) wanted: bool,
}

/// What both sources hold, or why one cannot be read.
struct Read {
    filezilla: Result<Import, String>,
    ssh: Result<SshImport, String>,
}

/// The entries of each source that Sluice does not have yet.
struct Offered {
    filezilla: Vec<ImportedServer>,
    ssh: Vec<ImportedServer>,
}

impl Offered {
    fn all(&self) -> Vec<ImportedServer> {
        [&self.filezilla[..], &self.ssh[..]].concat()
    }
}

fn read(services: &Services) -> Read {
    let account = LocalAccount {
        home: services.home.clone(),
        user: services.user.clone(),
    };
    Read {
        filezilla: read_filezilla(services.filezilla.as_deref()),
        ssh: read_ssh(services.ssh_config.as_deref(), &account),
    }
}

/// A file that is not there holds nothing.
fn read_filezilla(path: Option<&Path>) -> Result<Import, String> {
    let Some(path) = path else {
        return Ok(Import::default());
    };
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Import::default()),
        Err(error) => return Err(error.to_string()),
    };
    parse_sitemanager(&text).map_err(|error| error.to_string())
}

fn read_ssh(path: Option<&Path>, account: &LocalAccount) -> Result<SshImport, String> {
    let Some(path) = path else {
        return Ok(SshImport::default());
    };
    match read_ssh_config(path, account, &DiskFiles) {
        Ok(import) => Ok(import),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(SshImport::default()),
        Err(error) => Err(error.to_string()),
    }
}

impl Found {
    fn keep(&mut self, read: Read) {
        self.filezilla_failed = read.filezilla.is_err();
        let filezilla = read.filezilla.unwrap_or_else(|error| {
            tracing::warn!(%error, "reading the FileZilla list failed");
            Import::default()
        });
        self.filezilla = filezilla.servers;
        self.skipped = filezilla.skipped;
        self.ssh_failed = read.ssh.is_err();
        let ssh = read.ssh.unwrap_or_else(|error| {
            tracing::warn!(%error, "reading the SSH configuration failed");
            SshImport::default()
        });
        self.ssh = ssh.servers;
        self.left_out = ssh.left_out;
    }
}

impl Servers {
    /// Looks into both sources again.
    pub(super) fn read_sources(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let services = self.services.clone();
        let reading = cx
            .background_executor()
            .spawn(async move { read(&services) });
        cx.spawn_in(window, async move |this, cx| {
            let read = reading.await;
            // The page is gone when the window closes; then nobody waits for this.
            this.update_in(cx, |this, window, cx| {
                this.found.keep(read);
                if std::mem::take(&mut this.found.wanted) {
                    this.open_import(window, cx);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn offered(&self, cx: &App) -> Offered {
        let saved = self.catalog.read(cx).servers();
        Offered {
            filezilla: not_yet_saved(&self.found.filezilla, saved),
            ssh: not_yet_saved(&self.found.ssh, saved),
        }
    }

    pub(super) fn open_import(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let all = self.offered(cx).all();
        if all.is_empty() && self.found.left_out.is_empty() {
            return self.put_question(Ask::NothingToImport, window, cx);
        }
        self.found.picking = Some(all.iter().map(|one| one.profile.id.clone()).collect());
        self.ask_focus.focus(window, cx);
        cx.notify();
    }

    /// Why there is no server to take over.
    pub(super) fn why_nothing_to_import(&self) -> String {
        let failures = [
            (self.found.filezilla_failed, strings::FILEZILLA_FAILED),
            (self.found.ssh_failed, strings::SSH_FAILED),
        ];
        let failures: Vec<&str> = failures
            .into_iter()
            .filter(|(failed, _)| *failed)
            .map(|(_, why)| why.get())
            .collect();
        if !failures.is_empty() {
            failures.join(" ")
        } else if self.found.filezilla.is_empty() && self.found.ssh.is_empty() {
            strings::NONE_TO_IMPORT.into()
        } else {
            strings::ALL_IMPORTED.into()
        }
    }

    fn toggle(&mut self, id: &ServerId, cx: &mut Context<Self>) {
        let offered = self.offered(cx).all();
        if let Some(picking) = &mut self.found.picking {
            toggle_pick(picking, &offered, id);
        }
        cx.notify();
    }

    fn take_over(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(picking) = self.found.picking.take() else {
            return;
        };
        let offered = self.offered(cx).all();
        let picked = offered
            .iter()
            .filter(|one| picking.contains(&one.profile.id));
        let mut last = None;
        let first_color = self.catalog.read(cx).servers().len();
        let mut unsaved_secret = false;
        for (color, found) in (first_color..).zip(picked) {
            let mut profile = found.profile.clone();
            profile.color = u8::try_from(color % 4).unwrap_or(0);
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
}
