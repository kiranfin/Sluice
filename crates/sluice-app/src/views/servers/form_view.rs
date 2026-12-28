//! The fields of the form: labels on the left, what is typed or chosen on the right.

use std::path::PathBuf;

use gpui_kit::{
    AnyElement, Context, InteractiveElement as _, IntoElement as _, ParentElement as _,
    PathPromptOptions, Styled as _, base::TestSupportExt as _, div, px,
};
use sluice_core::Protocol;

use super::{Servers, draft::LoginChoice, form::Form};
use crate::components::{GUTTER, Scrolled};
use crate::{
    components::{
        ActionButton, ButtonKind, CheckRow, Segmented, TextField, form_row, path_box, told,
    },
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
        let mut choices = vec![(Way::Password, strings::LOGIN_PASSWORD.get())];
        // Keys belong to SSH.
        if self.form.protocol == Protocol::Sftp {
            choices.push((Way::KeyFile, strings::LOGIN_KEY.get()));
            choices.push((Way::Agent, strings::LOGIN_AGENT.get()));
        }
        choices.push((Way::Ask, strings::LOGIN_ASK.get()));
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
                strings::LOGIN_KEY.get(),
                (self.form.key.as_ref(), strings::NO_KEY_FILE.get()),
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

    fn folder_rows(&self, cx: &mut Context<Self>) -> [AnyElement; 2] {
        let local = chosen_path(
            "choose-local-dir",
            strings::FIELD_LOCAL_DIR.get(),
            (self.form.local_dir.as_ref(), strings::HOME_FOLDER.get()),
            (true, |form, path| form.local_dir = Some(path)),
            cx,
        );
        let remote = TextField::new(
            "remote-dir",
            strings::FIELD_REMOTE_DIR,
            &self.form.remote_dir,
        );
        [local, remote.in_row().into_any_element()]
    }

    /// A box that is ticked for this server, with what that means below it.
    pub(super) fn ticked_rows(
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
                strings::LIVE_SERVER.get(),
                strings::LIVE_SERVER_NOTE.get(),
            ),
            self.form.ticks.production,
            |form| &mut form.ticks.production,
            cx,
        )
    }

    /// What every server needs, in the order it is filled in.
    fn standard_rows(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let form = &self.form;
        let bad = theme::current(cx).colors.bad;
        let name = TextField::new("name", strings::FIELD_NAME, &form.name).in_row();
        let mut rows = vec![name.into_any_element(), self.group_row(cx)];
        rows.extend(self.look_rows(cx));
        let protocols = form.protocols.element("protocol", strings::FIELD_PROTOCOL);
        rows.push(form_row(strings::FIELD_PROTOCOL, protocols));
        if form.protocol == Protocol::Ftp {
            let warning = told(div().id("ftp-warning"), strings::FTP_WARNING);
            let warning = warning
                .text_color(bad)
                .child(strings::FTP_WARNING)
                .test_support();
            rows.push(warning.into_any_element());
        }
        rows.extend(self.live_rows(cx));
        rows.push(self.address_row());
        let error = form.error.filter(|error| !error.about_advanced());
        rows.extend(error.map(|error| form_row("", div().text_color(bad).child(error.text()))));
        let user = TextField::new("user", strings::FIELD_USER, &form.user);
        rows.push(user.in_row().into_any_element());
        rows.push(self.login_row(cx));
        rows.extend(self.secret_row(cx));
        rows.extend(self.folder_rows(cx));
        rows
    }

    pub(super) fn form_view(&self, cx: &mut Context<Self>) -> AnyElement {
        let mut rows = self.standard_rows(cx);
        let heading = rows.len();
        rows.push(self.advanced_heading(cx));
        let (advanced, error) = self.advanced_rows(cx);
        rows.extend(advanced);
        self.advanced.scroll_to(heading, error);
        let column = div()
            .flex()
            .flex_col()
            .gap(px(9.))
            .py(px(1.))
            .pr(px(GUTTER))
            .children(rows);
        Scrolled::tracked("server-form", column, &self.advanced.scroll)
            .flex_1()
            .min_w_0()
            .min_h_0()
            .into_any_element()
    }
}
