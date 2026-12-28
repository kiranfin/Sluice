//! The server commands of a server in the form. Only SFTP can run them; with another
//! protocol they are hidden, not forgotten.

use gpui_kit::{
    AnyElement, App, Context, Entity, FontWeight, InteractiveElement as _, IntoElement as _,
    ParentElement as _, Styled as _, Subscription, Window, base::TestSupportExt as _, div, px,
};
use sluice_core::{CommandId, Protocol, ServerCommand};

use super::{Servers, form::listen};
use crate::{
    components::{
        ActionButton, ButtonKind, FieldEvent, FieldState, TextField, field_state, form_block,
        form_row,
    },
    strings, theme,
};

/// Where the error is among the rows of the section: below the heading, list and note.
pub(super) const ERROR_ROW: usize = 3;

/// Width of the labels inside a card.
const LABEL: f32 = 64.;

/// The fields of one command.
pub(super) struct CommandFields {
    id: CommandId,
    name: Entity<FieldState>,
    line: Entity<FieldState>,
    folder: Entity<FieldState>,
    _typing: [Subscription; 4],
}

impl CommandFields {
    pub(super) fn new(
        command: &ServerCommand,
        window: &mut Window,
        cx: &mut Context<Servers>,
    ) -> Self {
        let mut field = |hint, value: &str| {
            let state = field_state(hint, false, window, cx);
            let value = value.to_owned();
            state.update(cx, |state, cx| state.set_value(value, window, cx));
            let typing = listen(&state, window, cx);
            (state, typing)
        };
        let (name, name_typing) = field(strings::COMMAND_NAME_HINT, &command.name);
        let (line, line_typing) = field(strings::COMMAND_LINE_HINT, &command.line);
        let folder = command.folder.as_deref().unwrap_or_default();
        let (folder, folder_typing) = field(strings::COMMAND_FOLDER_HINT, folder);
        // The choice of the command after upload lists them by name.
        let naming = cx.subscribe_in(&name, window, |this, _, event, window, cx| {
            if matches!(event, FieldEvent::Change) {
                this.refresh_after_choice(window, cx);
            }
        });
        Self {
            id: command.id.clone(),
            name,
            line,
            folder,
            _typing: [name_typing, line_typing, folder_typing, naming],
        }
    }

    /// The command as typed.
    pub(super) fn command(&self, cx: &App) -> ServerCommand {
        let text = |state: &Entity<FieldState>| state.read(cx).value().to_string();
        let folder = text(&self.folder);
        ServerCommand {
            id: self.id.clone(),
            name: text(&self.name),
            line: text(&self.line),
            folder: (!folder.is_empty()).then_some(folder),
        }
    }
}

/// Whether what is wrong with the form is told among the commands.
pub(super) fn about_commands(error: &str) -> bool {
    error == strings::NEED_COMMAND || error == strings::BAD_COMMAND
}

impl Servers {
    /// The section of the commands, or nothing for a protocol that cannot run any.
    pub(super) fn command_rows(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        if self.form.protocol != Protocol::Sftp {
            return Vec::new();
        }
        let c = theme::current(cx).colors.clone();
        let cards: Vec<_> = (0..self.form.commands.len())
            .map(|index| self.command_card(index, cx))
            .collect();
        let add = ActionButton::new("command-add", strings::ADD_COMMAND, ButtonKind::Secondary)
            .small()
            .on_click(cx.listener(|this, _, window, cx| this.add_command(window, cx)));
        let list = div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .children(cards)
            .child(div().flex().child(add));
        let heading = div()
            .flex_shrink_0()
            .mt(px(6.))
            .pt(px(10.))
            .border_t_1()
            .border_color(c.line)
            .font_weight(FontWeight::SEMIBOLD)
            .child(strings::COMMANDS_TITLE);
        let note = div().text_color(c.muted).child(strings::COMMANDS_NOTE);
        let mut rows = vec![
            heading.into_any_element(),
            form_block("", list),
            form_row("", note),
        ];
        let error = self.form.error.filter(|error| about_commands(error));
        rows.extend(error.map(|error| form_row("", div().text_color(c.bad).child(error))));
        rows.extend(self.after_rows(cx));
        rows
    }

    fn add_command(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let command = ServerCommand {
            id: CommandId::new(),
            name: String::new(),
            line: String::new(),
            folder: None,
        };
        let fields = CommandFields::new(&command, window, cx);
        self.form.commands.push(fields);
        self.refresh_after_choice(window, cx);
    }

    fn command_card(&self, index: usize, cx: &mut Context<Self>) -> AnyElement {
        let fields = &self.form.commands[index];
        let remove = ActionButton::new("command-remove", strings::REMOVE, ButtonKind::Secondary)
            .small()
            .on_click(cx.listener(move |this, _, window, cx| {
                let removed = this.form.commands.remove(index);
                if this.form.after.as_ref() == Some(&removed.id) {
                    this.form.after = None;
                }
                this.refresh_after_choice(window, cx);
            }));
        let name = TextField::new("command-name", strings::COMMAND_NAME, &fields.name);
        let line = TextField::new("command-line", strings::COMMAND_LINE, &fields.line);
        let folder = TextField::new("command-folder", strings::COMMAND_FOLDER, &fields.folder);
        div()
            .id(("command", index))
            .flex()
            .flex_col()
            .gap(px(6.))
            .p(px(8.))
            .rounded(px(10.))
            .border_1()
            .border_color(theme::current(cx).colors.line)
            .child(card_row(name.bare(), cx))
            .child(card_row(line.bare().mono(), cx))
            .child(card_row(folder.bare().mono(), cx))
            .child(div().flex().justify_end().child(remove))
            .test_support()
            .into_any_element()
    }
}

/// A field with its name in front, narrower than a row of the form.
fn card_row(field: TextField, cx: &App) -> AnyElement {
    let label = div()
        .w(px(LABEL))
        .flex_shrink_0()
        .text_size(px(12.))
        .text_color(theme::current(cx).colors.muted)
        .child(field.label());
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(label)
        .child(div().flex_1().min_w_0().child(field))
        .into_any_element()
}
