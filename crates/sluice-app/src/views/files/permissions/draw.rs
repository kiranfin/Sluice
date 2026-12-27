//! How the dialog looks.

use gpui_kit::{
    AnyElement, App, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _, Window,
    div, px,
};
use sluice_core::{ModeChange, symbols};

use super::PermissionsView;
use crate::{
    components::{
        ActionButton, ButtonKind, CheckRow, Dialog, FieldState, TextField, TickGrid, fixed_letters,
        form_row,
    },
    strings, theme,
};

/// Wide enough for three columns of boxes beside their rows.
const WIDTH: f32 = 470.;
/// Four digits and the cursor.
const NUMBER_WIDTH: f32 = 76.;

/// A field for a number with the rights it stands for.
fn number_row(
    id: &'static str,
    label: &'static str,
    field: &Entity<FieldState>,
    meant: Option<u32>,
    cx: &App,
) -> AnyElement {
    let text = field.read(cx).value();
    let wrong = !text.is_empty() && ModeChange::from_octal(&text).is_none();
    let letters = meant.map(|mode| fixed_letters(symbols(mode), cx));
    let field = TextField::new(id, label, field).bare().wrong(wrong);
    let content = div()
        .flex()
        .items_center()
        .gap(px(10.))
        .child(div().w(px(NUMBER_WIDTH)).flex_shrink_0().child(field))
        .children(letters);
    form_row(label, content)
}

impl PermissionsView {
    fn grid(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let view = cx.entity();
        TickGrid::new(
            "right",
            strings::RIGHTS_MAY.map(strings::Text::get),
            strings::RIGHTS_WHO.map(strings::Text::get),
            self.ticks(),
            move |index, window, cx| {
                view.update(cx, |this, cx| this.tick(index, window, cx));
            },
        )
    }

    /// The tick for the content of folders, and what that content gets.
    fn inside_part(&self, folders: usize, cx: &mut Context<Self>) -> AnyElement {
        let toggle = cx.listener(|this, _, _, cx| {
            if this.run.is_none() {
                this.inner = !this.inner;
                cx.notify();
            }
        });
        let label = strings::apply_inside(folders);
        let tick = CheckRow::new("rights-inside", label, self.inner, toggle);
        div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap(px(8.))
            .child(tick)
            .children(self.inner.then(|| self.inside_box(cx)))
            .into_any_element()
    }

    fn inside_box(&self, cx: &Context<Self>) -> AnyElement {
        let c = theme::current(cx).colors.clone();
        let [folders, files] = &self.inside;
        let rows = [
            ("rights-folders", strings::FOLDERS_INSIDE, folders),
            ("rights-files", strings::FILES_INSIDE, files),
        ]
        .map(|(id, label, field)| {
            let change = ModeChange::from_octal(&field.read(cx).value());
            let meant = change.map(|change| change.apply(0));
            number_row(id, label.get(), field, meant, cx)
        });
        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .px(px(12.))
            .py(px(10.))
            .rounded(px(10.))
            .bg(c.bg)
            .children(rows)
            .child(div().text_color(c.muted).child(strings::LINKS_NOTE))
            .into_any_element()
    }

    fn buttons(&self, cx: &mut Context<Self>) -> [ActionButton; 2] {
        let ready = self.job(cx).is_some();
        let change = ActionButton::new("rights-change", strings::CHANGE, ButtonKind::Primary)
            .enabled(ready)
            .on_click(cx.listener(|this, _, _, cx| this.apply(cx)));
        let cancel = ActionButton::new("rights-cancel", strings::CANCEL, ButtonKind::Secondary)
            .on_click(cx.listener(|this, _, _, cx| this.cancel(cx)));
        [change, cancel]
    }
}

impl Render for PermissionsView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let muted = theme::current(cx).colors.muted;
        let names: Vec<&str> = self.entries.iter().map(|one| one.name.as_str()).collect();
        let view = cx.entity();
        let title = strings::permissions_title(&names);
        let meant = self.common.changed(self.change).mode();
        let number = number_row(
            "rights-number",
            strings::AS_NUMBER.get(),
            &self.number,
            meant,
            cx,
        );
        let mut dialog = Dialog::new(title, &self.focus, move |_, cx| {
            view.update(cx, Self::cancel);
        })
        .width(WIDTH)
        .child(self.grid(cx))
        .child(number);
        if self.common.changed(self.change).mode().is_none() {
            dialog = dialog.child(div().text_color(muted).child(strings::MIXED_NOTE));
        }
        let folders = self.folders();
        if folders > 0 {
            dialog = dialog.child(self.inside_part(folders, cx));
        }
        if let Some(run) = &self.run {
            let progress = strings::rights_so_far(run.changed());
            dialog = dialog.child(div().text_color(muted).child(progress));
        }
        dialog.buttons(self.buttons(cx))
    }
}
