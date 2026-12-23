//! How the form is drawn, and what its buttons do.

use std::path::PathBuf;

use gpui_kit::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    PathPromptOptions, StatefulInteractiveElement as _, Styled as _, Window, div, px,
};

use super::{Servers, draft::LoginChoice, form::Form};
use crate::{
    components::{ActionButton, ButtonKind, CheckRow, Segmented, TextField, dialog},
    strings, theme,
};

/// A button that opens a file dialog, with the choice below it.
fn path_picker(
    id: &'static str,
    label: &'static str,
    chosen: Option<&PathBuf>,
    on_click: impl Fn(&gpui_kit::ClickEvent, &mut Window, &mut gpui_kit::App) + 'static,
    cx: &Context<Servers>,
) -> AnyElement {
    let muted = theme::current(cx).colors.muted;
    let button = ActionButton::new(id, label, ButtonKind::Secondary).on_click(on_click);
    div()
        .flex()
        .flex_col()
        .flex_shrink_0()
        .gap(px(4.))
        .child(button)
        .children(chosen.map(|path| {
            div()
                .text_size(px(12.))
                .text_color(muted)
                .child(path.display().to_string())
        }))
        .into_any_element()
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

    fn login_fields(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let choices = [
            (LoginChoice::Password, strings::LOGIN_PASSWORD),
            (LoginChoice::KeyFile, strings::LOGIN_KEY),
        ];
        let view = cx.entity();
        let choose = Segmented::new("login", &choices, self.form.login, move |login, _, cx| {
            view.update(cx, |this, cx| {
                this.form.login = login;
                cx.notify();
            });
        });
        let mut fields = vec![div().flex().child(choose).into_any_element()];
        match self.form.login {
            LoginChoice::Password => fields.extend(self.password_fields(cx)),
            LoginChoice::KeyFile => fields.push(path_picker(
                "choose-key",
                strings::CHOOSE_KEY,
                self.form.key.as_ref(),
                cx.listener(|_, _, _, cx| {
                    Self::pick_path(false, |form, path| form.key = Some(path), cx);
                }),
                cx,
            )),
        }
        fields
    }

    fn password_fields(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let ask = CheckRow::new(
            "ask-every-time",
            strings::ASK_EVERY_TIME,
            self.form.ask,
            cx.listener(|this, _, _, cx| {
                this.form.ask = !this.form.ask;
                cx.notify();
            }),
        );
        let mut fields = Vec::new();
        if !self.form.ask {
            let note = if self.form.saved_password {
                strings::PASSWORD_KEPT
            } else {
                strings::PASSWORD_NOTE
            };
            let field = TextField::new("password", strings::PASSWORD, &self.form.password);
            fields.push(field.note(note).into_any_element());
        }
        fields.push(ask.into_any_element());
        fields
    }

    fn folder_fields(&self, cx: &mut Context<Self>) -> [AnyElement; 2] {
        let choose = cx.listener(|_: &mut Self, _, _, cx| {
            Self::pick_path(true, |form, path| form.local_dir = Some(path), cx);
        });
        let local = div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap(px(5.))
            .child(
                div()
                    .font_weight(FontWeight::MEDIUM)
                    .child(strings::FIELD_LOCAL_DIR),
            )
            .child(path_picker(
                "choose-local-dir",
                strings::CHOOSE_FOLDER,
                self.form.local_dir.as_ref(),
                choose,
                cx,
            ));
        let remote = TextField::new(
            "remote-dir",
            strings::FIELD_REMOTE_DIR,
            &self.form.remote_dir,
        );
        [local.into_any_element(), remote.into_any_element()]
    }

    fn form_buttons(&self, cx: &mut Context<Self>) -> AnyElement {
        let submit = |label| {
            ActionButton::new("submit", label, ButtonKind::Primary)
                .on_click(cx.listener(|this, _, window, cx| this.submit(window, cx)))
        };
        let row = div().flex().flex_shrink_0().gap(px(8.)).mt(px(4.));
        if self.form.editing.is_none() {
            return row
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .child(submit(strings::CONNECT)),
                )
                .into_any_element();
        }
        let cancel = ActionButton::new("cancel-edit", strings::CANCEL, ButtonKind::Secondary)
            .on_click(cx.listener(|this, _, window, cx| {
                this.form.reset(window, cx);
                cx.notify();
            }));
        row.child(submit(strings::SAVE))
            .child(cancel)
            .into_any_element()
    }

    /// The heading, with "remove" far away from "save" while a server is being changed.
    fn form_heading(&self, cx: &mut Context<Self>) -> AnyElement {
        let editing = self.form.editing.is_some();
        let heading = if editing {
            strings::EDIT_SERVER
        } else {
            strings::NEW_CONNECTION
        };
        let remove = editing.then(|| {
            ActionButton::new("remove", strings::REMOVE, ButtonKind::SecondaryDanger)
                .small()
                .on_click(cx.listener(|this, _, window, cx| {
                    this.removing = true;
                    this.dialog_focus.focus(window, cx);
                    cx.notify();
                }))
        });
        // The line keeps the height of the text, the button reaches beyond it.
        div()
            .h(px(22.))
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_between()
            .child(
                div()
                    .text_size(px(15.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(heading),
            )
            .children(remove)
            .into_any_element()
    }

    pub(super) fn form(&self, cx: &mut Context<Self>) -> AnyElement {
        let c = theme::current(cx).colors.clone();
        let form = &self.form;
        let address = div()
            .flex()
            .flex_shrink_0()
            .gap(px(10.))
            .child(div().flex_1().min_w_0().child(TextField::new(
                "host",
                strings::FIELD_HOST,
                &form.host,
            )))
            .child(
                div()
                    .w(px(72.))
                    .child(TextField::new("port", strings::FIELD_PORT, &form.port)),
            );
        let error = form.error.map(|error| div().text_color(c.bad).child(error));
        div()
            .id("server-form")
            .size_full()
            .overflow_y_scroll()
            .rounded(px(11.))
            .bg(c.panel)
            .px(px(18.))
            .py(px(16.))
            .flex()
            .flex_col()
            .gap(px(13.))
            .child(self.form_heading(cx))
            .child(TextField::new("name", strings::FIELD_NAME, &form.name))
            .child(address)
            .child(TextField::new("user", strings::FIELD_USER, &form.user))
            .children(self.login_fields(cx))
            .children(self.folder_fields(cx))
            .child(
                TextField::new("ignore", strings::FIELD_IGNORE, &form.ignore)
                    .note(strings::IGNORE_NOTE),
            )
            .children(error)
            .child(self.form_buttons(cx))
            .into_any_element()
    }

    pub(super) fn remove_dialog(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let id = self.form.editing.as_ref().filter(|_| self.removing)?;
        let name = self.catalog.read(cx).server(id)?.name.clone();
        let muted = theme::current(cx).colors.muted;
        let body = div()
            .text_color(muted)
            .child(strings::REMOVE_BODY)
            .into_any_element();
        let cancel = ActionButton::new("dialog-cancel", strings::CANCEL, ButtonKind::Secondary)
            .on_click(cx.listener(|this, _, _, cx| {
                this.removing = false;
                cx.notify();
            }));
        let confirm = ActionButton::new("dialog-confirm", strings::REMOVE, ButtonKind::Danger)
            .on_click(cx.listener(|this, _, window, cx| this.remove(window, cx)));
        let view = cx.entity();
        Some(dialog(
            strings::remove_title(&name),
            vec![body],
            vec![cancel.into_any_element(), confirm.into_any_element()],
            &self.dialog_focus,
            move |_, cx| {
                view.update(cx, |this, cx| {
                    this.removing = false;
                    cx.notify();
                });
            },
            cx,
        ))
    }
}
