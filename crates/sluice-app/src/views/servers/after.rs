//! The row of the form that says which command follows an upload.

use gpui_kit::{AnyElement, Context, Styled as _, Window};
use sluice_core::CommandId;

use super::Servers;
use crate::{
    components::{Choice, form_row, said},
    strings, theme,
};

/// The select of the command after upload, showing `chosen`.
pub(super) fn after_choice(
    options: &[(Option<CommandId>, String)],
    chosen: Option<&CommandId>,
    window: &mut Window,
    cx: &mut Context<Servers>,
) -> Choice<Option<CommandId>> {
    let pick = |this: &mut Servers, after, _: &mut Window, cx: &mut Context<Servers>| {
        this.form.after = after;
        cx.notify();
    };
    Choice::new(options, &chosen.cloned(), pick, window, cx).full_width()
}

impl Servers {
    /// Offers the commands of the form that have a name by now.
    pub(super) fn refresh_after_choice(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let named = self.form.commands.iter().filter_map(|fields| {
            let command = fields.command(cx);
            let name = command.name.trim();
            (!name.is_empty()).then(|| (Some(command.id), name.to_owned()))
        });
        let mut options = vec![(None, strings::NOTHING_AFTER.into())];
        options.extend(named);
        let chosen = self.form.after.clone();
        self.form.afters = after_choice(&options, chosen.as_ref(), window, cx);
        cx.notify();
    }

    /// The choice, and what it means for this server once a command is chosen.
    pub(super) fn after_rows(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let choice = self
            .form
            .afters
            .element("after-choice", strings::AFTER_UPLOAD);
        let mut rows = vec![form_row(strings::AFTER_UPLOAD, choice)];
        if self.form.after.is_some() {
            let note = if self.form.ticks.production {
                strings::AFTER_NOTE_LIVE
            } else {
                strings::AFTER_NOTE
            };
            let muted = theme::current(cx).colors.muted;
            rows.push(form_row("", said(note).text_color(muted)));
        }
        rows
    }
}
