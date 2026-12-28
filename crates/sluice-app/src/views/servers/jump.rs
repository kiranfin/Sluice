//! The row of the form that says which saved server to go through.

use gpui_kit::{
    AnyElement, Context, IntoElement as _, ParentElement as _, Styled as _, Window, div,
};
use sluice_core::{Protocol, ServerId, may_jump_through};

use super::{Servers, advanced::Reveal};
use crate::{
    components::{Choice, form_row},
    strings, theme,
};

/// The select of the jump host, showing `chosen`.
pub(super) fn jump_choice(
    options: &[(Option<ServerId>, String)],
    chosen: Option<&ServerId>,
    window: &mut Window,
    cx: &mut Context<Servers>,
) -> Choice<Option<ServerId>> {
    let pick = |this: &mut Servers, jump, _: &mut Window, cx: &mut Context<Servers>| {
        this.form.jump = jump;
        cx.notify();
    };
    Choice::new(options, &chosen.cloned(), pick, window, cx).full_width()
}

impl Servers {
    /// Offers the servers that the one in the form can go through.
    pub(super) fn refresh_jump_choice(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let saved = self.catalog.read(cx).servers();
        let this = self.form.editing.as_ref();
        let fitting = saved
            .iter()
            .filter(|hop| may_jump_through(saved, this, hop))
            .map(|hop| (Some(hop.id.clone()), hop.name.clone()));
        let mut options = vec![(None, strings::DIRECT.to_owned())];
        options.extend(fitting);
        let chosen = self.form.jump.clone();
        // What is saved stays on screen, so that saving never makes a direct server of it.
        if let Some(id) = &chosen
            && !options
                .iter()
                .any(|(offered, _)| offered.as_ref() == Some(id))
        {
            let gone = || strings::VIA_REMOVED.to_owned();
            let server = saved.iter().find(|server| server.id == *id);
            let name = server.map_or_else(gone, |server| server.name.clone());
            options.push((chosen.clone(), name));
        }
        self.form.jumps = jump_choice(&options, chosen.as_ref(), window, cx);
    }

    /// Opens "Erweitert" if the way of the server leads over one that was removed, as
    /// nothing else in the form would say why it cannot be reached.
    pub(super) fn point_out_missing_jump(&mut self, cx: &mut Context<Self>) {
        let jump = self.form.jump.as_ref();
        if jump.is_some_and(|id| self.catalog.read(cx).server(id).is_none()) {
            self.advanced.open(Reveal::Heading);
        }
    }

    /// The choice of the way, and what a jump host means for the address above.
    pub(super) fn jump_rows(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        if self.form.protocol != Protocol::Sftp {
            return Vec::new();
        }
        let mut rows = vec![form_row(
            strings::FIELD_VIA,
            self.form.jumps.element("jump"),
        )];
        let chosen = self.form.jump.as_ref();
        if let Some(jump) = chosen.and_then(|id| self.catalog.read(cx).server(id)) {
            let muted = theme::current(cx).colors.muted;
            let note = div()
                .text_color(muted)
                .child(strings::via_note(&jump.name))
                .into_any_element();
            rows.push(form_row("", note));
        }
        rows
    }
}
