//! The fields of the form: labels on the left, what is typed or chosen on the right.

use std::path::PathBuf;

use gpui_kit::{
    AnyElement, Context, InteractiveElement as _, IntoElement as _, ParentElement as _,
    PathPromptOptions, StatefulInteractiveElement as _, Styled as _, base::TestSupportExt as _,
    div, px,
};
use sluice_core::Protocol;

use super::{Servers, commands::about_commands, draft::LoginChoice, form::Form};
use crate::{
    components::{ActionButton, ButtonKind, CheckRow, Segmented, TextField, form_row, path_box},
    strings, theme,
};

/// Width of the port field.
const PORT_WIDTH: f32 = 72.;

/// The ways to log in as one choice; the draft keeps "ask" apart from the method.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Way {
    Password,
    KeyFile,
    Agent,
    Ask,
}

/// A chosen path beside the button that changes it.
fn chosen_path(
    id: &'static str,
    label: &'static str,
    (path, hint): (Option<&PathBuf>, &'static str),
    (directories, store): (bool, fn(&mut Form, PathBuf)),
    cx: &mut Context<Servers>,
) -> AnyElement {
    let shown = path.map(|path| path.display().to_string());
    let browse = ActionButton::new(id, strings::BROWSE, ButtonKind::Secondary)
        .on_click(cx.listener(move |_, _, _, cx| Servers::pick_path(directories, store, cx)));
    let line = div()
        .flex()
        .items_center()
        .gap(px(6.))
        .child(path_box(shown, hint, cx))
        .child(browse);
    form_row(label, line)
}

impl Servers {
    fn pick_path(directories: bool, store: fn(&mut Form, PathBuf), cx: &mut Context<Self>) {
        let picked = cx.prompt_for_paths(PathPromptOptions {
            files: !directories,
            directories,
            multiple: false,
            prompt: None,
        });
        cx.spawn(async move |this, cx| {
            // Cancelling the dialog is not an error.
            let Ok(Ok(Some(mut paths))) = picked.await else {
                return;
            };
            let Some(path) = paths.pop() else { return };
            this.update(cx, |this, cx| {
                store(&mut this.form, path);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn address_row(&self) -> AnyElement {
        let host = TextField::new("host", strings::FIELD_HOST, &self.form.host).bare();
        let port = TextField::new("port", strings::FIELD_PORT, &self.form.port).bare();
        let line = div()
            .flex()
            .items_center()
            .gap(px(6.))
            .child(div().flex_1().min_w_0().child(host))
            .child(div().pl(px(6.)).child(strings::FIELD_PORT))
            .child(div().w(px(PORT_WIDTH)).flex_shrink_0().child(port));
        form_row(strings::FIELD_HOST, line)
    }

    fn login_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let mut choices = vec![(Way::Password, strings::LOGIN_PASSWORD)];
        // Keys belong to SSH.
        if self.form.protocol == Protocol::Sftp {
            choices.push((Way::KeyFile, strings::LOGIN_KEY));
            choices.push((Way::Agent, strings::LOGIN_AGENT));
        }
        choices.push((Way::Ask, strings::LOGIN_ASK));
        let chosen = match (self.form.login, self.form.ask) {
            (LoginChoice::KeyFile, _) => Way::KeyFile,
            (LoginChoice::Agent, _) => Way::Agent,
            (LoginChoice::Password, true) => Way::Ask,
            (LoginChoice::Password, false) => Way::Password,
        };
        let view = cx.entity();
        let choose = Segmented::new("login", &choices, chosen, move |way, window, cx| {
            view.update(cx, |this, cx| {
                this.form.login = match way {
                    Way::KeyFile => LoginChoice::KeyFile,
                    Way::Agent => LoginChoice::Agent,
                    Way::Password | Way::Ask => LoginChoice::Password,
                };
                this.form.ask = way == Way::Ask;
                this.refresh_agent_keys(window, cx);
                cx.notify();
            });
        });
        form_row(strings::FIELD_LOGIN, div().flex().child(choose))
    }

    /// The password or the key, or nothing when the password is asked for every time.
    fn secret_row(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        match self.form.login {
            LoginChoice::Agent => Some(self.agent_rows(cx)),
            LoginChoice::KeyFile => Some(chosen_path(
                "choose-key",
                strings::LOGIN_KEY,
                (self.form.key.as_ref(), strings::NO_KEY_FILE),
                (false, |form, path| form.key = Some(path)),
                cx,
            )),
            LoginChoice::Password if self.form.ask => None,
            LoginChoice::Password => {
                let field =
                    TextField::new("password", strings::PASSWORD, &self.form.password).in_row();
                let note = if self.form.copy_of.is_some() {
                    strings::PASSWORD_COPIED
                } else {
                    strings::PASSWORD_NOTE
                };
                Some(field.note(note).into_any_element())
            }
        }
    }

    fn folder_rows(&self, cx: &mut Context<Self>) -> [AnyElement; 3] {
        let local = chosen_path(
            "choose-local-dir",
            strings::FIELD_LOCAL_DIR,
            (self.form.local_dir.as_ref(), strings::HOME_FOLDER),
            (true, |form, path| form.local_dir = Some(path)),
            cx,
        );
        let remote = TextField::new(
            "remote-dir",
            strings::FIELD_REMOTE_DIR,
            &self.form.remote_dir,
        );
        let web = TextField::new("web-address", strings::FIELD_WEB, &self.form.web_address);
        [
            local,
            remote.in_row().into_any_element(),
            web.in_row().into_any_element(),
        ]
    }

    /// A box that is ticked for this server, with what that means below it.
    fn ticked_rows(
        (id, title, note): (&'static str, &'static str, &'static str),
        checked: bool,
        value: fn(&mut Form) -> &mut bool,
        cx: &mut Context<Self>,
    ) -> [AnyElement; 2] {
        let flip = cx.listener(move |this, _, _, cx| {
            let value = value(&mut this.form);
            *value = !*value;
            cx.notify();
        });
        let row = CheckRow::new(id, title, checked, flip);
        let note = div()
            .text_color(theme::current(cx).colors.muted)
            .child(note);
        [form_row("", row), form_row("", note)]
    }

    fn live_rows(&self, cx: &mut Context<Self>) -> [AnyElement; 2] {
        Self::ticked_rows(
            (
                "live-server",
                strings::LIVE_SERVER,
                strings::LIVE_SERVER_NOTE,
            ),
            self.form.ticks.production,
            |form| &mut form.ticks.production,
            cx,
        )
    }

    /// The tick for upload on save, which stays out of reach where it cannot work.
    fn save_rows(&self, cx: &mut Context<Self>) -> [AnyElement; 2] {
        let draft = self.form.draft(cx);
        let note = if draft.ticks.production {
            strings::SAVE_NOT_LIVE
        } else if draft.links_folders() {
            strings::SAVE_NOTE
        } else {
            strings::SAVE_NEEDS_PAIR
        };
        let possible = !draft.ticks.production && draft.links_folders();
        let flip = cx.listener(|this, _, _, cx| {
            this.form.ticks.upload_on_save = !this.form.ticks.upload_on_save;
            cx.notify();
        });
        let checked = possible && draft.ticks.upload_on_save;
        let row = CheckRow::new("upload-on-save", strings::UPLOAD_ON_SAVE, checked, flip);
        let muted = theme::current(cx).colors.muted;
        let note = div().text_color(muted).child(note);
        [form_row("", row.enabled(possible)), form_row("", note)]
    }

    fn versions_rows(&self, cx: &mut Context<Self>) -> [AnyElement; 2] {
        Self::ticked_rows(
            (
                "keep-versions",
                strings::SERVER_KEEPS_VERSIONS,
                strings::SERVER_VERSIONS_NOTE,
            ),
            self.form.ticks.versions,
            |form| &mut form.ticks.versions,
            cx,
        )
    }

    pub(super) fn form_view(&self, cx: &mut Context<Self>) -> AnyElement {
        let bad = theme::current(cx).colors.bad;
        let form = &self.form;
        let said = |error: &'static str| form_row("", div().text_color(bad).child(error));
        // A wrong web address or command is told where those are typed, further down.
        let web = |error: &&str| *error == strings::BAD_WEB_ADDRESS;
        let elsewhere = |error: &&str| web(error) || about_commands(error);
        let error = form.error.filter(|error| !elsewhere(error)).map(said);
        let web_error = form.error.filter(web).map(said);
        let plain = (form.protocol == Protocol::Ftp).then(|| {
            let warning = div().id("ftp-warning").test_support();
            warning.text_color(bad).child(strings::FTP_WARNING)
        });
        let ignore = TextField::new("ignore", strings::FIELD_IGNORE, &form.ignore)
            .in_row()
            .note(strings::IGNORE_NOTE);
        div()
            .id("server-form")
            .flex_1()
            .min_w_0()
            .min_h_0()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(px(9.))
            .py(px(1.))
            .child(TextField::new("name", strings::FIELD_NAME, &form.name).in_row())
            .child(self.group_row(cx))
            .children(self.look_rows(cx))
            .child(form_row(
                strings::FIELD_PROTOCOL,
                form.protocols.element("protocol"),
            ))
            .children(plain)
            .children(self.live_rows(cx))
            .child(self.address_row())
            .children(error)
            .child(TextField::new("user", strings::FIELD_USER, &form.user).in_row())
            .child(self.login_row(cx))
            .children(self.secret_row(cx))
            .children(self.jump_rows(cx))
            .children(self.folder_rows(cx))
            .children(web_error)
            .children(self.saved_folder_rows(cx))
            .child(ignore)
            .children(self.save_rows(cx))
            .children(self.versions_rows(cx))
            .children(self.command_rows(cx))
            .test_support()
            .into_any_element()
    }
}
